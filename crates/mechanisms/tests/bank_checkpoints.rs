//! A bank world saved mid-period and loaded carries on exactly as an uninterrupted run.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::bank::{bank_world, churn};
use common::{observe, uses};

fn manifest() -> econlab_model::Manifest {
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 0);
    manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap()
        .count = 4;
    // A quarter of the principal is due each month, so claims stay open with remainders, while
    // the churn drains some firms into arrears.
    common::set_parameter(&mut manifest, "bank", "repay_bp", Value::Integer(2500));
    manifest.modules.push(uses("churn"));
    manifest
}

fn modules() -> Vec<econlab_model::Module> {
    let mut modules = catalogue();
    modules.push(churn());
    modules
}

#[test]
fn a_bank_world_saved_mid_period_and_loaded_matches_an_uninterrupted_run() {
    let mut whole = Model::start(manifest(), &modules()).unwrap();
    let mut days = vec![];
    for day in 1..=210 {
        assert_eq!(whole.step(), Ok(day));
        days.push((observe(&whole), format!("{:?}", whole.take_events())));
    }

    let mut model = Model::start(manifest(), &modules()).unwrap();
    for _ in 1..=155 {
        model.step().unwrap();
        model.take_events();
    }
    // Claims, remainders and `accrued_since` are in play by now, and a firm drained on day 149 has
    // been in arrears since the servicing on day 150 (its hiring is 0 then, so it borrowed no
    // cash for the interest).
    let loans: Vec<_> = model.world().living("loan").collect();
    assert!(!loans.is_empty());
    assert!(
        loans
            .iter()
            .any(|l| common::number(model.world(), *l, "remainder") > 0)
    );
    assert!(
        loans
            .iter()
            .any(|l| common::number(model.world(), *l, "arrears") > 0)
    );
    let text = model.save().unwrap();
    assert_eq!(model.save().unwrap(), text);
    let mut loaded = Model::load(&text, &modules()).unwrap();
    assert_eq!(loaded.tick(), 155);
    assert_eq!(loaded.save().unwrap(), text);
    for day in 156..=210 {
        assert_eq!(loaded.step(), Ok(day));
        assert_eq!(
            observe(&loaded),
            days[day as usize - 1].0,
            "state on day {day}"
        );
        assert_eq!(
            format!("{:?}", loaded.take_events()),
            days[day as usize - 1].1,
            "events on day {day}"
        );
    }
}
