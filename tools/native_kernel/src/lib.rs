//! Zero-dependency native compute kernel for a future Forge JNI bridge.
//!
//! The caller owns the memory. A future JNI adapter may obtain the address of a
//! Java DirectByteBuffer and pass it here; this crate does not implement JNI.

use std::mem::size_of;

/// Multiplies each element of a caller-owned off-heap f32 array in place.
///
/// # Safety contract for callers
/// For a non-null pointer and non-zero length, ptr must point to len
/// initialized, properly aligned, writable f32 values in one allocation.
/// The caller must provide exclusive access for the duration of this call.
/// Rust can reject null/empty/oversized inputs, but cannot validate arbitrary
/// non-null pointer provenance or whether the memory is actually mapped.
///
/// Null pointers, zero-length slices, and lengths whose byte size exceeds
/// isize::MAX are treated as no-ops.
#[no_mangle]
pub extern "C" fn solve_supply_grid(ptr: *mut f32, len: usize, demand_multiplier: f32) {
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
    use super::solve_supply_grid;

    #[test]
    fn null_pointer_is_a_noop() {
        solve_supply_grid(std::ptr::null_mut(), 3, 2.0);
        solve_supply_grid(std::ptr::null_mut(), 0, 2.0);
    }

    #[test]
    fn scales_the_callers_array_in_place() {
        let mut supply = [1.0_f32, 2.5, -4.0, 0.0];
        let original_ptr = supply.as_mut_ptr();
        solve_supply_grid(original_ptr, supply.len(), 1.5);
        assert_eq!(supply, [1.5, 3.75, -6.0, 0.0]);
    }

    #[test]
    fn zero_length_is_a_noop() {
        let mut supply = [7.0_f32];
        solve_supply_grid(supply.as_mut_ptr(), 0, 9.0);
        assert_eq!(supply, [7.0]);
    }
}
