# Chapter 7 — Train-Triggered Outpost Wake/Sleep Control

**Status:** control-system design and test plan; not prototyped or benchmarked in Forge.  
**Project rule:** preserve 95% stop / 75% restart hysteresis, do not unload before a scheduled train can reach its transfer interface, and do not claim zero server-wide overhead.

## 1. Critical chunk-loading constraint

A Redstone Link receiver in a fully unloaded chunk cannot receive or process a wake signal while that chunk is unloaded. The same applies to a receiver, redstone controller, or chunk-loader block entity that is placed inside the sleeping production chunk.

Therefore, use a two-zone topology:

1. **Wake/relay zone:** a small controller chunk remains loaded. It contains the Redstone Link receiver, signal latch/logic, and the chunk-loader control block/entity. Its own activity cost is permanent and must be measured.
2. **Production/depot zone:** the farm, bulk storage, Smart Halt sensors, production clutches and transfer interface are in the target zone loaded by the relay controller. This zone can unload when the stockpile is full and no train is scheduled/inbound.

The relay controller must be able to enable the target area's chunk loader without requiring any block entity in the sleeping production zone to tick. If the selected loader cannot be controlled from a separately loaded relay zone, this topology is not feasible with that loader; choose a verified external loader/control integration or leave the target loaded. Do not simulate a remote wake by assuming an unloaded receiver works.

## 2. Signal topology

```text
Always-loaded dispatch / timetable controller
    │
    │ pre-arrival wake frequency
    ▼
Always-loaded wake/relay chunk
    ├── Redstone Link receiver
    ├── wake latch + loaded-confirmation input
    └── chunk-loader enable control
             │
             ▼
Target production/depot chunks
    ├── train transfer interface / station
    ├── freight storage / Item Vaults
    ├── Stockpile Switch (95% stop / 75% restart)
    ├── Display Link → Display Board
    └── production clutches
```

The wake message is sent from a dispatch station/controller that is already loaded. Do not rely exclusively on a train, sensor or redstone receiver that first becomes active only after the target chunk is loaded.

The project already assigns the Stockpile Switch to the stop/resume thresholds, the Clutch to the power path, and Display Link/Board to status reporting. Exact Create component placement and signal polarity must be verified in the target game build.

## 3. State machine

| State | Entry condition | Production clutch | Target chunk loader | Train handling |
|---|---|---|---|---|
| **PRODUCING** | Stockpile below 95%; normal demand | Enabled | Enabled | Accept normal inbound/outbound traffic |
| **FULL_WAIT** | Stockpile reaches 95% | Disabled | Enabled during debounce/schedule check | Dispatch controller checks for reserved/inbound trains |
| **SLEEPING** | 95% stop reached; no train scheduled/inbound; safe sleep confirmed | Disabled | Disabled by the loaded relay controller | No train may be routed to this transfer interface |
| **WAKE_PENDING** | Dispatch timetable sends pre-arrival wake | Disabled | Enabled by relay zone | Wait for target chunks to become available before authorizing approach |
| **TRANSFER_READY** | Required target chunks loaded and station/interface ready | Disabled during initial unload | Enabled | Train may approach and unload freight |
| **DRAINED** | Stockpile has fallen to 75% or lower and train transfer is complete | Enabled after train clears the transfer boundary | Enabled | Return to PRODUCING |

The normal hysteresis is not changed:
- At **95%**, stop the production line.
- At **75% or below**, resume production after the freight transfer is safely complete.

Chunk-loading state is a separate control. Do not infer that reaching 75% alone is enough to unload or stop loading the target zone while production is active.

## 4. Timing and interlocks

The pre-arrival wake signal must precede the train's safe-approach point by at least:

`T_wake >= T_loader_start + T_chunk_load + T_station_ready + T_safety_margin`

Measure each term on the actual host/world. Do not choose a universal fixed value or assume a scheduled departure time is a safe wake deadline.

