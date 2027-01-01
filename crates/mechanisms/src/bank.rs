//! A bank that creates money by lending to firms short of cash.

use econlab_kernel::{EntityId, Tick, TransactionInfo, Value, ValueType, World};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, optional_text_parameter,
    set_whole, text, text_parameter, whole, whole_parameter,
};

/// The type has each property as a reference.
fn references(world: &World, kind: &str, names: &[&str]) -> Result<(), Failure> {
    let Some(found) = world.entity_type(kind) else {
        return Err(format!("type {kind} does not exist").into());
    };
    for name in names {
        let is_reference = |p: &&econlab_kernel::Property| {
            p.name == *name && matches!(p.value_type, ValueType::Reference)
        };
        if !found.properties.iter().any(|p| is_reference(&p)) {
            return Err(format!("type {kind} needs a reference property {name}").into());
        }
    }
    Ok(())
}

/// A whole-number parameter from `min` to `max`, with no default.
fn bounded(name: &str, min: i64, max: i64) -> Parameter {
    Parameter {
        value_type: ValueType::Integer {
            min: Some(min),
            max: Some(max),
        },
        ..whole_parameter(name, min, None)
    }
}

/// What the bank needs each day to lend.
struct Lending {
    bank: EntityId,
    claim: String,
    borrower: String,
    wants: String,
    money: String,
    per: i64,
    rate: i64,
}

/// The interest on `principal` over `ticks` at `rate_bp` added to `remainder`, in units of
/// 1 / (10,000 x year); the checked i128 product never wraps.
pub(crate) fn accrue(
    principal: i64,
    rate_bp: i64,
    ticks: i64,
    remainder: i64,
) -> Result<i64, Failure> {
    let carried =
        i128::from(principal) * i128::from(rate_bp) * i128::from(ticks) + i128::from(remainder);
    Ok(i64::try_from(carried).map_err(|_| OVERFLOW)?)
}

/// Each active borrower short of the money it wants (`wants` times `per`) borrows the gap: the bank
/// creates a claim and the matching money.
fn lend(tick: &mut Tick<'_>, lending: &Lending) -> Result<(), Failure> {
    let now = i64::try_from(tick.number())?;
    for firm in active(tick, &lending.borrower) {
        let want = i128::from(integer(tick, firm, &lending.wants)?) * i128::from(lending.per);
        let gap = want - i128::from(integer(tick, firm, &lending.money)?);
        if gap <= 0 {
            continue;
        }
        let gap = i64::try_from(gap).map_err(|_| OVERFLOW)?;
        let mut tx = tick.begin("lend", Some(lending.bank), &[firm], &[])?;
        // shortcut: a scan of every active claim once per lending tick; index by debtor if it is slow.
        let open = tx.living(&lending.claim).find(|claim| {
            matches!(tx.property(*claim, "debtor"), Ok(Value::Reference(who)) if who == firm)
        });
        match open {
            Some(claim) => {
                let principal = integer(&tx, claim, "principal")?;
                let since = integer(&tx, claim, "accrued_since")?;
                let carried = integer(&tx, claim, "remainder")?;
                let carried = accrue(principal, lending.rate, now - since, carried)?;
                set_whole(&mut tx, claim, "remainder", carried)?;
                set_whole(&mut tx, claim, "accrued_since", now)?;
                set_whole(
                    &mut tx,
                    claim,
                    "principal",
                    principal.checked_add(gap).ok_or(OVERFLOW)?,
                )?;
            }
            None => {
                tx.create_entity(
                    &lending.claim,
                    &[
                        ("creditor", Value::Reference(lending.bank)),
                        ("debtor", Value::Reference(firm)),
                        ("principal", Value::Integer(gap)),
                        ("rate_bp", Value::Integer(lending.rate)),
                        ("accrued_since", Value::Integer(now)),
                    ],
                )?;
            }
        }
        let money = integer(&tx, firm, &lending.money)?;
        set_whole(
            &mut tx,
            firm,
            &lending.money,
            money.checked_add(gap).ok_or(OVERFLOW)?,
        )?;
        let issued = integer(&tx, lending.bank, "issued")?;
        set_whole(
            &mut tx,
            lending.bank,
            "issued",
            issued.checked_add(gap).ok_or(OVERFLOW)?,
        )?;
        commit(tx)?;
    }
    Ok(())
}

