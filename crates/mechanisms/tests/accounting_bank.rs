//! `accounting` over several issuers: the money row takes each one's issued less destroyed.

use econlab_kernel::Value;
use econlab_mechanisms::accounting::balance_sheet;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::bank::bank_world;
use common::{daily, module, uses};

/// On day 1 the lender (third entity) issues 1,000 to the firm (fourth), in one transaction.
fn issue() -> econlab_model::Module {
    module("issue", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("issue", "settlement", |tick| {
            if tick.number() == 1 {
                let ids: Vec<_> = tick.entity_ids().collect();
                let mut tx = tick.begin("issue", None, &[], &[])?;
                tx.set_property(ids[3], "money", Value::Integer(1000))?;
                tx.set_property(ids[2], "issued", Value::Integer(1000))?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn the_money_row_takes_every_named_issuers_total() {
    // The world of `bank_world` without the `bank` module: C issued 5,000 for H's 5,000.
    let mut manifest = bank_world();
    manifest.modules.retain(|used| used.id != "bank");
    // Unpresented: accounting names the issuers but not the bank.
    for used in &mut manifest.modules {
        used.parameters.retain(|(name, _)| name != "bank");
    }
    manifest.modules.push(uses("issue"));
    let mut modules = catalogue();
    modules.push(issue());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (c, h, lender, firm) = (ids[0], ids[1], ids[2], ids[3]);
    // The step's tick-end check must pass.
    assert_eq!(model.step(), Ok(1));
    let sheet = balance_sheet(&model).unwrap();
    let money = sheet.rows.iter().find(|row| row.name == "money").unwrap();
    let cell = |id| money.cells.iter().find(|(who, _)| *who == id).map(|c| c.1);
    assert_eq!(cell(c), Some(-5000));
    assert_eq!(cell(lender), Some(-1000));
    assert_eq!(cell(h), Some(5000));
    assert_eq!(cell(firm), Some(1000));
    assert_eq!(money.total, 0);
    assert!(!money.exempt);
}

#[test]
fn naming_the_bank_presents_deposits_and_reserves() {
    // The same world with accounting's `bank` parameter removed: money shown unpresented.
    let mut unpresented = bank_world();
    for used in unpresented
        .modules
        .iter_mut()
        .filter(|used| used.id == "accounting")
    {
        used.parameters.retain(|(name, _)| name != "bank");
    }
    let plain = Model::start(unpresented, &catalogue()).unwrap();
    let model = Model::start(bank_world(), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (c, h, lender) = (ids[0], ids[1], ids[2]);
    let sheet = balance_sheet(&model).unwrap();
    let cell = |name: &str, id| {
        let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
        row.cells.iter().find(|(who, _)| *who == id).map(|c| c.1)
    };
    let row = |name: &str| sheet.rows.iter().find(|row| row.name == name).unwrap();

    // H paid 2,000 of its 5,000 into the bank: deposits are 3,000, the bank's liability.
    assert_eq!(cell("money", h), Some(3000));
    assert_eq!(cell("money", lender), Some(-3000));
    assert_eq!(cell("money", c), None);
    assert_eq!(row("money").total, 0);

    // Reserves are the state issuer's issued less destroyed, held by the bank.
    assert_eq!(cell("reserves", lender), Some(5000));
    assert_eq!(cell("reserves", c), Some(-5000));
    assert_eq!(row("reserves").total, 0);
    assert!(!row("reserves").exempt);

    // Equity: reserves 5,000 + loans 0 - deposits 3,000. Only the presentation changes.
    assert_eq!(sheet.net_worth(lender), 2000);
    assert_eq!(sheet.economy(), balance_sheet(&plain).unwrap().economy());
}

#[test]
fn accounting_refuses_a_bank_that_is_not_listed_among_its_issuers() {
    let mut manifest = bank_world();
    manifest.modules.retain(|used| used.id != "bank");
    for used in manifest
        .modules
        .iter_mut()
        .filter(|used| used.id == "accounting")
    {
        for (name, value) in &mut used.parameters {
            if name == "issuer" {
                *value = Value::String("bank".to_string());
            }
        }
    }
    match Model::start(manifest, &catalogue()) {
        Err(econlab_model::ManifestError::Install { module, reason }) => {
            assert_eq!(module, "accounting");
            assert!(
                reason.contains("bank lender must be listed in issuer"),
                "{reason}"
            );
        }
        other => panic!("expected an install refusal, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn accounting_refuses_an_issuer_type_listed_twice_naming_it() {
    for list in ["bank,bank", "bank,lender,lender"] {
        let duplicated = list.rsplit(',').next().unwrap();
        let mut manifest = bank_world();
        manifest.modules.retain(|used| used.id != "bank");
        for used in manifest
            .modules
            .iter_mut()
            .filter(|used| used.id == "accounting")
        {
            for (name, value) in &mut used.parameters {
                if name == "issuer" {
                    *value = Value::String(list.to_string());
                }
            }
            // Unpresented, so the only fault is the repeated type.
            used.parameters.retain(|(name, _)| name != "bank");
        }
        match Model::start(manifest, &catalogue()) {
            Err(econlab_model::ManifestError::Install { module, reason }) => {
                assert_eq!(module, "accounting", "{list}");
                assert!(reason.contains(duplicated), "{list}: {reason}");
                assert!(reason.contains("twice"), "{list}: {reason}");
            }
            other => panic!(
                "{list}: expected an install refusal, got {:?}",
                other.map(|_| ())
            ),
        }
    }
}
