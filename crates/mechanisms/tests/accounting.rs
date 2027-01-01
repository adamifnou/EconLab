//! The module `accounting`: balance sheets and the checks that keep them honest.

use econlab_kernel::Status;
use econlab_mechanisms::accounting::{balance_sheet, flows};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::accounting::{
    birth_world, capital_world, ending_in_two_steps_world, ending_world, ending_world_of,
    fixed_money_world, issued_world, issuing_and_minting_world, issuing_world,
    lending_to_the_ended_world, lending_world, lending_world_of, lending_world_with, minting_world,
    raising_world, repaying_world, selling_world, trading_world,
};

#[test]
fn money_row_sums_each_holder_and_the_economy_is_their_total() {
    assert!(catalogue().iter().any(|m| m.id == "accounting"));
    let model = Model::start(fixed_money_world(&[1500, 200]), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let sheet = balance_sheet(&model).unwrap();
    let money = sheet.rows.iter().find(|row| row.name == "money").unwrap();
    assert_eq!(money.total, 1700);
    assert_eq!(money.cells, [(ids[0], 1500), (ids[1], 200)]);
    assert_eq!(sheet.net_worth(ids[0]), 1500);
    assert_eq!(sheet.net_worth(ids[1]), 200);
    assert_eq!(sheet.economy(), 1700);
}

#[test]
fn lending_existing_money_moves_it_and_makes_offsetting_claims() {
    let (manifest, modules) = lending_world(&[1500, 200]);
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    assert_eq!(common::money_of(model.world(), ids[0]), 500);
    assert_eq!(common::money_of(model.world(), ids[1]), 1200);
    let sheet = balance_sheet(&model).unwrap();
    let row = |name: &str| sheet.rows.iter().find(|row| row.name == name).unwrap();
    assert_eq!(row("money").total, 1700);
    let claims = row("claims");
    assert_eq!(claims.cells, [(ids[0], 1000), (ids[1], -1000)]);
    assert_eq!(claims.total, 0);
    assert!(!claims.exempt);
    assert_eq!(sheet.net_worth(ids[0]), 1500);
    assert_eq!(sheet.net_worth(ids[1]), 200);
    assert_eq!(sheet.economy(), 1700);
}

#[test]
fn issued_money_is_the_issuers_liability_and_fixed_money_is_exempt() {
    let model = Model::start(issued_world(&[100, 100, 100]), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let sheet = balance_sheet(&model).unwrap();
    let money = sheet.rows.iter().find(|row| row.name == "money").unwrap();
    assert_eq!(
        money.cells,
        [(ids[0], -300), (ids[1], 100), (ids[2], 100), (ids[3], 100)]
    );
    assert_eq!(money.total, 0);
    assert!(!money.exempt);
    assert_eq!(sheet.economy(), 0);

    let model = Model::start(fixed_money_world(&[1500, 200]), &catalogue()).unwrap();
    let sheet = balance_sheet(&model).unwrap();
    assert!(
        sheet
            .rows
            .iter()
            .find(|row| row.name == "money")
            .unwrap()
            .exempt
    );
}

#[test]
fn capital_is_valued_at_labour_needed_times_the_lowest_wage_asked_by_a_worker_holding_labour() {
    // Workers asking 5 and 8 hold labour; the one asking 3 holds none and is ignored.
    let model = Model::start(capital_world(true), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let sheet = balance_sheet(&model).unwrap();
    let row = |name: &str| sheet.rows.iter().position(|row| row.name == name);
    // Fixed order: money, then claims (if present), then real_assets last.
    assert_eq!(row("money"), Some(0));
    assert_eq!(row("real_assets"), Some(sheet.rows.len() - 1));
    let assets = &sheet.rows[row("real_assets").unwrap()];
    assert_eq!(assets.cells, [(ids[3], 100)]);
    assert_eq!(assets.total, 100);
    assert!(assets.exempt);
    assert_eq!(sheet.economy(), 400);

    // Nobody holds labour: no price, so no value.
    let model = Model::start(capital_world(false), &catalogue()).unwrap();
    let sheet = balance_sheet(&model).unwrap();
    let assets = sheet.rows.last().unwrap();
    assert_eq!(assets.name, "real_assets");
    assert!(assets.cells.is_empty());
    assert_eq!(assets.total, 0);
    assert_eq!(sheet.economy(), 300);
}

#[test]
fn a_claim_with_a_negative_principal_stops_the_step_naming_the_claim() {
    let (manifest, modules) = lending_world_of(&[1500, 200], -5);
    let mut model = Model::start(manifest, &modules).unwrap();
    let error = model.step().unwrap_err().to_string();
    // The refused claim would have been the third entity: id 2.
    assert!(error.contains("EntityId(2)"), "{error}");
    assert!(error.contains("principal"), "{error}");
    // Nothing of the refused transaction remains.
    assert_eq!(model.tick(), 0);
    assert_eq!(model.world().entity_ids().count(), 2);
}

#[test]
fn a_claim_without_a_debtor_stops_the_step_naming_the_claim() {
    let (manifest, modules) = lending_world_with(&[1500, 200], 1000, true);
    let mut model = Model::start(manifest, &modules).unwrap();
    let error = model.step().unwrap_err().to_string();
    assert!(error.contains("EntityId(2)"), "{error}");
    assert!(error.contains("debtor"), "{error}");
    assert_eq!(model.tick(), 0);
    assert_eq!(model.world().entity_ids().count(), 2);
}

#[test]
fn ending_the_debtor_of_an_open_claim_is_refused_but_ending_anyone_else_is_not() {
    let (manifest, modules) = ending_world(1);
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    let error = model.step().unwrap_err().to_string();
    assert!(error.contains("EntityId(3)"), "{error}");
    assert!(error.contains("debtor"), "{error}");
    assert_eq!(model.tick(), 1);
    assert_eq!(model.world().status(ids[1]), Ok(Status::Active));
    assert_eq!(common::money_of(model.world(), ids[1]), 1200);

    // Control: C owes nothing, so ending it is fine.
    let (manifest, modules) = ending_world(2);
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.step(), Ok(2));
    assert_eq!(model.world().status(ids[2]), Ok(Status::Ended));
}

#[test]
fn only_principal_or_arrears_keep_a_claim_open_so_the_debtor_may_end_without_them() {
    // Principal 0, arrears 0: the rate and the accrual date do not keep it open.
    let (manifest, modules) = ending_world_of([0, 0, 500, 1]);
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.step(), Ok(2));
    assert_eq!(model.world().status(ids[1]), Ok(Status::Ended));

    // Arrears of 7 on a claim with no principal do.
    let (manifest, modules) = ending_world_of([0, 7, 500, 1]);
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    let error = model.step().unwrap_err().to_string();
    assert!(error.contains("EntityId(3)"), "{error}");
    assert!(error.contains("arrears"), "{error}");
    assert_eq!(model.world().status(ids[1]), Ok(Status::Active));
}

#[test]
fn accounting_refuses_to_install_unless_its_phase_is_the_last() {
    let last = fixed_money_world(&[5]).phases.last().unwrap().clone();
    assert_eq!(last, "consumption");
    for phase in ["demographics", "settlement", "nowhere"] {
        let mut manifest = fixed_money_world(&[5]);
        for (name, value) in &mut manifest.modules[1].parameters {
            if name == "phase" {
                *value = econlab_kernel::Value::String(phase.to_string());
            }
        }
        match Model::start(manifest, &catalogue()).err() {
            Some(econlab_model::ManifestError::Install { module, reason }) => {
                assert_eq!(module, "accounting", "{phase}: {reason}");
                assert!(reason.contains(phase), "{phase}: {reason}");
                assert!(reason.contains("last"), "{phase}: {reason}");
            }
            other => panic!("{phase}: expected an install refusal, got {other:?}"),
        }
    }
}

#[test]
fn the_tick_end_check_stops_the_step_naming_the_row_that_does_not_sum_to_zero() {
    let model = Model::start(issued_world(&[100, 100, 100]), &catalogue()).unwrap();
    let saved = model.save().unwrap();

    // Control: as saved, the books balance and the step goes through.
    let mut loaded = Model::load(&saved, &catalogue()).unwrap();
    assert_eq!(loaded.step(), Ok(1));

    // One household edited to hold 101: 301 held against 300 issued.
    let household = r#""status":"Active","created_at":0,"values":[{"Integer":100}]"#;
    assert!(saved.contains(household));
    let edited = saved.replacen(household, &household.replace("100", "101"), 1);
    let mut loaded = Model::load(&common::accounting::resealed(&edited), &catalogue()).unwrap();
    let ids: Vec<_> = loaded.world().entity_ids().collect();
    assert_eq!(common::money_of(loaded.world(), ids[1]), 101);
    match loaded.step() {
        Err(econlab_kernel::StepError::Process {
            tick: 1,
            process,
            reason,
            ..
        }) => {
            assert!(process.starts_with("accounting/"), "{process}");
            assert!(reason.contains("money"), "{reason}");
        }
        other => panic!("expected the accounting check to stop the step, got {other:?}"),
    }
    assert_eq!(loaded.tick(), 0);
}

#[test]
fn the_flow_matrix_shows_each_kind_netting_to_zero_and_each_entitys_saving() {
    let (manifest, modules) = trading_world(&[1000, 100]);
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(common::money_of(model.world(), ids[0]), 980);
    assert_eq!(common::money_of(model.world(), ids[1]), 120);
    let events = model.take_events();
    let flows = flows(&model, &events).unwrap();
    let names: Vec<_> = flows.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["sale", "wage"]);
    assert_eq!(flows.rows[0].cells, [(ids[0], 30), (ids[1], -30)]);
    assert_eq!(flows.rows[1].cells, [(ids[0], -50), (ids[1], 50)]);
    assert!(flows.rows.iter().all(|row| row.total == 0));
    assert_eq!(flows.saving, [(ids[0], -20), (ids[1], 20)]);
    assert!(flows.revaluation.is_empty());
}

