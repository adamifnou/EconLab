//! The module `bank`: capitalisation at install, and later the loans it makes.

use econlab_kernel::{Status, Value};
use econlab_mechanisms::accounting::balance_sheet;
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, GroupValue, Model, Spread};

mod common;
use common::bank::bank_world;
use common::number;

#[test]
fn the_owner_pays_in_the_capital_at_install_destroying_its_deposit() {
    let mut model = Model::start(bank_world(), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (c, h, lender) = (ids[0], ids[1], ids[2]);
    // H held 5,000 and pays in the 2,000 of `bank_parameters`.
    assert_eq!(number(model.world(), h, "money"), 3000);
    assert_eq!(number(model.world(), lender, "destroyed"), 2000);
    assert_eq!(number(model.world(), lender, "issued"), 0);

    let events = model.take_events();
    let capitalised: Vec<_> = events
        .iter()
        .filter(|event| event.info.kind == "capitalise")
        .collect();
    assert_eq!(capitalised.len(), 1);
    assert_eq!(capitalised[0].info.tick, 0);

    // Accounting names the bank: deposits 3,000 are H's money and the lender's liability, and
    // reserves are C's issued less destroyed, held by the lender.
    let sheet = balance_sheet(&model).unwrap();
    let cell = |name: &str, id| {
        let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
        assert_eq!(row.total, 0, "{name}");
        row.cells.iter().find(|(who, _)| *who == id).map(|c| c.1)
    };
    assert_eq!(cell("money", h), Some(3000));
    assert_eq!(cell("money", lender), Some(-3000));
    assert_eq!(cell("reserves", lender), Some(5000));
    assert_eq!(cell("reserves", c), Some(-5000));
    // Equity 2,000: deposits 3,000 = reserves 5,000 + loans 0 - equity 2,000.
    let (deposits, reserves, loans, equity) = (3000, 5000, 0, sheet.net_worth(lender));
    assert_eq!(equity, 2000);
    assert_eq!(deposits, reserves + loans - equity);
}

#[test]
fn a_firm_short_of_cash_borrows_and_the_loan_creates_money() {
    // F holds 0 and wants hiring 10 x per 100 = 1,000. Servicing is monthly, so it does not fire
    // on day 1.
    let mut manifest = bank_world();
    let firm = manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap();
    firm.values
        .push(("hiring".to_string(), Value::Integer(10).into()));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h, lender, firm) = (ids[1], ids[2], ids[3]);
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    let events = model.take_events();
    assert_eq!(events.iter().filter(|e| e.info.kind == "lend").count(), 1);

    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(loans.len(), 1);
    let loan = |name: &str| model.world().property(loans[0], name).unwrap();
    assert_eq!(loan("creditor"), Value::Reference(lender));
    assert_eq!(loan("debtor"), Value::Reference(firm));
    assert_eq!(loan("principal"), Value::Integer(1000));
    assert_eq!(loan("rate_bp"), Value::Integer(1200));
    assert_eq!(loan("accrued_since"), Value::Integer(1));
    assert_eq!(loan("remainder"), Value::Integer(0));
    assert_eq!(loan("arrears"), Value::Integer(0));
    assert_eq!(number(model.world(), firm, "money"), 1000);
    assert_eq!(number(model.world(), lender, "issued"), 1000);
    assert_eq!(number(model.world(), lender, "destroyed"), 2000);

    let sheet = balance_sheet(&model).unwrap();
    let cell = |name: &str, id| {
        let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
        assert_eq!(row.total, 0, "{name}");
        row.cells.iter().find(|(who, _)| *who == id).map(|c| c.1)
    };
    assert_eq!(cell("claims", lender), Some(1000));
    assert_eq!(cell("claims", firm), Some(-1000));
    // Deposits (H 3,000 and F 1,000) = reserves + loans - equity, and the supply is up 1,000.
    assert_eq!(cell("money", h), Some(3000));
    assert_eq!(cell("money", firm), Some(1000));
    assert_eq!(cell("money", lender), Some(-4000));
    assert_eq!(cell("reserves", lender), Some(5000));
    assert_eq!(sheet.net_worth(lender), 2000);
    assert_eq!(4000, 5000 + 1000 - 2000);
}

/// The loans and `lend` events after day 1 of a world where F holds `money` and wants `hiring`
/// hours at `per` 100.
fn day_one(money: i64, hiring: i64) -> (Vec<i64>, usize, i64) {
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, money, hiring);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let firm = model.world().entity_ids().nth(3).unwrap();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    let lends = model
        .take_events()
        .iter()
        .filter(|e| e.info.kind == "lend")
        .count();
    let principals = model
        .world()
        .living("loan")
        .map(|id| number(model.world(), id, "principal"))
        .collect();
    (principals, lends, number(model.world(), firm, "money"))
}

#[test]
fn a_firm_borrows_only_the_gap_between_what_it_needs_and_holds() {
    // Needing 1,000 and holding 400, F borrows 600.
    assert_eq!(day_one(400, 10), (vec![600], 1, 1000));
    // Holding 1,200, it borrows nothing: no claim, no `lend` event.
    assert_eq!(day_one(1200, 10), (vec![], 0, 1200));
}

