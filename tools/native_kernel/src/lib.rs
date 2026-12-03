//! Zero-dependency native compute kernel for a future Forge JNI bridge.
//!
//! The caller owns the memory. A future JNI adapter may obtain the address of a
//! Java DirectByteBuffer and pass it here; this crate does not implement JNI.

use std::mem::size_of;

/// Cache-line-sized node for independently scheduled supply-grid workers.
/// Array elements occupy distinct 64-byte cache lines on supported targets.
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct SupplyNode {
    pub value: f32,
    _padding: [u8; 60],
}

impl Default for SupplyNode {
    fn default() -> Self {
        Self {
            value: 0.0,
            _padding: [0; 60],
        }
    }
}

/// Multiplies each element of a caller-owned off-heap f32 array in place.
///
/// # Safety
/// For a non-null pointer and non-zero length, ptr must point to len
/// initialized, properly aligned, writable f32 values in one allocation.
/// The caller must provide exclusive access for the duration of this call.
/// Rust can reject null/empty/oversized inputs, but cannot validate arbitrary
/// non-null pointer provenance or whether the memory is actually mapped.
///
/// Null pointers, zero-length slices, and lengths whose byte size exceeds
/// isize::MAX are treated as no-ops.
#[no_mangle]
pub unsafe extern "C" fn solve_supply_grid(ptr: *mut f32, len: usize, demand_multiplier: f32) {
    if ptr.is_null() || len == 0 || len > (isize::MAX as usize) / size_of::<f32>() {
        return;
    }

    // SAFETY: The exported function's caller contract requires a valid,
    // aligned, initialized, writable allocation of len f32 elements and
    // exclusive access until this function returns. Null and impossible
    // slice lengths have already been rejected above.
    let values = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
    for value in values {
        *value *= demand_multiplier;
    }
}

#[cfg(test)]
mod tests {
    use super::{solve_supply_grid, SupplyNode};
    use std::mem::{align_of, size_of};

    #[test]
    fn default_node_is_zero_initialized() {
        let node = SupplyNode::default();
        assert_eq!(node.value, 0.0);
        assert_eq!(node._padding, [0; 60]);
    }

    #[test]
    fn supply_node_is_cache_line_aligned_and_sized() {
        assert_eq!(align_of::<SupplyNode>(), 64);
        assert_eq!(size_of::<SupplyNode>(), 64);
    }

    #[test]
    fn adjacent_nodes_do_not_share_a_cache_line() {
        let nodes = [SupplyNode::default(), SupplyNode::default()];
        let first = &nodes[0] as *const SupplyNode as usize;
        let second = &nodes[1] as *const SupplyNode as usize;
        assert_eq!(second - first, 64);
        assert_eq!(first % 64, 0);
        assert_eq!(second % 64, 0);
    }

    #[test]
    fn null_pointer_is_a_noop() {
        unsafe {
            solve_supply_grid(std::ptr::null_mut(), 3, 2.0);
            solve_supply_grid(std::ptr::null_mut(), 0, 2.0);
        }
    }

    #[test]
    fn scales_the_callers_array_in_place() {
        let mut supply = [1.0_f32, 2.5, -4.0, 0.0];
        let original_ptr = supply.as_mut_ptr();
        unsafe { solve_supply_grid(original_ptr, supply.len(), 1.5) };
        assert_eq!(supply, [1.5, 3.75, -6.0, 0.0]);
    }

    #[test]
    fn zero_length_is_a_noop() {
        let mut supply = [7.0_f32];
        unsafe { solve_supply_grid(supply.as_mut_ptr(), 0, 9.0) };
        assert_eq!(supply, [7.0]);
    }
}
