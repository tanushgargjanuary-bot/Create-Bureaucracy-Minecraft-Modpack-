//! Test-only reference model for the Chapter 7 wake/sleep design.
//!
//! This model validates the design's threshold and interlock truth table. It is
//! not loaded by KubeJS, Create, FTB Chunks, or a live Forge server and does not
//! prove physical Redstone Link, chunk-loader, or train behavior.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Producing,
    FullWait,
    Sleeping,
    WakePending,
    TransferReady,
}

#[derive(Clone, Copy, Debug)]
struct Inputs {
    stock_percent: u8,
    schedule_known: bool,
    relay_feedback_valid: bool,
    inbound_reserved: bool,
    train_in_boundary: bool,
    unloading_active: bool,
    wake_signal_latched: bool,
    target_chunks_loaded: bool,
    station_ready: bool,
    production_io_available: bool,
}

/// Exclusive reservation for one single-track block or station approach.
///
/// This is a test-only reference primitive. A future multi-block scheduler must
/// acquire every block in route order and release them on train-clear signals;
/// this type is not wired to Create train callbacks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SingleTrackReservation {
    owner: Option<u64>,
}

impl SingleTrackReservation {
    fn reserve(&mut self, train_id: u64) -> bool {
        match self.owner {
            None => {
                self.owner = Some(train_id);
                true
            }
            Some(owner) => owner == train_id,
        }
    }

