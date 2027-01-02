//! Benchmark scaffolding for EconLab.

/// Nearest-rank percentile of whole microseconds: the element at 1-based rank
/// `ceil(p * n / 100)`, clamped to `1..=n`. An empty slice gives 0.
pub fn percentile(xs: &[u64], p: u64) -> u64 {
    let n = xs.len() as u64;
    if n == 0 {
        return 0;
    }
    let mut sorted = xs.to_vec();
    sorted.sort_unstable();
    let rank = p.checked_mul(n).map_or(n, |v| v.div_ceil(100)).clamp(1, n);
    sorted[(rank - 1) as usize]
}

/// Nearest-rank median: the 50th percentile (lower middle for even lengths).
pub fn median(xs: &[u64]) -> u64 {
    percentile(xs, 50)
}

/// The lower-middle median of `xs` (the lower of the two middles for an even count), or `None`
/// when empty.
pub fn lower_middle(xs: &[i64]) -> Option<i64> {
    let mut sorted = xs.to_vec();
    sorted.sort_unstable();
    sorted.get(sorted.len().checked_sub(1)? / 2).copied()
}

/// Whether the median positive `expected` is within half to twice the median `market` price,
/// both ends included. False when either side has nothing to take a median of.
pub fn expectation_in_band(expected: &[i64], market: &[i64]) -> bool {
    let positive: Vec<i64> = expected.iter().copied().filter(|&e| e > 0).collect();
    let (Some(e), Some(m)) = (lower_middle(&positive), lower_middle(market)) else {
        return false;
    };
    // i128 so doubling an i64 cannot overflow.
    2 * i128::from(e) >= i128::from(m) && i128::from(e) <= 2 * i128::from(m)
}

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static LIVE: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU64 = AtomicU64::new(0);

fn grow(bytes: usize) {
    let live = LIVE.fetch_add(bytes as u64, Relaxed) + bytes as u64;
    PEAK.fetch_max(live, Relaxed);
}

/// Global allocator that wraps `System` and counts live heap bytes and the peak.
pub struct Counting;

// SAFETY: every method forwards to `System` with the caller's arguments, so
// `System`'s guarantees carry over; counting only touches atomics.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: caller upholds the `GlobalAlloc::alloc` contract.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            grow(layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: caller upholds the `GlobalAlloc::alloc_zeroed` contract.
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            grow(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: caller guarantees `ptr` came from this allocator with `layout`.
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size() as u64, Relaxed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: caller guarantees `ptr`/`layout` match a live block and `new_size` is valid.
        let new = unsafe { System.realloc(ptr, layout, new_size) };
        if !new.is_null() {
            LIVE.fetch_sub(layout.size() as u64, Relaxed);
            grow(new_size);
        }
        new
    }
}

/// Heap bytes currently allocated.
pub fn live_bytes() -> u64 {
    LIVE.load(Relaxed)
}

/// Highest `live_bytes` since the last `reset_peak`.
pub fn peak_bytes() -> u64 {
    PEAK.load(Relaxed)
}

/// Set the peak to the current live bytes.
pub fn reset_peak() {
    PEAK.store(live_bytes(), Relaxed);
}

mod scenario;
pub use scenario::{growth_village, growth_village_with_accounting, growth_village_with_bank};

mod clock;
mod report;
pub use report::{HeapSample, Plan, choose, heap_explained, quick_report, render};

mod wear;
pub use wear::wear_speedup;
