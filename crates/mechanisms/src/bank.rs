//! A bank that creates money by lending to firms short of cash.

use std::collections::BTreeMap;

use econlab_kernel::{
    Change, EntityId, Invariant, Process, Status, Tick, Transaction, TransactionInfo, Value,
    ValueType, World,
};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, optional_text,
    optional_text_parameter, optional_whole_parameter, period_offset, set_whole, text,
    text_parameter, whole, whole_parameter,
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

/// The resource a borrower pledges, and how it is valued (rule B).
#[derive(Clone)]
struct Collateral {
    resource: String,
    ltv_bp: i64,
    labour_per_capital: i64,
    worker: String,
    wage: String,
}

/// What the bank needs each day to lend.
#[derive(Clone)]
struct Lending {
    bank: EntityId,
    claim: String,
    borrower: String,
    wants: String,
    /// The borrower property that records each request, if any.
    asked: Option<String>,
    money: String,
    per: i64,
    rate: i64,
    year: i64,
    repay: i64,
    capital_bp: i64,
    floor: i64,
    collateral: Option<Collateral>,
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

/// Takes `amount` of the borrower's money and destroys it, raising the bank's `destroyed`.
fn take(
    tx: &mut Transaction<'_>,
    lending: &Lending,
    firm: EntityId,
    amount: i64,
) -> Result<(), Failure> {
    let money = integer(tx, firm, &lending.money)?;
    set_whole(tx, firm, &lending.money, money - amount)?;
    let destroyed = integer(tx, lending.bank, "destroyed")?;
    let destroyed = destroyed.checked_add(amount).ok_or(OVERFLOW)?;
    set_whole(tx, lending.bank, "destroyed", destroyed)
}

/// The ticks from a claim's `accrued_since` to `now`; a claim accruing from the future is refused.
fn elapsed(claim: EntityId, now: i64, since: i64) -> Result<i64, Failure> {
    now.checked_sub(since)
        .filter(|ticks| *ticks >= 0)
        .ok_or_else(|| format!("{claim:?} has accrued_since {since}, after tick {now}").into())
}

/// The bank's open claims, each with its debtor, in one scan; other creditors' claims are not its own.
fn own_claims(world: &World, lending: &Lending) -> Result<Vec<(EntityId, EntityId)>, Failure> {
    let mut own = Vec::new();
    for claim in world.living(&lending.claim) {
        if world.property(claim, "creditor")? != Value::Reference(lending.bank) {
            continue;
        }
        let Value::Reference(debtor) = world.property(claim, "debtor")? else {
            return Err("a claim's debtor must be a reference".into());
        };
        own.push((claim, debtor));
    }
    Ok(own)
}

/// A transfer of the collateral away from a debtor may not leave it holding less than its open
/// claims pledge; wear and transformation are not transfers.
fn lien(world: &World, changes: &[Change], lending: &Lending) -> Result<(), Failure> {
    let Some(pledge) = &lending.collateral else {
        return Ok(());
    };
    for change in changes {
        let Change::Transferred { from, resource, .. } = change else {
            continue;
        };
        if *resource != pledge.resource {
            continue;
        }
        let mut owed = 0_i64;
        let mut first = None;
        for (claim, debtor) in own_claims(world, lending)? {
            if debtor == *from {
                owed = owed
                    .checked_add(integer(world, claim, "pledged")?)
                    .ok_or(OVERFLOW)?;
                first.get_or_insert(claim);
            }
        }
        let held = world.stock(*from, resource)?;
        if let Some(claim) = first
            && held < owed
        {
            return Err(format!(
                "{claim:?} pledges {owed} {resource}, but {from:?} would hold {held}"
            )
            .into());
        }
    }
    Ok(())
}

/// Each open claim's borrower pays the interest accrued since `accrued_since`, whole units only:
/// the rest stays in `remainder`. What the borrower cannot pay goes to the claim's `arrears`.
fn service(tick: &mut Tick<'_>, lending: &Lending) -> Result<(), Failure> {
    let now = i64::try_from(tick.number())?;
    let unit = i128::from(lending.year) * 10_000;
    for (claim, firm) in own_claims(tick, lending)? {
        let since = integer(tick, claim, "accrued_since")?;
        let rate = integer(tick, claim, "rate_bp")?;
        let principal = integer(tick, claim, "principal")?;
        let carried = i128::from(accrue(
            principal,
            rate,
            elapsed(claim, now, since)?,
            integer(tick, claim, "remainder")?,
        )?);
        let interest = i64::try_from(carried / unit).map_err(|_| OVERFLOW)?;
        let due = integer(tick, claim, "arrears")?
            .checked_add(interest)
            .ok_or(OVERFLOW)?;
        // Accrual is lazy, so with nothing due leaving it untouched loses nothing.
        if due > 0 {
            let mut tx = tick.begin("interest", Some(lending.bank), &[firm], &[])?;
            let paid = due.min(integer(&tx, firm, &lending.money)?);
            set_whole(&mut tx, claim, "remainder", i64::try_from(carried % unit)?)?;
            set_whole(&mut tx, claim, "accrued_since", now)?;
            set_whole(&mut tx, claim, "arrears", due - paid)?;
            take(&mut tx, lending, firm, paid)?;
            commit(tx)?;
        }
        // The instalment is on the principal before this period's repayment.
        let instalment =
            i64::try_from((i128::from(principal) * i128::from(lending.repay) + 9_999) / 10_000)?;
        let paid = instalment.min(integer(tick, firm, &lending.money)?);
        if paid > 0 {
            let mut tx = tick.begin("repay", Some(lending.bank), &[firm], &[])?;
            if due == 0 {
                // No interest transaction ran, so accrue here before the principal changes.
                set_whole(&mut tx, claim, "remainder", i64::try_from(carried)?)?;
                set_whole(&mut tx, claim, "accrued_since", now)?;
            }
            set_whole(&mut tx, claim, "principal", principal - paid)?;
            // A claim with nothing left owed ends; a sub-unit remainder is dropped.
            if principal == paid && integer(&tx, claim, "arrears")? == 0 {
                set_whole(&mut tx, claim, "remainder", 0)?;
                tx.set_status(claim, Status::Ended)?;
            }
            take(&mut tx, lending, firm, paid)?;
            commit(tx)?;
        }
    }
    dividend(tick, lending)
}

/// The bank's loans (principal of its open claims) and equity (loans less its deposits, which are
/// `issued` less `destroyed`).
fn standing(world: &World, lending: &Lending) -> Result<(i128, i128), Failure> {
    let mut loans = 0_i128;
    for (claim, _) in own_claims(world, lending)? {
        loans += i128::from(integer(world, claim, "principal")?);
    }
    let issued = i128::from(integer(world, lending.bank, "issued")?);
    let destroyed = i128::from(integer(world, lending.bank, "destroyed")?);
    Ok((loans, loans - (issued - destroyed)))
}

/// The equity above the requirement (the larger of the floor and `capital_bp` of the loans) goes
/// to the bank's owner, if active, as new money.
fn dividend(tick: &mut Tick<'_>, lending: &Lending) -> Result<(), Failure> {
    let bank = lending.bank;
    let (loans, equity) = standing(tick, lending)?;
    let issued = integer(tick, bank, "issued")?;
    let required =
        i128::from(lending.floor).max((i128::from(lending.capital_bp) * loans + 9_999) / 10_000);
    let Ok(Value::Reference(owner)) = tick.property(bank, "owner") else {
        return Err("the bank has no owner".into());
    };
    if equity <= required || !matches!(tick.status(owner), Ok(Status::Active)) {
        return Ok(());
    }
    let pay = i64::try_from(equity - required).map_err(|_| OVERFLOW)?;
    let mut tx = tick.begin("dividend", Some(bank), &[owner], &[])?;
    let money = integer(&tx, owner, &lending.money)?;
    set_whole(
        &mut tx,
        owner,
        &lending.money,
        money.checked_add(pay).ok_or(OVERFLOW)?,
    )?;
    set_whole(
        &mut tx,
        bank,
        "issued",
        issued.checked_add(pay).ok_or(OVERFLOW)?,
    )?;
    commit(tx)
}

/// The value of one unit of collateral: `labour_per_capital` times the lowest wage among active
/// workers, 0 with none.
fn unit_value(world: &World, pledge: &Collateral) -> Result<i64, Failure> {
    let mut lowest = None;
    for worker in active(world, &pledge.worker) {
        let wage = integer(world, worker, &pledge.wage)?;
        lowest = Some(lowest.map_or(wage, |low: i64| low.min(wage)));
    }
    let value = i128::from(pledge.labour_per_capital) * i128::from(lowest.unwrap_or(0));
    i64::try_from(value).map_err(|_| OVERFLOW.into())
}

/// What the borrower wants (`wants` times `per`) less what it holds: its request if positive.
fn shortfall(world: &World, lending: &Lending, firm: EntityId) -> Result<i128, Failure> {
    let want = i128::from(integer(world, firm, &lending.wants)?) * i128::from(lending.per);
    Ok(want - i128::from(integer(world, firm, &lending.money)?))
}

/// Writes each active borrower's request into its `asked`, in one `ask` transaction if any
/// value changes.
fn record_requests(tick: &mut Tick<'_>, lending: &Lending, asked: &str) -> Result<(), Failure> {
    let mut changed = Vec::new();
    for firm in active(tick, &lending.borrower) {
        let request =
            i64::try_from(shortfall(tick, lending, firm)?.max(0)).map_err(|_| OVERFLOW)?;
        if integer(tick, firm, asked)? != request {
            changed.push((firm, request));
        }
    }
    if changed.is_empty() {
        return Ok(());
    }
    let firms: Vec<EntityId> = changed.iter().map(|(firm, _)| *firm).collect();
    let mut tx = tick.begin("ask", Some(lending.bank), &firms, &[])?;
    for (firm, request) in changed {
        set_whole(&mut tx, firm, asked, request)?;
    }
    commit(tx)
}

/// Each active borrower short of the money it wants (`wants` times `per`) borrows the gap: the bank
/// creates a claim and the matching money.
fn lend(tick: &mut Tick<'_>, lending: &Lending) -> Result<(), Failure> {
    let now = i64::try_from(tick.number())?;
    let (loans, equity) = standing(tick, lending)?;
    let mut room = (equity * 10_000 / i128::from(lending.capital_bp) - loans).max(0);
    if let Some(asked) = &lending.asked {
        record_requests(tick, lending, asked)?;
    }
    if room == 0 {
        return Ok(());
    }
    let debts: BTreeMap<EntityId, EntityId> = own_claims(tick, lending)?
        .into_iter()
        .map(|(claim, debtor)| (debtor, claim))
        .collect();
    let value = match &lending.collateral {
        Some(pledge) => unit_value(tick, pledge)?,
        None => 0,
    };
    let mut requests = Vec::new();
    for firm in active(tick, &lending.borrower) {
        let gap = shortfall(tick, lending, firm)?;
        if gap <= 0 {
            continue;
        }
        let open = debts.get(&firm).copied();
        // A borrower behind on payments is lent nothing.
        if let Some(claim) = open
            && integer(tick, claim, "arrears")? > 0
        {
            continue;
        }
        let owed = match open {
            Some(claim) => integer(tick, claim, "principal")?,
            None => 0,
        };
        let mut gap = gap;
        if let Some(pledge) = &lending.collateral {
            let held = i128::from(tick.stock(firm, &pledge.resource)?);
            let limit = (held * i128::from(value))
                .checked_mul(i128::from(pledge.ltv_bp))
                .ok_or(OVERFLOW)?
                / 10_000;
            let limit = i64::try_from(limit).map_err(|_| OVERFLOW)?;
            gap = gap.min(i128::from((limit - owed).max(0)));
            if gap == 0 {
                continue;
            }
        }
        requests.push((firm, gap, open, owed));
    }
    tick.random("lend").shuffle(&mut requests);
    for (firm, gap, open, owed) in requests {
        let granted = gap.min(room);
        if granted == 0 {
            continue;
        }
        room -= granted;
        let gap = i64::try_from(granted).map_err(|_| OVERFLOW)?;
        let mut tx = tick.begin("lend", Some(lending.bank), &[firm], &[])?;
        // Enough units to secure the principal after this draw, rounded up.
        let pledged = match &lending.collateral {
            Some(pledge) => {
                let after = i128::from(owed.checked_add(gap).ok_or(OVERFLOW)?);
                let per_unit = i128::from(value) * i128::from(pledge.ltv_bp);
                let needed = i64::try_from((after * 10_000 + per_unit - 1) / per_unit)
                    .map_err(|_| OVERFLOW)?;
                // A rise in the unit's value does not free units while the claim is open.
                let before = match open {
                    Some(claim) => integer(&tx, claim, "pledged")?,
                    None => 0,
                };
                Some(needed.max(before))
            }
            None => None,
        };
        match open {
            Some(claim) => {
                let principal = integer(&tx, claim, "principal")?;
                let since = integer(&tx, claim, "accrued_since")?;
                let carried = integer(&tx, claim, "remainder")?;
                let rate = integer(&tx, claim, "rate_bp")?;
                let carried = accrue(principal, rate, elapsed(claim, now, since)?, carried)?;
                set_whole(&mut tx, claim, "remainder", carried)?;
                set_whole(&mut tx, claim, "accrued_since", now)?;
                set_whole(
                    &mut tx,
                    claim,
                    "principal",
                    principal.checked_add(gap).ok_or(OVERFLOW)?,
                )?;
                if let Some(pledged) = pledged {
                    set_whole(&mut tx, claim, "pledged", pledged)?;
                }
            }
            None => {
                let mut fields = vec![
                    ("creditor", Value::Reference(lending.bank)),
                    ("debtor", Value::Reference(firm)),
                    ("principal", Value::Integer(gap)),
                    ("rate_bp", Value::Integer(lending.rate)),
                    ("accrued_since", Value::Integer(now)),
                    ("remainder", Value::Integer(0)),
                    ("arrears", Value::Integer(0)),
                ];
                if let Some(pledged) = pledged {
                    fields.push(("pledged", Value::Integer(pledged)));
                }
                let claim = tx.create_entity(&lending.claim, &fields)?;
                tx.set_status(claim, Status::Active)?;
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
            optional_text_parameter("asked"),
            optional_text_parameter("collateral"),
            Parameter {
                default: Some(Value::Null),
                ..bounded("ltv_bp", 1, 10_000)
            },
            optional_text_parameter("worker"),
            optional_text_parameter("wage"),
            optional_whole_parameter("labour_per_capital", 1),
            text_parameter("lend_phase"),
            text_parameter("service_phase"),
        ],
        description: Description {
            inputs: "The money property, the bank type (with `issued`, `destroyed` and an `owner`), the claim type, the borrower type and its whole-number `wants` property; `per`, the money wanted for each unit of `wants` (in `business` models equal to `keep_per_hour`); the length of a `year` in ticks; the interest `rate_bp`; the capital requirement `capital_bp`; the floor `minimum_capital`; the share `repay_bp` of principal repaid each period; the `capital` the owner pays in; the servicing period `every`, with `at` (`start`, `end` or null; null means `end`) picking the tick of each period; and the phases of lending and of servicing. None has a default. Optionally `asked`, a whole-number property of the borrower type (mutable, at least 0, no maximum) in which the bank records each active borrower's request, `wants` times `per` less its money and at least 0, every day before any limit applies, even when the bank has no room. Optional collateral: a storable resource `collateral` (default null); with it, `ltv_bp` (the loan-to-value limit, from 1 to 10,000; no default), `labour_per_capital` (from 1; no default), and `worker` and `wage`, the worker type and its wage property, which set the value of a unit.".to_string(),
            outputs: "Loans, as claims and matching deposits created by the bank; interest and repayments; and dividends to the bank's owner. With collateral, `pledged` on each claim: the units of `collateral` that secure its principal. Events: `capitalise`, `lend`, `interest`, `repay` and `dividend`, and with `asked`, `ask`.".to_string(),
            constraints: "Only the bank moves its totals and its claims. Lending is capped by the capital requirement. Money never goes below 0, and no amount wraps. With collateral, a debtor's transfer of the collateral is refused if it would leave the debtor holding fewer units than its open claims pledge (the lien); wear and transformation are allowed.".to_string(),
            information: "A borrower sees its own money and what it wants; the bank sees every request, its claims and its equity.".to_string(),
            randomness: "Uses the stream `lend` to serve requests in random order.".to_string(),
            failure: "Refuses to install beside `fixed_money`, if the owner holds less than `capital`, if it is listed before `issued_money` (whose issuers' totals must start at 0 when it installs), or if the bank type lacks `issued`, `destroyed` or an `owner` reference or holds the money property, there is not exactly one active bank, the claim type lacks `creditor`, `debtor`, `principal`, `rate_bp`, `accrued_since`, `remainder` or `arrears`, or `accounting` is missing, does not set `claim` to the bank's claim type or does not list the bank type in `issuer`, or `issued_money` is missing, does not list the bank type in `issuer` or lists other issuer types than `accounting`. With collateral, it also refuses if the claim type lacks `pledged`, if `ltv_bp` is missing or outside 1 to 10,000, if `labour_per_capital` is missing or below 1, if the resource is unknown or not storable, or if `worker` or `wage` is missing or the worker type lacks the wage property.".to_string(),
            rule: "A firm short of the money it needs (`wants` times `per`) asks for the gap. The bank serves requests in random order up to its capital limit, and lends nothing to a firm in arrears; a loan creates a claim and a deposit, and repayment destroys them. Interest is exact, in whole numbers, and accrues lazily. Servicing must be listed before `business` and `payout` in their shared phase. In `business` models `per` should equal `keep_per_hour`, or the firm pays the borrowed excess to its owner. With collateral, a unit is worth `labour_per_capital` times the lowest wage asked by any active worker, whether or not it holds labour (0 if none is active). A borrower's limit is its held units times that value times `ltv_bp` / 10,000, rounded down, and the loan is capped by the limit less its principal. At each draw the bank pledges just enough units to secure the principal, rounded up; neither repayment nor a rise in value releases them, and the lien ends with the claim. Wear can leave `pledged` above the units held. There are no margin calls: a fall in value stops new lending but asks nothing back. A `business` closure or liquidation of a debtor with pledged units stops the run unless `business` has `claim` set. Limits or pledges beyond i64 stop the run with an error.".to_string(),
            source: "EconLab design, ADR 0015; Myers and Majluf (1984); Delli Gatti et al. (2005, 2010); Kiyotaki and Moore (1997); Bernanke, Gertler and Gilchrist (1999).".to_string(),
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
            let asked = optional_text(setup, "asked");
            if let Some(asked) = &asked {
                setup.declare_events(&["ask"]);
                let borrower = text(setup, "borrower")?;
                check::entity_type(setup.world(), &borrower, &[asked], &[asked])?;
            }
            let mut collateral = None;
            if let Some(resource) = optional_text(setup, "collateral") {
                check::entity_type(setup.world(), &claim, &["pledged"], &[])?;
                if !check::resource(setup.world(), &resource)?.storable {
                    return Err(format!("resource {resource} is not storable").into());
                }
                for name in ["ltv_bp", "labour_per_capital"] {
                    whole(setup, name)?;
                }
                let (worker, wage) = (text(setup, "worker")?, text(setup, "wage")?);
                check::entity_type(setup.world(), &worker, &[&wage], &[])?;
                collateral = Some(Collateral {
                    resource,
                    ltv_bp: whole(setup, "ltv_bp")?,
                    labour_per_capital: whole(setup, "labour_per_capital")?,
                    worker,
                    wage,
                });
            }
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
            let issuers = set("issuer");
            if !issuers.as_deref().is_some_and(|list| list.split(',').any(|kind| kind == bank)) {
                return Err(format!("accounting must list {bank} in issuer").into());
            }
            // `issued_money` must let the bank create money, and agree with accounting on who may.
            let Some(issued_money) = setup.module_use("issued_money") else {
                return Err("the model must use issued_money".into());
            };
            let minted = match issued_money.parameters.iter().find(|(n, _)| n == "issuer") {
                Some((_, Value::String(value))) => Some(value.as_str()),
                _ => None,
            };
            if !minted.is_some_and(|list| list.split(',').any(|kind| kind == bank)) {
                return Err(format!("issued_money must list {bank} in issuer").into());
            }
            if minted != issuers.as_deref() {
                return Err("issued_money and accounting must list the same issuer types".into());
            }
            // Only the bank moves its claims' amounts and parties.
            for property in counts.iter().chain(&["creditor", "debtor"]) {
                setup.guard(&claim, property);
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
            if integer(world, banks[0], "issued")? != 0 {
                return Err(format!("the {bank} must start with issued 0").into());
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
            let offset = period_offset(setup)?;
            let (every, service_phase) = (text(setup, "every")?, text(setup, "service_phase")?);
            let lending = Lending {
                bank: banks[0],
                claim,
                borrower: text(setup, "borrower")?,
                wants: text(setup, "wants")?,
                asked,
                money,
                per: whole(setup, "per")?,
                rate: whole(setup, "rate_bp")?,
                year: whole(setup, "year")?,
                repay: whole(setup, "repay_bp")?,
                capital_bp: whole(setup, "capital_bp")?,
                floor: whole(setup, "minimum_capital")?,
                collateral,
            };
            let serving = lending.clone();
            let guarding = lending.clone();
            if guarding.collateral.is_some() {
                setup.add_invariant(Invariant {
                    name: "lien".to_string(),
                    check: Box::new(move |world, changes| lien(world, changes, &guarding)),
                })?;
            }
            setup.add_process(daily("lend", &text(setup, "lend_phase")?, move |tick| {
                lend(tick, &lending)
            }));
            setup.add_process(Process {
                name: "service".to_string(),
                phase: service_phase,
                every,
                offset,
                run: Box::new(move |tick| service(tick, &serving)),
            });
            Ok(())
        },
    }
}