/// On day 11 (before planning) F's hiring rises to 15, so that it wants 1,500.
fn raise_hiring() -> econlab_model::Module {
    common::module("raise_hiring", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("raise", "demographics", |tick| {
            if tick.number() == 11 {
                let firm = tick.entity_ids().nth(3).unwrap();
                let mut tx = tick.begin("raise", None, &[], &[])?;
                tx.set_property(firm, "hiring", Value::Integer(15))?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn a_second_draw_tops_up_the_same_claim_and_carries_the_interest_so_far() {
    // F draws 1,000 on day 1 (the first lending tick, so every tick is the ticket's plus 1) and
    // tops up by 500 ten ticks later, on day 11. Servicing is monthly, at tick 30.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 10);
    manifest.modules.push(common::uses("raise_hiring"));
    let mut modules = catalogue();
    modules.push(raise_hiring());
    let mut model = Model::start(manifest, &modules).unwrap();
    for day in 1..=11 {
        assert_eq!(model.step(), Ok(day));
    }
    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(loans.len(), 1);
    let loan = |name: &str| number(model.world(), loans[0], name);
    assert_eq!(loan("principal"), 1500);
    assert_eq!(loan("accrued_since"), 11);
    // 1,000 x 1,200 x 10 ticks, in units of 1 / (10,000 x 360).
    assert_eq!(loan("remainder"), 12_000_000);
    let firm = model.world().entity_ids().nth(3).unwrap();
    assert_eq!(number(model.world(), firm, "money"), 1500);

    // On to the servicing at tick 30: 19 ticks at 1,500 since day 11, plus the carried 12,000,000:
    // (1,500 x 1,200 x 19 + 12,000,000) / 3,600,000 = 46,200,000 / 3,600,000 = 12 paid, and
    // 46,200,000 - 12 x 3,600,000 = 3,000,000 left. The instalment is ceil(1,500 x 25%) = 375.
    for day in 12..=29 {
        assert_eq!(model.step(), Ok(day));
    }
    model.take_events();
    assert_eq!(model.step(), Ok(30));
    let events = model.take_events();
    assert_eq!(paid_by(&events, firm, "interest"), vec![12]);
    assert_eq!(paid_by(&events, firm, "repay"), vec![375]);
    let loan = |name: &str| number(model.world(), loans[0], name);
    assert_eq!(loan("remainder"), 3_000_000);
    assert_eq!(loan("principal"), 1125);
}

#[test]
fn interest_is_exact_over_a_year_carrying_the_remainder() {
    // A claim of 100,000 at 500 bp exists from tick 0 (accrued_since 0, creditor B, debtor F), so
    // twelve full 30-tick periods fit in 360 ticks (a draw on day 1 would make the first 29).
    // F holds 10,000 and hires nothing, so it never borrows or tops up; `repay_bp` is 0, so the
    // principal stays put.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 10_000, 0);
    common::set_parameter(&mut manifest, "bank", "repay_bp", Value::Integer(0));
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("lender", 2)),
            ("debtor".to_string(), spread("firm", 3)),
            ("principal".to_string(), Value::Integer(100_000).into()),
            ("rate_bp".to_string(), Value::Integer(500).into()),
            ("accrued_since".to_string(), Value::Integer(0).into()),
            ("remainder".to_string(), Value::Integer(0).into()),
            ("arrears".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (lender, firm, loan) = (ids[2], ids[3], ids[4]);
    model.take_events();
    let mut paid = vec![];
    for tick in 1..=360 {
        assert_eq!(model.step(), Ok(tick));
        for event in model.take_events() {
            if event.info.kind != "interest" {
                continue;
            }
            assert_eq!(event.info.tick % 30, 0);
            let changes = common::property_changes(&event);
            let amount = |id, name: &str| {
                let change = changes.iter().find(|c| c.0 == id && c.1 == name).unwrap();
                match (&change.2, &change.3) {
                    (Value::Integer(before), Value::Integer(after)) => after - before,
                    other => panic!("{other:?}"),
                }
            };
            let interest = -amount(firm, "money");
            assert_eq!(amount(lender, "destroyed"), interest);
            paid.push(interest);
        }
    }
    let expected: Vec<i64> = [416, 417, 417].repeat(4);
    assert_eq!(paid, expected);
    assert_eq!(paid.iter().sum::<i64>(), 5000);
    assert_eq!(number(model.world(), firm, "money"), 5000);
    assert_eq!(number(model.world(), lender, "destroyed"), 2000 + 5000);
    assert_eq!(number(model.world(), loan, "principal"), 100_000);
    assert_eq!(number(model.world(), loan, "remainder"), 0);
}

#[test]
fn servicing_takes_interest_and_an_instalment_and_destroys_the_money() {
    // F draws 1,000 on day 1 and holds it on day 30, when lending finds no gap and servicing runs.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 10);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h, lender, firm) = (ids[1], ids[2], ids[3]);
    for day in 1..=29 {
        assert_eq!(model.step(), Ok(day));
    }
    model.take_events();
    assert_eq!(model.step(), Ok(30));
    let events = model.take_events();
    let paid = |kind: &str| -> Vec<i64> {
        events
            .iter()
            .filter(|e| e.info.kind == kind)
            .map(|e| {
                let changes = common::property_changes(e);
                let change = changes
                    .iter()
                    .find(|c| c.0 == firm && c.1 == "money")
                    .unwrap();
                match (&change.2, &change.3) {
                    (Value::Integer(before), Value::Integer(after)) => before - after,
                    other => panic!("{other:?}"),
                }
            })
            .collect()
    };
    // 1,000 x 1,200 x 29 / 3,600,000 = 9, and ceil(1,000 x 25%) = 250.
    assert_eq!(paid("interest"), vec![9]);
    assert_eq!(paid("repay"), vec![250]);
    assert_eq!(number(model.world(), firm, "money"), 741);

    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(loans.len(), 1);
    assert_eq!(number(model.world(), loans[0], "principal"), 750);
    assert_eq!(number(model.world(), loans[0], "remainder"), 2_400_000);
    assert_eq!(number(model.world(), loans[0], "arrears"), 0);
    assert_eq!(number(model.world(), lender, "destroyed"), 2000 + 259);
    // Equity 2,009 is above the 1,000 required, so the same day's dividend of 1,009 is issued to H.
    assert_eq!(number(model.world(), lender, "issued"), 1000 + 1009);
    // The supply was 4,000 after the draw, 259 lower after servicing, and 1,009 higher after the
    // dividend.
    let supply = number(model.world(), h, "money") + number(model.world(), firm, "money");
    assert_eq!(supply, 4000 - 259 + 1009);
    assert_eq!(balance_sheet(&model).unwrap().net_worth(lender), 1000);
}

/// F's hiring follows the plan: 20 on day 1 (so it borrows 1,000 on top of its 1,000), 0 on day 2
/// (so it never tops up) and 20 again on day 31.
fn hiring_plan() -> econlab_model::Module {
    common::module("hiring_plan", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("plan", "demographics", |tick| {
            let hiring = match tick.number() {
                1 | 31 => 20,
                2 => 0,
                _ => return Ok(()),
            };
            let firm = tick.entity_ids().nth(3).unwrap();
            let mut tx = tick.begin("plan", None, &[], &[])?;
            tx.set_property(firm, "hiring", Value::Integer(hiring))?;
            common::finish(tx)
        }));
        Ok(())
    })
}

#[test]
fn a_repaid_claim_ends_and_the_next_draw_opens_a_new_one() {
    // F holds 1,000, wants 2,000 on day 1 and draws 1,000. With `repay_bp` 10,000 the servicing on
    // day 30 takes interest 9 and the whole principal, so the claim ends.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 1000, 0);
    common::set_parameter(&mut manifest, "bank", "repay_bp", Value::Integer(10_000));
    manifest.modules.push(common::uses("hiring_plan"));
    let mut modules = catalogue();
    modules.push(hiring_plan());
    let mut model = Model::start(manifest, &modules).unwrap();
    let firm = model.world().entity_ids().nth(3).unwrap();
    for day in 1..=30 {
        assert_eq!(model.step(), Ok(day));
    }
    let loans = all_loans(&model);
    assert_eq!(loans.len(), 1);
    let first = loans[0];
    assert_eq!(model.world().status(first), Ok(Status::Ended));
    assert_eq!(number(model.world(), first, "principal"), 0);
    assert_eq!(number(model.world(), first, "arrears"), 0);
    assert_eq!(number(model.world(), firm, "money"), 2000 - 1009);

    // Day 31: F wants 2,000 again, holds 991 and opens a new claim for 1,009.
    assert_eq!(model.step(), Ok(31));
    let loans = all_loans(&model);
    assert_eq!(loans.len(), 2);
    assert_eq!(model.world().status(first), Ok(Status::Ended));
    let second = loans[1];
    assert_ne!(model.world().status(second), Ok(Status::Ended));
    assert_eq!(number(model.world(), second, "principal"), 1009);
    assert_eq!(number(model.world(), second, "accrued_since"), 31);
    assert_eq!(number(model.world(), second, "remainder"), 0);
    assert_eq!(number(model.world(), second, "arrears"), 0);
}

/// Every `loan` entity, living or ended, in id order.
fn all_loans(model: &Model) -> Vec<econlab_kernel::EntityId> {
    let world = model.world();
    world
        .entity_ids()
        .filter(|id| world.type_name(*id) == Ok("loan"))
        .collect()
}

/// What F's money fell by in the events of this kind.
fn paid_by(
    events: &[econlab_kernel::Event],
    firm: econlab_kernel::EntityId,
    kind: &str,
) -> Vec<i64> {
    events
        .iter()
        .filter(|e| e.info.kind == kind)
        .map(|e| {
            let changes = common::property_changes(e);
            let change = changes
                .iter()
                .find(|c| c.0 == firm && c.1 == "money")
                .unwrap();
            match (&change.2, &change.3) {
                (Value::Integer(before), Value::Integer(after)) => before - after,
                other => panic!("{other:?}"),
            }
        })
        .collect()
}

/// F stops wanting on day 2, and H takes 995 from F on day 29 (leaving 5). F wants 1,000 again
/// from day 31, and H hands 300 back on day 60.
fn short_then_repaid() -> econlab_model::Module {
    common::module("short_then_repaid", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("plan", "demographics", |tick| {
            let number = tick.number();
            let firm = tick.entity_ids().nth(3).unwrap();
            let h = tick.entity_ids().nth(1).unwrap();
            let mut tx = tick.begin("plan", None, &[], &[])?;
            match number {
                2 | 31 => {
                    let hiring = if number == 2 { 0 } else { 10 };
                    tx.set_property(firm, "hiring", Value::Integer(hiring))?;
                }
                29 | 60 => {
                    let (from, to, amount) = if number == 29 {
                        (firm, h, 995)
                    } else {
                        (h, firm, 300)
                    };
                    let money = |id| match tx.property(id, "money") {
                        Ok(Value::Integer(n)) => n,
                        other => panic!("{other:?}"),
                    };
                    let (a, b) = (money(from), money(to));
                    tx.set_property(from, "money", Value::Integer(a - amount))?;
                    tx.set_property(to, "money", Value::Integer(b + amount))?;
                }
                _ => return Ok(()),
            }
            common::finish(tx)
        }));
        Ok(())
    })
}

#[test]
fn a_short_payment_goes_to_arrears_and_a_borrower_in_arrears_is_lent_nothing() {
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 10);
    manifest.modules.push(common::uses("short_then_repaid"));
    let mut modules = catalogue();
    modules.push(short_then_repaid());
    let mut model = Model::start(manifest, &modules).unwrap();
    let firm = model.world().entity_ids().nth(3).unwrap();
    for day in 1..=29 {
        assert_eq!(model.step(), Ok(day));
    }
    model.take_events();
    assert_eq!(model.step(), Ok(30));
    let events = model.take_events();
    // Due 9 + 250, held 5: all of it goes to interest, and the rest of the interest to arrears.
    assert_eq!(paid_by(&events, firm, "interest"), vec![5]);
    assert_eq!(paid_by(&events, firm, "repay"), Vec::<i64>::new());
    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(loans.len(), 1);
    let loan = |model: &Model, name: &str| number(model.world(), loans[0], name);
    assert_eq!(loan(&model, "arrears"), 4);
    assert_eq!(loan(&model, "principal"), 1000);
    assert_eq!(number(model.world(), firm, "money"), 0);

    // F wants 1,000 again from day 31 and holds 0, but owes arrears: nothing is lent.
    for day in 31..=59 {
        assert_eq!(model.step(), Ok(day));
        assert_eq!(loan(&model, "principal"), 1000, "day {day}");
        assert_eq!(number(model.world(), firm, "money"), 0, "day {day}");
    }
    assert_eq!(
        model
            .take_events()
            .iter()
            .filter(|e| e.info.kind == "lend")
            .count(),
        0
    );

    // Day 60: F holds 300. Interest (1,000 x 1,200 x 30 + 2,400,000) / 3,600,000 = 10, and due is
    // 4 + 10 + 250 = 264.
    assert_eq!(model.step(), Ok(60));
    let events = model.take_events();
    assert_eq!(paid_by(&events, firm, "interest"), vec![14]);
    assert_eq!(paid_by(&events, firm, "repay"), vec![250]);
    assert_eq!(loan(&model, "arrears"), 0);
    assert_eq!(loan(&model, "principal"), 750);
    assert_eq!(loan(&model, "remainder"), 2_400_000);
    assert_eq!(number(model.world(), firm, "money"), 36);
}

