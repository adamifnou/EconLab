//! Branching runs from a checkpoint.

use econlab_experiment::branch_seed;
use econlab_kernel::hash_text;

#[test]
fn a_branch_seed_is_the_hash_of_label_slash_index_and_is_the_same_everywhere() {
    assert_eq!(branch_seed("drought", 3), hash_text("drought/3"));
    assert_eq!(branch_seed("drought", 3), 8_564_988_116_961_744_915);
}
