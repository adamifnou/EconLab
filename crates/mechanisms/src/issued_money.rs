//! Money created and destroyed only by an institution, which keeps the running totals.

use std::collections::BTreeMap;

use econlab_kernel::{
    Change, EntityId, Invariant, Process, Status, Tick, TransactionInfo, Value, World,
};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, fixed_money, integer, interface,
    optional_text_parameter, period_offset, set_whole, share, text, text_parameter, whole,
    whole_parameter,
};

/// The institution's running totals.
const TOTALS: &[&str] = &["issued", "destroyed"];

/// A whole-number parameter from `min` that may be left null.
fn null_whole(name: &str, min: i64) -> Parameter {
    Parameter {
        default: Some(Value::Null),
        ..whole_parameter(name, min, None)
    }
}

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
            optional_text_parameter("at"),
            null_whole("scale_ppm", 0),
            null_whole("once", 1),
        ],
        description: Description {
            inputs: "The money property of holders, the issuer's issued and destroyed totals, and the amount or scale, the period and the tick of a single run.".to_string(),
            outputs: "Money created for or withdrawn from holders each period or once, and the issuer's running totals.".to_string(),
            constraints: "Money changes only by the issuer's policy, and the totals only rise and must equal the change in supply. Holders never go into debt.".to_string(),
            information: "The policy sees every holder's money and the issuer's totals.".to_string(),
            randomness: "Uses the streams `issue` and `withdraw` to decide by chance who gets the units that do not divide evenly; none when everything is withdrawn, and none for `scale_ppm`.".to_string(),
            failure: "Refuses to install if the property name is a reserved total, a type or property is missing, the starting money is invalid, an issuer type (`issuer` may list several, separated by commas) does not have exactly one active entity, a total does not start at 0, `amount` and `scale_ppm` are both non-zero, a holder type is listed twice, or `once` is not a tick the policy runs on. A change that does not match the issuer's totals is refused, which stops the run with an error. An `at` that is not `start`, `end` or null is refused.".to_string(),
            rule: "At each period an institution creates a fixed amount of money, shared equally among holders, or destroys one, taken in proportion to what each holds, and records the amount in its running totals. With `scale_ppm` above 0 it instead gives each holder its balance times `scale_ppm` per million, rounded down; the remainders are not created, and `issued` records the exact sum. `holder` may list several types separated by commas, taken in the order listed. With `once` set, it acts only on that tick. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::Stochasticity, "Who gets the units that do not divide evenly is drawn by chance.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["issue", "withdraw"]);
            let offset = period_offset(setup)?;
            let property = text(setup, "property")?;
            let issuers: Vec<String> = text(setup, "issuer")?.split(',').map(str::to_string).collect();
            let kinds: Vec<String> = text(setup, "holder")?.split(',').map(str::to_string).collect();
            let amount = whole(setup, "amount")?;
            let every = text(setup, "every")?;
            // Null means 0: no proportional creation.
            let scale = match setup.parameter("scale_ppm") {
                Some(Value::Null) => 0,
                _ => whole(setup, "scale_ppm")?,
            };
            if amount != 0 && scale != 0 {
                return Err("amount and scale_ppm cannot both be set".into());
            }
            if TOTALS.contains(&property.as_str()) {
                return Err(format!("the money property cannot be named {property}").into());
            }
            let once = match setup.parameter("once") {
                Some(Value::Integer(tick)) => Some(u64::try_from(*tick)?),
                _ => None,
            };
            if let (Some(tick), Some(length)) = (once, setup.ticks(&every))
                && tick % length != offset
            {
                return Err(format!("once {tick} is not a tick the policy runs on").into());
            }
            let world = setup.world();
            for (at, kind) in kinds.iter().enumerate() {
                if kinds[..at].contains(kind) {
                    return Err(format!("holder type {kind} is listed twice").into());
                }
                check::entity_type(world, kind, &[&property], &[])?;
            }
            let started = fixed_money::starting_money(world, &property)?;
            let mut banks = Vec::new();
            for issuer in &issuers {
                check::entity_type(world, issuer, TOTALS, TOTALS)?;
                let found = active(world, issuer);
                let &[one] = found.as_slice() else {
                    let found = found.len();
                    return Err(format!("need one active {issuer}, found {found}").into());
                };
                for total in TOTALS {
                    let at = integer(world, one, total)?;
                    if at != 0 {
                        return Err(format!("{total} of {issuer} must start at 0, not {at}").into());
                    }
                }
                banks.push(one);
            }
            let bank = banks[0];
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
            fixed_money::guard(setup, &property);
            for issuer in &issuers {
                for total in TOTALS {
                    setup.guard(issuer, total);
                }
            }
            let guarded = property.clone();
            setup.add_invariant(Invariant {
                name: "supply".to_string(),
                check: Box::new(move |world, changes| supply(world, changes, &guarded, &banks)),
            })?;
            // By default the last tick of each period, the one whose number is a multiple of its
            // length; `at` = `start` moves it to the first.
            setup.add_process(Process {
                name: "policy".to_string(),
                phase: "policy".to_string(),
                every,
                offset,
                run: Box::new(move |tick| {
                    if once.is_some_and(|only| only != tick.number()) {
                        return Ok(());
                    }
                    policy(tick, bank, &kinds, &property, amount, scale)
                }),
            });
            Ok(())
        },
    }
}

