//! Money created and destroyed only by an institution, which keeps the running totals.

use econlab_kernel::TransactionInfo;
use econlab_model::{Category, Module};

use crate::{active, fixed_money, interface, set_whole, text, text_parameter, whole_parameter};

pub(crate) fn module() -> Module {
    Module {
        id: "issued_money".to_string(),
        version: 1,
        categories: vec![Category::Finance, Category::Institutions],
        provides: vec![interface("money", 1)],
        requires: vec![],
        conflicts: vec!["fixed_money".to_string()],
        parameters: vec![
            text_parameter("property"),
            text_parameter("issuer"),
            text_parameter("holder"),
            whole_parameter("amount", -i64::MAX, None),
            text_parameter("every"),
        ],
        install: |setup| {
            let property = text(setup, "property")?;
            let issuer = text(setup, "issuer")?;
            let world = setup.world();
            let started = fixed_money::starting_money(world, &property)?;
            let Some(&bank) = active(world, &issuer).first() else {
                return Err(format!("no active entity of type {issuer}").into());
            };
            if started > 0 {
                let mut tx = world.begin(TransactionInfo {
                    kind: "issue".to_string(),
                    tick: 0,
                    source: Some(bank),
                    related: vec![],
                    causes: vec![],
                })?;
                set_whole(&mut tx, bank, "issued", started)?;
                crate::commit(tx)?;
            }
            Ok(())
        },
    }
}
