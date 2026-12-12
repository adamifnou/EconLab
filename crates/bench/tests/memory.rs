//! The counting allocator tracks live bytes and the peak since the last reset.
//!
//! Peak is the highest live value since the last `reset_peak`; `reset_peak`
//! sets peak to the current live value. One test only, so other tests in this
//! binary cannot disturb the global counters. `SLACK` allows for small
//! allocations made by the test harness itself.

use econlab_bench::{Counting, live_bytes, peak_bytes, reset_peak};
use std::hint::black_box;

#[global_allocator]
static HEAP: Counting = Counting;

const SIZE: u64 = 1024 * 1024;
const SLACK: u64 = 64 * 1024;

#[test]
fn counts_live_and_peak_bytes() {
    reset_peak();
    let start = live_bytes();

    let buffer = black_box(vec![1u8; SIZE as usize]);
    let held = live_bytes();
    assert!(
        held >= start + SIZE,
        "live {held} should be at least {start} + {SIZE}"
    );
    assert!(
        held <= start + SIZE + SLACK,
        "live {held} should be near {start} + {SIZE}"
    );

    drop(buffer);
    let after = live_bytes();
    assert!(
        after <= start + SLACK,
        "live {after} should return near {start}"
    );
    assert!(
        peak_bytes() >= start + SIZE,
        "peak must remember the buffer"
    );

    reset_peak();
    assert!(
        peak_bytes() < start + SIZE,
        "reset_peak must lower peak below the old high"
    );
}