#[test]
fn issuing_money_is_a_flow_row_against_the_issuer_and_saves_for_the_holders() {
    let mut model = Model::start(issuing_world(&[100, 100, 100], 30), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    for id in &ids[1..] {
        assert_eq!(common::money_of(model.world(), *id), 110);
    }
    let events = model.take_events();
    let flows = flows(&model, &events).unwrap();
    assert_eq!(flows.rows.len(), 1);
    let issue = &flows.rows[0];
    assert_eq!(issue.name, "issue");
    assert_eq!(
        issue.cells,
        [(ids[0], -30), (ids[1], 10), (ids[2], 10), (ids[3], 10)]
    );
    assert_eq!(issue.total, 0);
    // The issuer's net worth falls by what it issued; each holder's rises by its share.
    assert_eq!(
        flows.saving,
        [(ids[0], -30), (ids[1], 10), (ids[2], 10), (ids[3], 10)]
    );
}

#[test]
fn a_higher_wage_revalues_the_firms_capital_without_any_saving() {
    let (manifest, modules) = raising_world();
    let mut model = Model::start(manifest, &modules).unwrap();
    let firm = model.world().entity_ids().nth(3).unwrap();
    model.take_events();
    let before = balance_sheet(&model).unwrap();
    assert_eq!(before.net_worth(firm), 100);
    assert_eq!(model.step(), Ok(1));
    let events = model.take_events();
    let flows = flows(&model, &events).unwrap();
    let after = balance_sheet(&model).unwrap();
    assert_eq!(after.net_worth(firm), 120);
    assert_eq!(flows.revaluation, [(firm, 20)]);
    assert!(flows.saving.is_empty(), "{:?}", flows.saving);
    assert!(flows.rows.iter().all(|row| row.cells.is_empty()));
    let of = |list: &[(econlab_kernel::EntityId, i64)]| {
        list.iter().find(|(id, _)| *id == firm).map_or(0, |c| c.1)
    };
    assert_eq!(
        after.net_worth(firm) - before.net_worth(firm),
        of(&flows.saving) + of(&flows.revaluation)
    );
}

#[test]
fn lending_money_is_not_saving_because_the_claim_offsets_it() {
    let (manifest, modules) = lending_world(&[1500, 200]);
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    let events = model.take_events();
    let flows = flows(&model, &events).unwrap();
    let names: Vec<_> = flows.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["lend"]);
    assert_eq!(flows.rows[0].cells, [(ids[0], -1000), (ids[1], 1000)]);
    assert!(flows.saving.is_empty(), "{:?}", flows.saving);
    assert!(flows.revaluation.is_empty());
}

