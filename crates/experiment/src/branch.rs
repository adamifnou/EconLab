//! Branching runs from a checkpoint.

use econlab_kernel::hash_text;

/// The seed of branch `index` under `label`, fixed by ADR 0004 so every platform agrees.
pub fn branch_seed(label: &str, index: u64) -> u64 {
    hash_text(&format!("{label}/{index}"))
}