/// On day 2 the owner H is made inactive.
fn owner_leaves() -> econlab_model::Module {
    common::module("owner_leaves", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("leave", "demographics", |tick| {
            if tick.number() == 2 {
                let h = tick.entity_ids().nth(1).unwrap();
                let mut tx = tick.begin("leave", None, &[], &[])?;
                tx.set_status(h, Status::Inactive)?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// The 9a world (F draws 1,000 on day 1 and is serviced on day 30), run to the end of day 30.
fn serviced(owner_leaves_on_day_2: bool) -> (Model, Vec<econlab_kernel::Event>) {
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 10);
    let mut modules = catalogue();
    if owner_leaves_on_day_2 {
        manifest.modules.push(common::uses("owner_leaves"));
        modules.push(owner_leaves());
    }
    let mut model = Model::start(manifest, &modules).unwrap();
    for day in 1..=29 {
        assert_eq!(model.step(), Ok(day));
    }
    model.take_events();
    assert_eq!(model.step(), Ok(30));
    let events = model.take_events();
    (model, events)
}

#[test]
fn equity_above_the_requirement_is_paid_to_the_owner_as_a_dividend() {
    // After servicing, equity is 2,009 and loans 750: the requirement is
    // max(1,000, ceil(800 x 750 / 10,000) = 60) = 1,000, so 1,009 is paid.
    let (model, events) = serviced(false);
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h, lender) = (ids[1], ids[2]);
    assert_eq!(
        events.iter().filter(|e| e.info.kind == "dividend").count(),
        1
    );
    assert_eq!(number(model.world(), h, "money"), 3000 + 1009);
    assert_eq!(number(model.world(), lender, "issued"), 1000 + 1009);

    let sheet = balance_sheet(&model).unwrap();
    let cell = |name: &str, id| {
        let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
        assert_eq!(row.total, 0, "{name}");
        row.cells.iter().find(|(who, _)| *who == id).map(|c| c.1)
    };
    let equity = sheet.net_worth(lender);
    assert_eq!(equity, 1000);
    // Deposits 4,750 = reserves 5,000 + loans 750 - equity 1,000.
    assert_eq!(cell("money", lender), Some(-4750));
    assert_eq!(cell("reserves", lender), Some(5000));
    assert_eq!(cell("claims", lender), Some(750));
    assert_eq!(4750, 5000 + 750 - equity);
}

#[test]
fn nothing_is_paid_when_the_owner_is_inactive() {
    let (model, events) = serviced(true);
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h, lender) = (ids[1], ids[2]);
    assert_eq!(
        events.iter().filter(|e| e.info.kind == "dividend").count(),
        0
    );
    assert_eq!(number(model.world(), h, "money"), 3000);
    assert_eq!(number(model.world(), lender, "issued"), 1000);
    assert_eq!(balance_sheet(&model).unwrap().net_worth(lender), 2009);
}

/// F0 wants 12,000 on day 1; F1 and F2 each want 400 from day 2.
fn rationing_plan() -> econlab_model::Module {
    common::module("rationing_plan", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("plan", "demographics", |tick| {
            let wants: Vec<(usize, i64)> = match tick.number() {
                1 => vec![(3, 120)],
                2 => vec![(4, 4), (5, 4)],
                _ => return Ok(()),
            };
            let ids: Vec<_> = tick.entity_ids().collect();
            let mut tx = tick.begin("plan", None, &[], &[])?;
            for (at, hiring) in wants {
                tx.set_property(ids[at], "hiring", Value::Integer(hiring))?;
            }
            common::finish(tx)
        }));
        Ok(())
    })
}