Required interlocks:
- **Approach interlock:** dispatch cannot authorize the last approach segment until target chunks and transfer block entities are confirmed available.
- **Sleep interlock:** relay cannot disable target loading while an inbound train is reserved, the train is inside the approach/transfer boundary, unloading is active, or a wake signal is latched.
- **Stale-signal fail-safe:** unknown timetable state, failed loaded-confirmation or missing relay feedback keeps the target zone loaded and production stopped. Prefer extra loaded ticks over a train reaching an unavailable depot.
- **Restart interlock:** restart at 75% only after the train has cleared the interface and the production input/output path is available.
- **Crash/restart recovery:** controller boots with target loading enabled until schedule and stockpile state are re-established.

## 5. Prototype plan

1. Build a two-zone test layout with the relay/controller chunk physically separate from the production/depot chunk.
2. Confirm the relay chunk remains loaded while the target production chunk is unloaded. Place the Redstone Link receiver and chunk-loader control only in the relay zone.
3. With a full stockpile and no schedule, assert the 95% stop, disable production, and then unload the target chunk. Observe whether any target block entity/entity continues ticking; distinguish target-chunk simulation from the persistent relay controller.
4. Schedule an inbound train from the loaded dispatch controller. Send the pre-arrival wake, enable the target loader, wait for a reliable ready condition, then allow approach.
5. Unload a representative freight batch. Verify train transfer, item counts, empty destination behavior and stop/restart across chunk boundaries.
6. Drain storage to 75% or below, clear the train from the transfer boundary, restart production, and confirm the target stays loaded while production is active.
7. Repeat with two trains sharing a route, an occupied station, delayed arrival, cancelled schedule, stale wake signal, relay restart and server restart. Confirm no deadlock and no train is routed to a sleeping station.

## 6. Benchmark plan

Compare **always-loaded baseline** against **demand-driven relay** using the same seed, world age, train schedule, entity count and production load.

Record:
- average MSPT, p95 MSPT and p99 MSPT;
- total server CPU and target chunk tick time, if available;
- relay-zone tick cost while target chunks sleep;
- target chunk block-entity/entity tick counts while loaded vs unloaded;
- wake latency distribution and train arrival margin;
- storage fill/drain duration and freight throughput;
- missed approaches, unload failures, duplicate/lost items and deadlocks.

Run repeated idle periods and repeated inbound cycles. Report both average savings and worst-case wake/tick behavior. Do not claim zero overhead: the dispatch, relay zone, chunk-loader implementation and train network still consume resources.

## 7. Test-only reference state machine

The Meta-Chain test target now includes `tools/meta_chain/src/train_wake_sleep.rs`, a pure Rust reference model of the state table above. It is compiled only for tests and is not linked into KubeJS, Create, FTB Chunks or the production Forge runtime.

Ten deterministic cases cover:
- exclusive single-track block reservation: the first train owns the block, a second train is denied while it is occupied, a non-owner cannot release the reservation, and the waiting train may reserve after the owner clears;
- the 95% stop and 75% restart boundaries;
- a reserved/inbound train or occupied transfer boundary preventing sleep;
- sleeping only when schedule, relay feedback, station state and transfer interlocks are safe;
- a pre-arrival wake enabling the loader but not authorizing approach;
- loaded-chunk and station-ready confirmation before approach;
- unknown timetable or missing relay feedback forcing a loaded, production-stopped state;
- restart only after the train clears, storage is at or below 75%, and the station/target-chunk loaded confirmation remains valid; and
- unavailable production I/O preventing restart.

This model validates the intended state transitions and one exclusive single-track reservation. It is not yet a multi-block route graph, deadlock detector, FIFO dispatcher, or Create train callback integration. It does not validate actual Redstone behavior, FTB Chunks loading latency, Create train scheduling, or server MSPT. The physical two-zone prototype and two-train contention tests remain mandatory.

## 8. Acceptance boundary

A schematic or static signal diagram is not proof of a working circuit. Keep the WIP acceptance item open until the two-zone layout, scheduled wake, loaded-confirmation interlock, train transfer, 95%/75% hysteresis, two-train contention and measured MSPT results pass in the installed Forge 1.20.1 pack.
