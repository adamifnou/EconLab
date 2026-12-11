//! Money created and destroyed only by an institution, which keeps the running totals.

use econlab_kernel::{Process, Tick, TransactionInfo};
use econlab_model::{Category, Module};

use crate::{
    Failure, OVERFLOW, active, commit, fixed_money, integer, interface, set_whole, share, text,
    text_parameter, whole, whole_parameter,
};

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
            let holder = text(setup, "holder")?;
            let amount = whole(setup, "amount")?;
            let every = text(setup, "every")?;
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
                commit(tx)?;
            }
            // The last tick of each period is the one whose number is a multiple of its length.
            setup.add_process(Process {
                name: "policy".to_string(),
                phase: "policy".to_string(),
                every,
                offset: 0,
                run: Box::new(move |tick| issue(tick, &issuer, &holder, &property, amount)),
            });
            Ok(())
        },
    }
}

/// Creates `amount` for the active holders, shared equally, and raises the institution's `issued`.
fn issue(
    tick: &mut Tick<'_>,
    issuer: &str,
    holder: &str,
    property: &str,
    amount: i64,
) -> Result<(), Failure> {
    let (Some(&bank), holders) = (active(tick, issuer).first(), active(tick, holder)) else {
        return Ok(());
    };
    if amount <= 0 || holders.is_empty() {
        return Ok(());
    }
    let count = i64::try_from(holders.len()).map_err(|_| OVERFLOW)?;
    let u = tick.random("issue").between(0, count - 1)?;
    let shares = share::split(&vec![1; holders.len()], amount, u);
    let mut tx = tick.begin("issue", Some(bank), &[], &[])?;
    for (id, given) in holders.iter().zip(&shares) {
        let held = integer(&tx, *id, property)?;
        set_whole(
            &mut tx,
            *id,
            property,
            held.checked_add(*given).ok_or(OVERFLOW)?,
        )?;
    }
    let issued = integer(&tx, bank, "issued")?;
    set_whole(
        &mut tx,
        bank,
        "issued",
        issued.checked_add(amount).ok_or(OVERFLOW)?,
    )?;
    commit(tx)
}