/// Three firms (ids 3, 4 and 5) and a bank paid in 1,000, so equity is 1,000. F0 draws 12,000 on
/// day 1 (room 12,500), leaving room 500 when F1 and F2 each ask for 400 on day 2. Only day 2 is
/// run, so no dividend (day 30) is paid. Returns what F1 and F2 were lent.
fn rationed(seed: u64) -> (i64, i64) {
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 0);
    manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap()
        .count = 3;
    common::set_parameter(&mut manifest, "bank", "capital", Value::Integer(1000));
    manifest.seed = seed;
    manifest.modules.push(common::uses("rationing_plan"));
    let mut modules = catalogue();
    modules.push(rationing_plan());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(number(model.world(), ids[3], "money"), 12_000);
    assert_eq!(model.step(), Ok(2));
    (
        number(model.world(), ids[4], "money"),
        number(model.world(), ids[5], "money"),
    )
}

#[test]
fn the_capital_requirement_rations_credit_in_a_random_order() {
    let mut first_served = vec![];
    for seed in 1..=20 {
        let (f1, f2) = rationed(seed);
        // Room 500: the first drawn gets 400, the second the 100 left.
        assert!(
            (f1, f2) == (400, 100) || (f1, f2) == (100, 400),
            "seed {seed}: {f1}, {f2}"
        );
        assert_eq!(rationed(seed), (f1, f2), "seed {seed} repeats");
        first_served.push(f1 == 400);
    }
    // No order bias: over 20 seeds each firm is first between 4 and 16 times.
    let f1_first = first_served.iter().filter(|first| **first).count();
    assert!(
        (4..=16).contains(&f1_first),
        "F1 first {f1_first} times of 20"
    );
    assert!(
        (4..=16).contains(&(20 - f1_first)),
        "F2 first {} times of 20",
        20 - f1_first
    );
}

