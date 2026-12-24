//! The module `inventory_pricing`: a firm short of stock hires; one with plenty does not.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::employment::MONTH;
use common::number;
use common::population::id;
use common::pricing::{Firm, world, world_with_workers};

/// Firms 0 to 2 hold 24, 25 and 100 against expected demand 100, all priced above the upper bound.
fn vacancies_by_tick(ticks: u64) -> Vec<Vec<i64>> {
    let firms = [24, 25, 100].map(|inventory| Firm {
        inventory,
        price: 115,
    });
    let mut model = Model::start(world(&firms), &catalogue()).unwrap();
    (0..ticks)
        .map(|_| {
            model.step().unwrap();
            (0..3)
                .map(|firm| number(model.world(), id(firm), "vacancies"))
                .collect()
        })
        .collect()
}

#[test]
fn a_firm_below_the_lower_band_adds_a_vacancy_on_each_periods_first_tick_and_others_do_not() {
    let vacancies = vacancies_by_tick(2 * MONTH);
    for (tick, row) in vacancies.iter().enumerate() {
        let periods_started = tick as i64 / MONTH as i64 + 1;
        assert_eq!(
            row[0], periods_started,
            "firm 0 vacancies after tick {tick}"
        );
        assert_eq!(row[1], 0, "firm 1 (i = 25) after tick {tick}");
        assert_eq!(row[2], 0, "firm 2 (i = 100) after tick {tick}");
    }
}

#[test]
fn a_firm_above_the_upper_band_unlinks_one_worker_on_each_periods_first_tick() {
    // Firm 0 (i = 101) has three workers, firm 1 (i = 50) one, firm 2 (i = 101) none.
    let firms = [101, 50, 101].map(|inventory| Firm {
        inventory,
        price: 102,
    });
    let manifest = world_with_workers(&firms, &[0, 0, 0, 1]);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let linked = |model: &Model, firm: u64| {
        common::of_type(model.world(), "worker")
            .into_iter()
            .filter(|worker| {
                model.world().property(*worker, "employer").unwrap() == Value::Reference(id(firm))
            })
            .count()
    };
    let mut counts = vec![];
    for _ in 0..2 * MONTH {
        model.step().unwrap();
        counts.push([linked(&model, 0), linked(&model, 1)]);
    }
    assert_eq!(counts[0], [2, 1], "after the first tick");
    assert_eq!(
        counts[MONTH as usize - 1],
        [2, 1],
        "end of the first period"
    );
    assert_eq!(
        counts[MONTH as usize],
        [1, 1],
        "after the second period's first tick"
    );
    assert_eq!(counts[2 * MONTH as usize - 1], [1, 1]);
}