pub(crate) fn module() -> Module {
    Module {
        id: "bank".to_string(),
        version: 1,
        categories: vec![Category::Finance, Category::Institutions],
        provides: vec![],
        requires: vec![interface("money", 1)],
        conflicts: vec!["fixed_money".to_string()],
        parameters: vec![
            text_parameter("money"),
            text_parameter("bank"),
            text_parameter("claim"),
            text_parameter("borrower"),
            text_parameter("wants"),
            whole_parameter("per", 0, None),
            whole_parameter("year", 1, None),
            whole_parameter("rate_bp", 0, None),
            bounded("capital_bp", 1, 10_000),
            whole_parameter("minimum_capital", 0, None),
            bounded("repay_bp", 0, 10_000),
            whole_parameter("capital", 0, None),
            text_parameter("every"),
            optional_text_parameter("at"),
            text_parameter("lend_phase"),
            text_parameter("service_phase"),
        ],
        description: Description {
            inputs: "The money property, the bank type (with `issued`, `destroyed` and an `owner`), the claim type, the borrower type and its whole-number `wants` property; `per`, the money wanted for each unit of `wants` (in `business` models equal to `keep_per_hour`); the length of a `year` in ticks; the interest `rate_bp`; the capital requirement `capital_bp`; the floor `minimum_capital`; the share `repay_bp` of principal repaid each period; the `capital` the owner pays in; the servicing period `every`, with `at` (`start`, `end` or null; null means `end`) picking the tick of each period; and the phases of lending and of servicing. None has a default.".to_string(),
            outputs: "Loans, as claims and matching deposits created by the bank; interest and repayments; and dividends to the bank's owner. Events: `capitalise`, `lend`, `interest`, `repay` and `dividend`.".to_string(),
            constraints: "Only the bank moves its totals and its claims. Lending is capped by the capital requirement. Money never goes below 0, and no amount wraps.".to_string(),
            information: "A borrower sees its own money and what it wants; the bank sees every request, its claims and its equity.".to_string(),
            randomness: "Uses the stream `lend` to serve requests in random order.".to_string(),
            failure: "Refuses to install beside `fixed_money`, if the owner holds less than `capital`, if it is listed before `issued_money` (whose issuers' totals must start at 0 when it installs), or if the bank type lacks `issued`, `destroyed` or an `owner` reference or holds the money property, there is not exactly one active bank, the claim type lacks `creditor`, `debtor`, `principal`, `rate_bp`, `accrued_since`, `remainder` or `arrears`, or `accounting` is missing, does not set `claim` to the bank's claim type or does not list the bank type in `issuer`.".to_string(),
            rule: "A firm short of the money it needs (`wants` times `per`) asks for the gap. The bank serves requests in random order up to its capital limit, and lends nothing to a firm in arrears; a loan creates a claim and a deposit, and repayment destroys them. Interest is exact, in whole numbers, and accrues lazily. Servicing must be listed before `business` and `payout` in their shared phase. In `business` models `per` should equal `keep_per_hour`, or the firm pays the borrowed excess to its owner.".to_string(),
            source: "EconLab design, ADR 0015; Myers and Majluf (1984); Delli Gatti et al. (2005, 2010).".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm borrows the gap between the money it needs and what it holds.".to_string()),
                (Concept::Stochasticity, "The order in which requests are served is drawn by chance.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["capitalise", "lend", "interest", "repay", "dividend"]);
            let (bank, claim) = (text(setup, "bank")?, text(setup, "claim")?);
            let money = text(setup, "money")?;
            let world = setup.world();
            check::entity_type(world, &bank, &["issued", "destroyed"], &[])?;
            references(world, &bank, &["owner"])?;
            if world.entity_type(&bank).is_some_and(|kind| kind.properties.iter().any(|p| p.name == money)) {
                return Err(format!("type {bank} must not hold {money}").into());
            }
            let banks = active(world, &bank);
            if banks.len() != 1 {
                return Err(format!("need one active {bank}, found {}", banks.len()).into());
            }
            references(world, &claim, &["creditor", "debtor"])?;
            let counts = ["principal", "rate_bp", "accrued_since", "remainder", "arrears"];
            check::entity_type(world, &claim, &counts, &[])?;
            // `accounting` must show the bank's claims and liabilities.
            let Some(accounting) = setup.module_use("accounting") else {
                return Err("the model must use accounting".into());
            };
            let set = |name: &str| match accounting.parameters.iter().find(|(n, _)| n == name) {
                Some((_, Value::String(value))) => Some(value.clone()),
                _ => None,
            };
            if set("claim").as_deref() != Some(&claim) {
                return Err(format!("accounting must set claim to {claim}").into());
            }
            if !set("issuer").is_some_and(|list| list.split(',').any(|kind| kind == bank)) {
                return Err(format!("accounting must list {bank} in issuer").into());
            }
            let (capital, owner_money) = (whole(setup, "capital")?, money.as_str());
            let world = setup.world();
            let Ok(Value::Reference(owner)) = world.property(banks[0], "owner") else {
                return Err(format!("the {bank} has no owner").into());
            };
            let held = integer(world, owner, owner_money)?;
            if held < capital {
                return Err(format!("owner {owner:?} holds {held}, less than the capital {capital}").into());
            }
            let mut tx = world.begin(TransactionInfo {
                kind: "capitalise".to_string(),
                tick: 0,
                source: Some(banks[0]),
                related: vec![owner],
                causes: vec![],
            })?;
            set_whole(&mut tx, owner, owner_money, held - capital)?;
            set_whole(&mut tx, banks[0], "destroyed", capital)?;
            commit(tx)?;
            let lending = Lending {
                bank: banks[0],
                claim,
                borrower: text(setup, "borrower")?,
                wants: text(setup, "wants")?,
                money,
                per: whole(setup, "per")?,
                rate: whole(setup, "rate_bp")?,
            };
            setup.add_process(daily("lend", &text(setup, "lend_phase")?, move |tick| {
                lend(tick, &lending)
            }));
            Ok(())
        },
    }
}