#[test]
fn a_newborns_starting_money_enters_the_flows_at_its_creation_value() {
    let (manifest, modules) = birth_world(&[1000, 200]);
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    let newborn = model.world().entity_ids().nth(2).unwrap();
    assert_eq!(common::money_of(model.world(), ids[0]), 945);
    assert_eq!(common::money_of(model.world(), newborn), 55);
    let events = model.take_events();
    let flows = flows(&model, &events).unwrap();
    let names: Vec<_> = flows.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["birth", "gift"]);
    assert_eq!(flows.rows[0].cells, [(ids[0], -50), (newborn, 50)]);
    assert_eq!(flows.rows[1].cells, [(ids[0], -5), (newborn, 5)]);
    assert_eq!(flows.saving, [(ids[0], -55), (newborn, 55)]);
    assert!(flows.revaluation.is_empty());
}

#[test]
fn repaying_part_of_a_loan_leaves_the_lenders_and_borrowers_saving_at_zero() {
    let (manifest, modules) = repaying_world();
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(common::money_of(model.world(), ids[0]), 900);
    assert_eq!(common::money_of(model.world(), ids[1]), 800);
    let events = model.take_events();
    let flows = flows(&model, &events).unwrap();
    let names: Vec<_> = flows.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["lend", "repay"]);
    assert_eq!(flows.rows[0].cells, [(ids[0], -1000), (ids[1], 1000)]);
    assert_eq!(flows.rows[1].cells, [(ids[0], 400), (ids[1], -400)]);
    assert!(flows.saving.is_empty(), "{:?}", flows.saving);
}