/// A bank paid in `capital` (`minimum_capital` as given) lends F `loan` on day 1 (`per` 1, so F
/// wants `loan` hours) at `rate_bp`, with no repayment, and is run to day 30, when it is serviced.
/// Returns the dividends paid, H's money and the bank's `issued`.
fn dividend_after_servicing(
    capital: i64,
    minimum_capital: i64,
    loan: i64,
    rate_bp: i64,
) -> (usize, i64, i64) {
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, loan);
    for (name, value) in [
        ("capital", capital),
        ("minimum_capital", minimum_capital),
        ("per", 1),
        ("rate_bp", rate_bp),
        ("repay_bp", 0),
    ] {
        common::set_parameter(&mut manifest, "bank", name, Value::Integer(value));
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    for day in 1..=29 {
        assert_eq!(model.step(), Ok(day));
    }
    assert_eq!(
        number(model.world(), ids[3], "money"),
        loan,
        "the whole loan was granted"
    );
    model.take_events();
    assert_eq!(model.step(), Ok(30));
    let dividends = model
        .take_events()
        .iter()
        .filter(|e| e.info.kind == "dividend")
        .count();
    (
        dividends,
        number(model.world(), ids[1], "money"),
        number(model.world(), ids[2], "issued"),
    )
}

#[test]
fn nothing_is_paid_when_equity_does_not_exceed_the_requirement() {
    // No loans. Equity 2,000 is below a minimum capital of 2,500, and equal to one of 2,000.
    assert_eq!(dividend_after_servicing(2000, 2500, 0, 1200), (0, 3000, 0));
    assert_eq!(dividend_after_servicing(2000, 2000, 0, 1200), (0, 3000, 0));
    // Capital 1,008 allows loans of floor(1,008 x 10,000 / 800) = 12,600. With loans of 12,600 the
    // requirement is max(1,000, ceil(800 x 12,600 / 10,000) = 1,008) = 1,008. At 0 bp no interest
    // is earned, so equity stays 1,008 = required: nothing is paid.
    assert_eq!(
        dividend_after_servicing(1008, 1000, 12_600, 0),
        (0, 5000 - 1008, 12_600)
    );
}

