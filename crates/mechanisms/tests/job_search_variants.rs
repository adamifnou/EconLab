//! The `job_search` variants: first-acceptable acceptance and on-the-job search (ticket 65).

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::population::id;
use common::search::world;

/// Worker 0 (omega 60) meets firms 1, 2, 3 paying 50, 70, 90, one vacancy each, in a keyed random
/// order we do not reproduce. Proof by seeds: with `accept = "first"` and sample 3 the worker
/// never takes 50 (below omega), so across 40 seeds both 70 and 90 must occur (a fixed "best"
/// rule would never give 70). The default (best of m) takes 90 for every seed. A "random
/// acceptable firm" rule is excluded by the visit order being one shuffle truncated to the sample:
/// for the same seed, sample 1 visits exactly the first firm of the sample 3 order. So if sample 1
/// hired the worker, sample 3 must pick that same firm; if sample 1 met the 50, sample 3 must pick
/// some firm paying at least omega.
fn employer(accept: Option<&str>, sample: i64, seed: u64) -> Value {
    let mut manifest = world(60, &[(50, 1), (70, 1), (90, 1)], sample, true);
    manifest.seed = seed;
    if let Some(accept) = accept {
        manifest
            .modules
            .iter_mut()
            .find(|used| used.id == "job_search")
            .unwrap()
            .parameters
            .push(("accept".to_string(), Value::String(accept.to_string())));
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.step().unwrap();
    model.world().property(id(0), "employer").unwrap()
}

#[test]
fn first_acceptable_takes_the_first_firm_paying_at_least_omega_where_best_of_m_takes_the_highest() {
    let (mut seventy, mut ninety) = (0, 0);
    for seed in 0..40 {
        assert_eq!(
            employer(None, 3, seed),
            Value::Reference(id(3)),
            "seed {seed}: best of m takes 90"
        );
        let first_visit = employer(Some("first"), 1, seed);
        let chosen = employer(Some("first"), 3, seed);
        if first_visit == Value::Null {
            assert_ne!(
                chosen,
                Value::Null,
                "seed {seed}: sample 3 finds an acceptable firm"
            );
        } else {
            assert_eq!(
                chosen, first_visit,
                "seed {seed}: the first firm of the order"
            );
        }
        match chosen {
            Value::Reference(firm) if firm == id(2) => seventy += 1,
            Value::Reference(firm) if firm == id(3) => ninety += 1,
            other => panic!("seed {seed}: first acceptable took {other:?}"),
        }
    }
    assert!(
        seventy > 0 && ninety > 0,
        "70 taken {seventy} times, 90 taken {ninety} times"
    );
}
