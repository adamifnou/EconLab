//! The AC-20 memory verdict: is live heap growth explained by the entities added?
//!
//! `heap_explained(first, last)` uses whole numbers only:
//! - `per_entity = first.heap / (first.living + first.ended)`
//! - `added = (last.living + last.ended).saturating_sub(first.living + first.ended)`
//! - explained iff (a) first has at least one entity, (b) `last.living` is in
//!   `first.living / 2 ..= first.living + first.living / 2` (inclusive), and
//!   (c) `last.heap <= first.heap + added * per_entity`.

use econlab_bench::{HeapSample, heap_explained};

fn sample(heap: u64, living: u64, ended: u64) -> HeapSample {
    HeapSample {
        heap,
        living,
        ended,
    }
}

#[test]
fn heap_growth_is_explained_only_by_added_entities_in_a_level_population() {
    // 1000 bytes over 10 entities: 100 bytes each.
    let first = sample(1000, 10, 0);

    // 3 entities added (12 living + 1 ended - 10): bound is 1000 + 3 * 100 = 1300.
    assert!(heap_explained(&first, &sample(1300, 12, 1)), "at the bound");
    assert!(!heap_explained(&first, &sample(1301, 12, 1)), "one over");

    // Shrinking or unchanged heap is explained.
    assert!(heap_explained(&first, &sample(500, 10, 0)));
    assert!(heap_explained(&first, &sample(1000, 10, 0)));

    // Living must stay in 5..=15, inclusive, even if the heap is fine.
    assert!(heap_explained(&first, &sample(1000, 15, 0)), "+50% edge");
    assert!(heap_explained(&first, &sample(1000, 5, 5)), "-50% edge");
    assert!(!heap_explained(&first, &sample(1000, 16, 0)), "above +50%");
    assert!(!heap_explained(&first, &sample(1000, 4, 0)), "below -50%");

    // No entities at the start: nothing to explain growth with.
    assert!(!heap_explained(&sample(0, 0, 0), &sample(0, 0, 0)));
}
