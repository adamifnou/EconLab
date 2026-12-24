//! The module `job_search`: unemployed workers sample vacancies and take the best acceptable wage.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::number;
use common::population::id;
use common::search::world;

/// Reservation wage 100. Firm 1 pays 90 (below it), firm 2 pays 150, firm 3 pays 200 but has no
/// vacancy, firm 4 pays 120 with two vacancies.
const FIRMS: [(i64, i64); 4] = [(90, 1), (150, 1), (200, 0), (120, 2)];

#[test]
fn an_unemployed_worker_takes_the_highest_wage_it_accepts_among_firms_with_vacancies() {
    for seed in 0..8 {
        let mut manifest = world(100, &FIRMS, 10, true);
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.step().unwrap();
        let world = model.world();
        assert_eq!(
            world.property(id(0), "employer"),
            Ok(Value::Reference(id(2))),
            "seed {seed}"
        );
        let vacancies: Vec<i64> = (1..=4)
            .map(|firm| number(world, id(firm), "vacancies"))
            .collect();
        assert_eq!(vacancies, [1, 0, 0, 2], "seed {seed}");
    }
}