#[test]
fn the_tick_end_check_stops_money_from_nothing_naming_the_kind() {
    let (manifest, modules) = minting_world(&[100, 100]);
    let mut model = Model::start(manifest, &modules).unwrap();
    match model.step() {
        Err(econlab_kernel::StepError::Process {
            tick: 1,
            process,
            reason,
            ..
        }) => {
            assert!(process.starts_with("accounting/"), "{process}");
            assert!(reason.contains("gift"), "{reason}");
        }
        other => panic!("expected the accounting check to stop the step, got {other:?}"),
    }
    assert_eq!(model.tick(), 0);
}

#[test]
fn honest_worlds_run_30_days_without_the_check_complaining() {
    let worlds = [
        (
            "issuing",
            (issuing_world(&[100, 100, 100], 30), catalogue()),
        ),
        ("lending", lending_world(&[1500, 200])),
        ("repaying", repaying_world()),
        ("raising", raising_world()),
        ("trading", trading_world(&[1000, 100])),
        ("birth", birth_world(&[1000, 200])),
    ];
    for (name, (manifest, modules)) in worlds {
        let mut model = Model::start(manifest, &modules).unwrap();
        for day in 1..=30 {
            assert_eq!(model.step(), Ok(day), "{name}");
        }
    }
}

/// What a sheet and a flow matrix say once the ids are forgotten: sorted amounts.
fn without_ids(model: &mut Model) -> Vec<Vec<i64>> {
    let sheet = balance_sheet(model).unwrap();
    let events = model.take_events();
    let flows = flows(model, &events).unwrap();
    let mut out = vec![];
    for row in sheet.rows.iter().chain(&flows.rows) {
        let mut amounts: Vec<i64> = row.cells.iter().map(|c| c.1).collect();
        amounts.sort();
        out.push(amounts);
        out.push(vec![row.total]);
    }
    for list in [&flows.saving, &flows.revaluation] {
        let mut amounts: Vec<i64> = list.iter().map(|c| c.1).collect();
        amounts.sort();
        out.push(amounts);
    }
    out.push(vec![sheet.economy()]);
    out
}

#[test]
fn entities_created_in_another_order_give_the_same_sheet_and_flows_by_role() {
    let run = |balances: &[i64]| {
        let mut model = Model::start(issuing_world(balances, 30), &catalogue()).unwrap();
        model.take_events();
        assert_eq!(model.step(), Ok(1));
        without_ids(&mut model)
    };
    assert_eq!(run(&[100, 200, 300]), run(&[300, 200, 100]));
    assert_eq!(run(&[100, 200, 300]), run(&[200, 300, 100]));
}

#[test]
fn with_two_bad_checks_in_one_tick_the_first_in_the_fixed_order_is_named() {
    // The `money` row is off from the start and the 7 minted breaks the `gift` flow; the row
    // comes first.
    let (manifest, modules) = issuing_and_minting_world();
    let mut model = Model::start(manifest, &modules).unwrap();
    match model.step() {
        Err(econlab_kernel::StepError::Process {
            process, reason, ..
        }) => {
            assert!(process.starts_with("accounting/"), "{process}");
            assert!(reason.contains("money"), "{reason}");
            assert!(!reason.contains("gift"), "{reason}");
        }
        other => panic!("expected the accounting check to stop the step, got {other:?}"),
    }
}