/// Creates `amount` for the active holders, shared equally, or destroys `-amount` taken from them
/// in proportion to what they hold, and moves the institution's running total by the same.
fn policy(
    tick: &mut Tick<'_>,
    bank: EntityId,
    kinds: &[String],
    property: &str,
    amount: i64,
    scale: i64,
) -> Result<(), Failure> {
    // Types in the order listed, each in id order.
    let holders: Vec<EntityId> = kinds.iter().flat_map(|kind| active(tick, kind)).collect();
    if scale > 0 {
        return scale_up(tick, bank, &holders, property, scale);
    }
    if amount == 0 || holders.is_empty() || !matches!(tick.status(bank), Ok(Status::Active)) {
        return Ok(());
    }
    let held = holders
        .iter()
        .map(|id| integer(tick, *id, property))
        .collect::<Result<Vec<_>, _>>()?;
    let issuing = amount > 0;
    let (kind, running, weights) = match issuing {
        true => ("issue", "issued", vec![1; holders.len()]),
        false => ("withdraw", "destroyed", held.clone()),
    };
    let all = share::sum(&weights)?;
    let total = if issuing { amount } else { all.min(-amount) };
    if total == 0 {
        return Ok(());
    }
    // Taking everything leaves nothing to chance.
    let shares = if !issuing && total == all {
        weights
    } else {
        let u = tick.random(kind).between(0, all - 1)?;
        share::split(&weights, total, u)
    };
    let sign = if issuing { 1 } else { -1 };
    let mut tx = tick.begin(kind, Some(bank), &[], &[])?;
    for ((id, was), part) in holders.iter().zip(&held).zip(&shares) {
        let now = was.checked_add(sign * *part);
        set_whole(&mut tx, *id, property, now.ok_or(OVERFLOW)?)?;
    }
    let before = integer(&tx, bank, running)?;
    set_whole(
        &mut tx,
        bank,
        running,
        before.checked_add(total).ok_or(OVERFLOW)?,
    )?;
    commit(tx)
}

/// Gives each holder its balance times `scale` parts per million, rounded down, and adds the sum
/// to the institution's `issued`. No random draw: nothing is left to share out.
fn scale_up(
    tick: &mut Tick<'_>,
    bank: EntityId,
    holders: &[EntityId],
    property: &str,
    scale: i64,
) -> Result<(), Failure> {
    if holders.is_empty() || !matches!(tick.status(bank), Ok(Status::Active)) {
        return Ok(());
    }
    let mut tx = tick.begin("issue", Some(bank), &[], &[])?;
    let mut created = 0_i64;
    for id in holders {
        let held = integer(&tx, *id, property)?;
        let part = i64::try_from(i128::from(held) * i128::from(scale) / 1_000_000)
            .map_err(|_| OVERFLOW)?;
        set_whole(
            &mut tx,
            *id,
            property,
            held.checked_add(part).ok_or(OVERFLOW)?,
        )?;
        created = created.checked_add(part).ok_or(OVERFLOW)?;
    }
    let before = integer(&tx, bank, "issued")?;
    set_whole(
        &mut tx,
        bank,
        "issued",
        before.checked_add(created).ok_or(OVERFLOW)?,
    )?;
    commit(tx)
}

/// Money may change only as far as the named issuers' totals rise to record it, and none of their
/// totals ever falls.
fn supply(
    world: &World,
    changes: &[Change],
    property: &str,
    banks: &[EntityId],
) -> Result<(), Failure> {
    let net = fixed_money::net_change(world, changes, property)?;
    // Net rise of each issuer's total; the name is compared before the entity.
    let mut rises: BTreeMap<(EntityId, &str), i128> = BTreeMap::new();
    for change in changes {
        if let Change::Property {
            entity,
            name,
            before,
            after,
        } = change
            && let Some(total) = TOTALS.iter().find(|total| **total == name)
            && banks.contains(entity)
        {
            *rises.entry((*entity, total)).or_default() +=
                fixed_money::amount(after) - fixed_money::amount(before);
        }
    }
    if rises.values().any(|rise| *rise < 0) {
        return Err("a running total of an institution may not fall".into());
    }
    let rise = |name: &str| -> i128 {
        rises
            .iter()
            .filter(|((_, total), _)| *total == name)
            .map(|(_, rise)| rise)
            .sum()
    };
    let recorded = rise("issued") - rise("destroyed");
    if net != recorded {
        return Err(format!(
            "the total of {property} would change by {net:+}, but the institutions record {recorded:+}"
        )
        .into());
    }
    Ok(())
}
