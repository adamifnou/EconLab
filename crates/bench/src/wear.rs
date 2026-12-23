//! How much faster the business wear step is than drawing once per unit of capital.

use econlab_kernel::Random;
use econlab_mechanisms::{catalogue, maths};
use econlab_model::{Model, ModuleUse};

use crate::clock::Stopwatch;
use crate::scenario::growth_village;

const UNITS: i64 = 10_000_000;
const WEAR: i64 = 50;

/// Whole microseconds for `maths::worn_each` over ten million units at wear 50 (fastest of 3
/// runs), and for one tick of a model whose one business holds that capital (fastest of 5
/// ticks). The fastest run is the least disturbed by a busy machine. Setup is not timed; the
/// tick's other work (close, pay, found) is a handful of entities.
pub fn wear_speedup() -> (u64, u64) {
    let loop_micros = (0..3)
        .map(|_| {
            let watch = Stopwatch::start();
            maths::worn_each(&mut Random::new(1, "wear"), UNITS, WEAR)
                .expect("the draws are in range");
            watch.micros()
        })
        .min()
        .expect("three runs");

    let mut manifest = growth_village(1);
    let bakery = manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "bakery")
        .expect("the village has a bakery");
    bakery.stocks.retain(|(name, _)| name != "capital");
    bakery.stocks.push(("capital".to_string(), UNITS));
    let business: &mut ModuleUse = manifest
        .modules
        .iter_mut()
        .find(|module| module.id == "business")
        .expect("the village uses business");
    business.parameters.retain(|(name, _)| name != "wear");
    business
        .parameters
        .push(("wear".to_string(), econlab_kernel::Value::Integer(WEAR)));
    let mut model = Model::start(manifest, &catalogue()).expect("the scenario starts");
    let step_micros = (0..5)
        .map(|_| {
            let watch = Stopwatch::start();
            model.step().expect("the tick's checks pass");
            watch.micros()
        })
        .min()
        .expect("five ticks");
    (loop_micros, step_micros)
}