#[test]
fn a_saved_and_loaded_world_with_accounting_matches_an_uninterrupted_one() {
    let worlds = [
        ("lending", lending_world(&[1500, 200])),
        (
            "issuing",
            (issuing_world(&[100, 200, 300], 30), catalogue()),
        ),
    ];
    for (name, (manifest, modules)) in worlds {
        let mut whole = Model::start(manifest.clone(), &modules).unwrap();
        let mut halves = Model::start(manifest, &modules).unwrap();
        for day in 1..=10 {
            assert_eq!(halves.step(), Ok(day), "{name}");
        }
        halves.take_events();
        let mut halves = Model::load(&halves.save().unwrap(), &modules).unwrap();
        for day in 1..=20 {
            assert_eq!(whole.step(), Ok(day), "{name}");
            if day > 10 {
                assert_eq!(halves.step(), Ok(day), "{name}");
            }
        }
        assert_eq!(common::observe(&halves), common::observe(&whole), "{name}");
        let sheet = |model: &Model| format!("{:?}", balance_sheet(model).unwrap());
        assert_eq!(sheet(&halves), sheet(&whole), "{name}");
    }
}

/// Runs the ending world's steps and returns the error of the first that fails, with the model.
fn refused_step(
    manifest: econlab_model::Manifest,
    modules: &[econlab_model::Module],
) -> (String, Model) {
    let mut model = Model::start(manifest, modules).unwrap();
    for _ in 0..4 {
        match model.step() {
            Ok(_) => {}
            Err(error) => return (error.to_string(), model),
        }
    }
    panic!("no step was refused");
}

#[test]
fn the_claim_entity_itself_cannot_end_while_it_is_owed() {
    let (manifest, modules) = ending_world(3);
    let (error, model) = refused_step(manifest, &modules);
    assert!(error.contains("EntityId(3)"), "{error}");
    assert_eq!(model.tick(), 1);
}

#[test]
fn the_creditor_of_an_open_claim_cannot_end() {
    let (manifest, modules) = ending_world(0);
    let (error, model) = refused_step(manifest, &modules);
    assert!(error.contains("EntityId(3)"), "{error}");
    assert_eq!(model.tick(), 1);
}

#[test]
fn a_debtor_cannot_slip_away_by_going_inactive_first() {
    let (manifest, modules) = ending_in_two_steps_world(1);
    let mut model = Model::start(manifest, &modules).unwrap();
    let debtor = model.world().entity_ids().nth(1).unwrap();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.step(), Ok(2));
    assert_eq!(model.world().status(debtor), Ok(Status::Inactive));
    let error = model.step().unwrap_err().to_string();
    assert!(error.contains("EntityId(3)"), "{error}");
    assert_eq!(model.world().status(debtor), Ok(Status::Inactive));
}

#[test]
fn a_claim_cannot_be_made_on_an_ended_entity() {
    let (manifest, modules) = lending_to_the_ended_world();
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.step(), Ok(2));
    // The kernel refuses it when the reference is set, in the lending process, before
    // accounting's own check is reached.
    match model.step() {
        Err(econlab_kernel::StepError::Process {
            tick: 3,
            process,
            reason,
            ..
        }) => {
            assert!(process.starts_with("late_lend/"), "{process}");
            assert!(reason.contains("debtor"), "{reason}");
            assert!(reason.contains("ended"), "{reason}");
        }
        other => panic!("expected the kernel to refuse the claim, got {other:?}"),
    }
    assert_eq!(model.tick(), 2);
}

#[test]
fn selling_a_claim_moves_money_and_creditor_together_so_nobody_saves() {
    let (manifest, modules) = selling_world();
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    model.take_events();
    assert_eq!(model.step(), Ok(2));
    let events = model.take_events();
    let flows = flows(&model, &events).unwrap();
    let names: Vec<_> = flows.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["sell_claim"]);
    assert_eq!(flows.rows[0].cells, [(ids[0], 1000), (ids[2], -1000)]);
    assert!(flows.saving.is_empty(), "{:?}", flows.saving);
    let sheet = balance_sheet(&model).unwrap();
    let claims = sheet.rows.iter().find(|row| row.name == "claims").unwrap();
    assert_eq!(claims.cells, [(ids[1], -1000), (ids[2], 1000)]);
}