#[test]
fn a_loan_based_requirement_binds_and_is_rounded_up() {
    // Loans 12,600 at 1,200 bp, serviced on day 30 after 29 ticks: interest
    // 12,600 x 1,200 x 29 / 3,600,000 = 438,480,000 / 3,600,000 = 121 (floor), so equity is
    // 1,008 + 121 = 1,129. Required max(1,000, 1,008) = 1,008 exactly, so 121 is paid.
    assert_eq!(
        dividend_after_servicing(1008, 1000, 12_600, 1200),
        (1, 5000 - 1008 + 121, 12_600 + 121)
    );
    // Capital 1,009 allows floor(1,009 x 12.5) = 12,612. Loans 12,601: interest
    // 12,601 x 1,200 x 29 / 3,600,000 = 438,514,800 / 3,600,000 = 121, equity 1,009 + 121 = 1,130.
    // Required max(1,000, ceil(800 x 12,601 / 10,000) = ceil(1,008.08) = 1,009) = 1,009, so 121
    // is paid (rounding down to 1,008 would pay 122).
    assert_eq!(
        dividend_after_servicing(1009, 1000, 12_601, 1200),
        (1, 5000 - 1009 + 121, 12_601 + 121)
    );
}

/// On day 10 (before planning) F's hiring rises to 15, so that it wants 1,500.
fn raise_hiring_on_day_10() -> econlab_model::Module {
    common::module("raise_hiring_10", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("raise", "demographics", |tick| {
            if tick.number() == 10 {
                let firm = tick.entity_ids().nth(3).unwrap();
                let mut tx = tick.begin("raise", None, &[], &[])?;
                tx.set_property(firm, "hiring", Value::Integer(15))?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn a_top_up_accrues_at_the_claims_own_rate_not_the_modules() {
    // A claim seeded at 600 bp (principal 1,000, accrued_since 0) while the module charges 1,200.
    // F holds 0 and wants 1,500 from day 10, so it draws 1,500 then, with servicing (tick 30) far
    // off. The interest carried is 1,000 x 600 x 10 ticks = 6,000,000 (in units of 1 / 3,600,000),
    // not 1,000 x 1,200 x 10 = 12,000,000.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 0);
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("lender", 2)),
            ("debtor".to_string(), spread("firm", 3)),
            ("principal".to_string(), Value::Integer(1000).into()),
            ("rate_bp".to_string(), Value::Integer(600).into()),
            ("accrued_since".to_string(), Value::Integer(0).into()),
            ("remainder".to_string(), Value::Integer(0).into()),
            ("arrears".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    manifest.modules.push(common::uses("raise_hiring_10"));
    let mut modules = catalogue();
    modules.push(raise_hiring_on_day_10());
    let mut model = Model::start(manifest, &modules).unwrap();
    for day in 1..=10 {
        assert_eq!(model.step(), Ok(day));
    }
    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(loans.len(), 1);
    let loan = |name: &str| number(model.world(), loans[0], name);
    assert_eq!(loan("principal"), 2500);
    assert_eq!(loan("accrued_since"), 10);
    assert_eq!(loan("remainder"), 6_000_000);
}

#[test]
fn a_claim_whose_creditor_is_not_the_bank_is_neither_counted_nor_serviced_nor_topped_up() {
    // H (a household, id 1) lent F 1,000 itself: creditor H, debtor F, 1,200 bp, from tick 0.
    // F holds 0 and wants 1,500 from day 10.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 0);
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("household", 1)),
            ("debtor".to_string(), spread("firm", 3)),
            ("principal".to_string(), Value::Integer(1000).into()),
            ("rate_bp".to_string(), Value::Integer(1200).into()),
            ("accrued_since".to_string(), Value::Integer(0).into()),
            ("remainder".to_string(), Value::Integer(0).into()),
            ("arrears".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    manifest.modules.push(common::uses("raise_hiring_10"));
    let mut modules = catalogue();
    modules.push(raise_hiring_on_day_10());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h, lender, firm, private) = (ids[1], ids[2], ids[3], ids[4]);
    for day in 1..=9 {
        assert_eq!(model.step(), Ok(day));
    }
    // (a) The bank holds no loans: equity is its 2,000 of capital.
    assert_eq!(balance_sheet(&model).unwrap().net_worth(lender), 2000);

    // (c) On day 10 F asks for 1,500 and gets a new claim with creditor B, not a top-up of H's.
    assert_eq!(model.step(), Ok(10));
    let bank_claims: Vec<_> = model
        .world()
        .living("loan")
        .filter(|l| model.world().property(*l, "creditor") == Ok(Value::Reference(lender)))
        .collect();
    assert_eq!(bank_claims.len(), 1, "a new claim of the bank's own");
    assert_eq!(number(model.world(), bank_claims[0], "principal"), 1500);
    assert_eq!(number(model.world(), bank_claims[0], "accrued_since"), 10);
    assert_eq!(number(model.world(), private, "principal"), 1000);
    assert_eq!(number(model.world(), private, "accrued_since"), 0);
    assert_eq!(number(model.world(), private, "remainder"), 0);
    assert_eq!(number(model.world(), lender, "issued"), 1500);

    // (b) Servicing on day 30 takes only the bank's claim: interest 1,500 x 1,200 x 20 /
    // 3,600,000 = 10 and an instalment ceil(1,500 x 25%) = 375. H's claim is left alone.
    for day in 11..=29 {
        assert_eq!(model.step(), Ok(day));
    }
    model.take_events();
    assert_eq!(model.step(), Ok(30));
    let events = model.take_events();
    assert_eq!(paid_by(&events, firm, "interest"), vec![10]);
    assert_eq!(paid_by(&events, firm, "repay"), vec![375]);
    assert_eq!(number(model.world(), private, "principal"), 1000);
    assert_eq!(number(model.world(), private, "remainder"), 0);
    assert_eq!(number(model.world(), private, "arrears"), 0);
    assert_eq!(number(model.world(), lender, "destroyed"), 2000 + 385);

    // (a) Dividend: loans are 1,125 (H's 1,000 ignored), equity 1,125 + (2,385 - 1,500) = 2,010,
    // required max(1,000, ceil(800 x 1,125 / 10,000) = 90) = 1,000, so 1,010 is paid to H.
    assert_eq!(
        events.iter().filter(|e| e.info.kind == "dividend").count(),
        1
    );
    assert_eq!(number(model.world(), h, "money"), 3000 + 1010);
    assert_eq!(number(model.world(), lender, "issued"), 1500 + 1010);
    assert_eq!(balance_sheet(&model).unwrap().net_worth(lender), 1000);
}

#[test]
fn a_new_claim_is_active_with_remainder_and_arrears_set_to_0_not_taken_from_the_type() {
    // The claim type's defaults for `remainder` and `arrears` are 7; F draws 1,000 on day 1.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 0, 10);
    let loan_type = manifest
        .entity_types
        .iter_mut()
        .find(|entity_type| entity_type.name == "loan")
        .unwrap();
    for property in &mut loan_type.properties {
        if property.name == "remainder" || property.name == "arrears" {
            property.default = Value::Integer(7).into();
        }
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(model.step(), Ok(1));
    let loans = all_loans(&model);
    assert_eq!(loans.len(), 1);
    assert_eq!(number(model.world(), loans[0], "principal"), 1000);
    assert_eq!(number(model.world(), loans[0], "remainder"), 0);
    assert_eq!(number(model.world(), loans[0], "arrears"), 0);
    assert_eq!(model.world().status(loans[0]), Ok(Status::Active));
}

#[test]
fn a_claim_accruing_from_the_future_stops_the_servicing_naming_the_claim() {
    // A claim seeded with `accrued_since` 100 is serviced on day 30, when it would have -70 ticks
    // of interest: the step is refused, naming the claim (the fifth entity, EntityId(4)) and the
    // property, rather than paying negative interest.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 5000, 0);
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("lender", 2)),
            ("debtor".to_string(), spread("firm", 3)),
            ("principal".to_string(), Value::Integer(1000).into()),
            ("rate_bp".to_string(), Value::Integer(1200).into()),
            ("accrued_since".to_string(), Value::Integer(100).into()),
            ("remainder".to_string(), Value::Integer(0).into()),
            ("arrears".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for day in 1..=29 {
        assert_eq!(model.step(), Ok(day));
    }
    let error = model.step().unwrap_err().to_string();
    assert!(error.contains("EntityId(4)"), "{error}");
    assert!(error.contains("accrued_since"), "{error}");
    assert_eq!(model.tick(), 29);
}

#[test]
fn nothing_due_opens_no_interest_transaction_and_leaves_the_accrual_untouched() {
    // A claim of 10 at 1,200 bp from tick 0, `repay_bp` 0, F holding 1,000 and hiring nothing.
    // Interest over n ticks is 10 x 1,200 x n / 3,600,000, so 30 ticks give 360,000 of 3,600,000:
    // nothing is due at ticks 30 to 270, and no `interest` event is recorded, so `accrued_since`
    // and `remainder` stay 0. At tick 300 it is 3,600,000 / 3,600,000 = 1 (one event, one unit),
    // `accrued_since` becomes 300 and `remainder` 0. At ticks 330 and 360 (720,000) nothing is
    // due again: over the year floor(10 x 1,200 x 360 / 3,600,000) = 1 in all.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 1000, 0);
    common::set_parameter(&mut manifest, "bank", "repay_bp", Value::Integer(0));
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("lender", 2)),
            ("debtor".to_string(), spread("firm", 3)),
            ("principal".to_string(), Value::Integer(10).into()),
            ("rate_bp".to_string(), Value::Integer(1200).into()),
            ("accrued_since".to_string(), Value::Integer(0).into()),
            ("remainder".to_string(), Value::Integer(0).into()),
            ("arrears".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (firm, claim) = (ids[3], ids[4]);
    model.take_events();
    let mut paid = vec![];
    for tick in 1..=360 {
        assert_eq!(model.step(), Ok(tick));
        let events = model.take_events();
        // One entry per `interest` event: what F paid in it (0 if it moved no money).
        for event in events.iter().filter(|e| e.info.kind == "interest") {
            let paid_now: i64 = common::property_changes(event)
                .iter()
                .filter(|c| c.0 == firm && c.1 == "money")
                .map(|c| match (&c.2, &c.3) {
                    (Value::Integer(before), Value::Integer(after)) => before - after,
                    other => panic!("{other:?}"),
                })
                .sum();
            paid.push((tick, paid_now));
        }
        if tick < 300 {
            assert_eq!(
                number(model.world(), claim, "accrued_since"),
                0,
                "tick {tick}"
            );
            assert_eq!(number(model.world(), claim, "remainder"), 0, "tick {tick}");
        }
    }
    assert_eq!(paid, vec![(300, 1)]);
    assert_eq!(number(model.world(), claim, "accrued_since"), 300);
    assert_eq!(number(model.world(), claim, "remainder"), 0);
}

#[test]
fn an_instalment_with_no_interest_due_still_accrues_before_the_principal_changes() {
    // A claim of 20 at 1,200 bp from tick 0, 25% repaid monthly, F holding 1,000 and never
    // borrowing. Tick 30: 20 x 1,200 x 30 = 720,000 of 3,600,000, so no interest is due, but the
    // instalment ceil(20 x 25%) = 5 takes the principal to 15, so the 720,000 is carried first.
    // Tick 60: 15 x 1,200 x 30 + 720,000 = 1,260,000, still under a unit; the instalment
    // ceil(15 x 25%) = 4 takes the principal to 11, carrying 1,260,000.
    let mut manifest = bank_world();
    common::bank::firm_wants(&mut manifest, 1000, 0);
    let spread = |entity_type: &str, first| {
        GroupValue::Spread(Spread {
            entity_type: entity_type.to_string(),
            first,
            over: 1,
        })
    };
    manifest.initial.push(EntityGroup {
        entity_type: "loan".to_string(),
        count: 1,
        values: vec![
            ("creditor".to_string(), spread("lender", 2)),
            ("debtor".to_string(), spread("firm", 3)),
            ("principal".to_string(), Value::Integer(20).into()),
            ("rate_bp".to_string(), Value::Integer(1200).into()),
            ("accrued_since".to_string(), Value::Integer(0).into()),
            ("remainder".to_string(), Value::Integer(0).into()),
            ("arrears".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    });
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (firm, claim) = (ids[3], ids[4]);
    for day in 1..=29 {
        assert_eq!(model.step(), Ok(day));
    }
    model.take_events();
    for (tick, principal, remainder, repaid) in [(30, 15, 720_000, 5), (60, 11, 1_260_000, 4)] {
        if tick == 60 {
            for day in 31..=59 {
                assert_eq!(model.step(), Ok(day));
            }
            model.take_events();
        }
        assert_eq!(model.step(), Ok(tick));
        let events = model.take_events();
        assert_eq!(
            events.iter().filter(|e| e.info.kind == "interest").count(),
            0,
            "tick {tick}"
        );
        assert_eq!(paid_by(&events, firm, "repay"), vec![repaid], "tick {tick}");
        assert_eq!(
            number(model.world(), claim, "principal"),
            principal,
            "tick {tick}"
        );
        assert_eq!(
            number(model.world(), claim, "remainder"),
            remainder,
            "tick {tick}"
        );
        assert_eq!(
            number(model.world(), claim, "accrued_since"),
            tick as i64,
            "tick {tick}"
        );
    }
}