    fn release(&mut self, train_id: u64) -> bool {
        if self.owner == Some(train_id) {
            self.owner = None;
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Outputs {
    production_enabled: bool,
    target_loader_enabled: bool,
    train_approach_permitted: bool,
}

fn safe_to_sleep(input: Inputs) -> bool {
    input.schedule_known
        && input.relay_feedback_valid
        && !input.inbound_reserved
        && !input.train_in_boundary
        && !input.unloading_active
        && !input.wake_signal_latched
        && input.target_chunks_loaded
        && input.station_ready
}

fn step(state: State, input: Inputs) -> State {
    // Unknown timetable or missing relay feedback is fail-safe: stop the line
    // and keep the target zone loaded until the controller is trustworthy.
    if !input.schedule_known || !input.relay_feedback_valid {
        return State::WakePending;
    }

    match state {
        State::Producing => {
            if input.stock_percent >= 95 || !input.production_io_available {
                State::FullWait
            } else {
                State::Producing
            }
        }
        State::FullWait => {
            if safe_to_sleep(input) {
                State::Sleeping
            } else {
                State::FullWait
            }
        }
        State::Sleeping => {
            if input.wake_signal_latched
                || input.inbound_reserved
                || input.train_in_boundary
                || input.unloading_active
            {
                State::WakePending
            } else {
                State::Sleeping
            }
        }
        State::WakePending => {
            if input.target_chunks_loaded && input.station_ready {
                State::TransferReady
            } else {
                State::WakePending
            }
        }
        State::TransferReady => {
            if input.stock_percent <= 75
                && !input.inbound_reserved
                && !input.train_in_boundary
                && !input.unloading_active
                && !input.wake_signal_latched
                && input.target_chunks_loaded
                && input.station_ready
                && input.production_io_available
            {
                State::Producing
            } else {
                State::TransferReady
            }
        }
    }
}

fn outputs(state: State, input: Inputs) -> Outputs {
    Outputs {
        production_enabled: state == State::Producing,
        target_loader_enabled: state != State::Sleeping,
        train_approach_permitted: state == State::TransferReady
            && input.schedule_known
            && input.relay_feedback_valid
            && input.target_chunks_loaded
            && input.station_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::{outputs, step, Inputs, Outputs, SingleTrackReservation, State};

    fn inputs() -> Inputs {
        Inputs {
            stock_percent: 50,
            schedule_known: true,
            relay_feedback_valid: true,
            inbound_reserved: false,
            train_in_boundary: false,
            unloading_active: false,
            wake_signal_latched: false,
            target_chunks_loaded: true,
            station_ready: true,
            production_io_available: true,
        }
    }

    #[test]
    fn producing_stops_at_95_percent_without_changing_the_threshold() {
        let mut input = inputs();
        input.stock_percent = 94;
        assert_eq!(step(State::Producing, input), State::Producing);

        input.stock_percent = 95;
        let next = step(State::Producing, input);
        assert_eq!(next, State::FullWait);
        assert_eq!(
            outputs(next, input),
            Outputs {
                production_enabled: false,
                target_loader_enabled: true,
                train_approach_permitted: false,
            }
        );
    }

    #[test]
    fn two_trains_cannot_reserve_the_same_single_track_block_concurrently() {
        let mut block = SingleTrackReservation::default();

        assert!(block.reserve(101));
        assert!(block.reserve(101), "the owner may renew its reservation");
        assert!(
            !block.reserve(202),
            "a second train must wait for block clearance"
        );
        assert!(
            !block.release(202),
            "a non-owner cannot clear the first train's lock"
        );
        assert_eq!(block.owner, Some(101));

        assert!(block.release(101));
        assert!(
            block.reserve(202),
            "the waiting train may reserve after release"
        );
        assert_eq!(block.owner, Some(202));
    }

    #[test]
    fn full_wait_cannot_sleep_while_a_train_is_reserved_or_inbound() {
        let mut input = inputs();
        input.stock_percent = 98;
        input.inbound_reserved = true;
        assert_eq!(step(State::FullWait, input), State::FullWait);

        input.inbound_reserved = false;
        input.train_in_boundary = true;
        assert_eq!(step(State::FullWait, input), State::FullWait);
    }

    #[test]
    fn full_wait_sleeps_only_after_all_schedule_and_transfer_interlocks_clear() {
        let mut input = inputs();
        input.stock_percent = 100;
        assert_eq!(step(State::FullWait, input), State::Sleeping);
        assert_eq!(
            outputs(State::Sleeping, input),
            Outputs {
                production_enabled: false,
                target_loader_enabled: false,
                train_approach_permitted: false,
            }
        );
    }

    #[test]
    fn sleeping_zone_wakes_on_pre_arrival_signal_but_does_not_accept_approach_yet() {
        let mut input = inputs();
        input.target_chunks_loaded = false;
        input.station_ready = false;
        input.wake_signal_latched = true;

        let next = step(State::Sleeping, input);
        assert_eq!(next, State::WakePending);
        let output = outputs(next, input);
        assert!(!output.production_enabled);
        assert!(output.target_loader_enabled);
        assert!(!output.train_approach_permitted);
    }

    #[test]
    fn wake_pending_requires_loaded_chunks_and_ready_station_before_approach() {
        let mut input = inputs();
        input.target_chunks_loaded = true;
        input.station_ready = false;
        assert_eq!(step(State::WakePending, input), State::WakePending);
        assert!(!outputs(State::WakePending, input).train_approach_permitted);

        input.station_ready = true;
        assert_eq!(step(State::WakePending, input), State::TransferReady);
        assert!(outputs(State::TransferReady, input).train_approach_permitted);
    }

    #[test]
    fn unknown_schedule_or_missing_relay_feedback_fails_safe() {
        let mut input = inputs();
        input.schedule_known = false;
        let next = step(State::Sleeping, input);
        assert_eq!(next, State::WakePending);
        assert!(outputs(next, input).target_loader_enabled);
        assert!(!outputs(next, input).production_enabled);
        assert!(!outputs(next, input).train_approach_permitted);

        input.schedule_known = true;
        input.relay_feedback_valid = false;
        assert_eq!(step(State::Producing, input), State::WakePending);
    }

    #[test]
    fn restart_requires_75_percent_or_lower_and_train_clear() {
        let mut input = inputs();
        input.stock_percent = 76;
        assert_eq!(step(State::TransferReady, input), State::TransferReady);

        input.stock_percent = 75;
        input.train_in_boundary = true;
        assert_eq!(step(State::TransferReady, input), State::TransferReady);

        input.train_in_boundary = false;
        input.wake_signal_latched = false;
        assert_eq!(step(State::TransferReady, input), State::Producing);
        assert!(outputs(State::Producing, input).production_enabled);
    }

    #[test]
    fn transfer_ready_never_restarts_without_loaded_and_ready_confirmation() {
        let mut input = inputs();
        input.stock_percent = 70;
        input.target_chunks_loaded = false;
        assert_eq!(step(State::TransferReady, input), State::TransferReady);

        input.target_chunks_loaded = true;
        input.station_ready = false;
        assert_eq!(step(State::TransferReady, input), State::TransferReady);
    }

    #[test]
    fn full_or_unavailable_production_path_never_restarts() {
        let mut input = inputs();
        input.stock_percent = 74;
        input.production_io_available = false;
        assert_eq!(step(State::TransferReady, input), State::TransferReady);
    }
}
