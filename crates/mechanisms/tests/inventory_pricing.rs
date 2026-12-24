//! The module `inventory_pricing`: a firm short of stock hires; one with plenty does not.

use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::employment::MONTH;
use common::number;
use common::population::id;
use common::pricing::{Firm, world};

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
