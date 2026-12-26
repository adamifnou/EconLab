//! Households work, decide how much they want, and eat.

use econlab_kernel::{Tick, Value};
use econlab_model::{Category, Concept, Description, Module, Parameter, Setup};

use crate::{
    Failure, OVERFLOW, Setting, active, check, commit, daily, integer, interface, optional_text,
    optional_text_parameter, per_agent, set_whole, setting,
    share::{optional_whole, plan_draws, plan_ticks, planned_today},
    text, text_parameter, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "subsistence".to_string(),
        version: 2,
        categories: vec![Category::Behavior],
        provides: vec![interface("household_demand", 2)],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("household"),
            text_parameter("labour"),
            text_parameter("good"),
            per_agent(whole_parameter("reserve", 0, Some(0))),
        ]
        .into_iter()
        .chain(plan_parameters())
        .collect(),
        description: Description {
            inputs: "Each household's need, hours and reserve properties, its stock of the good, and the names of the household type, labour resource and good. Optional `plan` names a required whole-number household property with the period's planned goods (in sub-units of `plan_scale`, whole, at least 1, 1 if absent), and `fixed_plan` (required with `plan`) names a mutable whole-number household property that keeps the plan fixed for the period, and `plan_period` (required with `plan`) the unit or period of the calendar it covers. When the plan comes from `planned_spending`, `plan_scale` is 65536 times its `plan_unit`.".to_string(),
            outputs: "Labour added to each household each day, and the household's wanted, urgent and unmet properties; the good it eats is removed.".to_string(),
            constraints: "A household eats no more than it holds (with a plan, everything it holds), and nothing is created or destroyed except labour made and the good eaten. Labour and the good must be different resources. With a plan `reserve` must be 0. The plan is not neutral to the size of the good unit: the share of money spent is z^(alpha-1) with z in goods (docking protocol A11), so the unit of the good matters. The plan comes from `planned_spending`, which should run with the same period as `plan_period` and `at`: start, so the plan written on the period's first tick is the one copied; with `at`: end the plan uses money one tick earlier, and the first period splits the starting value of `fixed_plan` (nothing if 0). A household created mid-period wants from the value its `fixed_plan` was created with, so nothing if 0.".to_string(),
            information: "Only the household's own properties and stock; it sees no prices and no other agent.".to_string(),
            randomness: "Without a plan it draws nothing. With a plan it uses one stream, `plan`, with one draw for each household on the period's first tick, which fixes which days get the extra unit.".to_string(),
            failure: "Refuses to install if a type or resource is missing, lacks a needed property, or labour and good are the same resource. Also refuses `plan` with a `reserve` other than 0 or without `plan_period` or `fixed_plan`, a `fixed_plan` that is `plan` or a property the module sets (`wanted`, `urgent`, `unmet`, or the need property), `plan_period`, `fixed_plan` or `plan_scale` without `plan`, and a `plan_period` that is not a unit or period of the calendar. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each day a household supplies its hours of labour, wants the need it lacks in stock plus a reserve (urgent is the need alone), and later eats as much of the good as it holds up to its need, recording what stays unmet. With a plan, `wanted` is instead the day's share of the period's plan c, copied into `fixed_plan` on the period's first tick so a change waits for the next period, over T ticks with scale S: floor((c(d+1)+u)/(T S)) - floor((cd+u)/(T S)) on day d from 0, u a draw from 0 to T S - 1 made on the period's first tick; what it holds is not subtracted and need does not cap it. Urgent is then the need it lacks, at most the want, never below 0. It eats everything it holds, and unmet is the need not eaten, never below 0.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A household decides how much of the good to want: its need plus a reserve, less what it holds, or, with a plan, its share of the period's plan.".to_string()),
                (Concept::Heterogeneity, "The reserve can be set per household.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| install(setup, "need"),
    }
}

/// The optional parameters that make a household want its share of a plan instead.
pub(crate) fn plan_parameters() -> [Parameter; 4] {
    [
        optional_text_parameter("plan"),
        optional_text_parameter("fixed_plan"),
        optional_text_parameter("plan_period"),
        // Left null unless set, so the manifests of models without a plan do not change.
        Parameter {
            default: Some(Value::Null),
            ..whole_parameter("plan_scale", 1, None)
        },
    ]
}

/// Installs working and eating on the whole-number property `need`, which holds the need each
/// household is to meet today: its own `need`, or one another module sets earlier in the day.
pub(crate) fn install(setup: &mut Setup<'_>, today: &'static str) -> Result<(), Failure> {
    setup.declare_events(&["work", "consume"]);
    let household = text(setup, "household")?;
    let labour = text(setup, "labour")?;
    let good = text(setup, "good")?;
    let reserve = setting(setup, "reserve", &household)?;
    let plan = optional_text(setup, "plan");
    let fixed = optional_text(setup, "fixed_plan");
    let every = optional_text(setup, "plan_period");
    let scale = optional_whole(setup, "plan_scale", 1);
    let planned = match (&plan, &every) {
        (Some(_), Some(every)) => Some(plan_ticks(setup, every, scale)?),
        (Some(_), None) => return Err("parameter plan needs the parameter plan_period".into()),
        (None, _) => None,
    };
    if plan.is_some() && fixed.is_none() {
        return Err("parameter plan needs the parameter fixed_plan".into());
    }
    if plan.is_some() && !matches!(reserve, Setting::Same(0)) {
        return Err("parameter plan needs the parameter reserve to be 0".into());
    }
    if plan.is_none() {
        for (name, given) in [
            ("plan_period", every.is_some()),
            ("fixed_plan", fixed.is_some()),
            (
                "plan_scale",
                matches!(setup.parameter("plan_scale"), Some(Value::Integer(_))),
            ),
        ] {
            if given {
                return Err(format!("parameter {name} needs the parameter plan").into());
            }
        }
    }
    if planned.is_some() {
        setup.declare_events(&["plan"]);
    }
    let world = setup.world();
    let mut used = vec!["need", "hours", "wanted", "urgent", "unmet"];
    let mut set = vec!["wanted", "urgent", "unmet"];
    if today != "need" {
        // Another module sets it, so it is used and written as well.
        used.push(today);
        set.push(today);
    }
    used.extend(plan.as_deref());
    used.extend(fixed.as_deref());
    if let Some(fixed) = &fixed
        && (plan.as_ref() == Some(fixed) || set.contains(&fixed.as_str()))
    {
        return Err(format!(
            "parameter fixed_plan names the property {fixed}, which the module uses for something else"
        )
        .into());
    }
    set.extend(fixed.as_deref());
    check::entity_type(world, &household, &used, &set)?;
    check::resource(world, &labour)?;
    check::resource(world, &good)?;
    check::different("resource", ("labour", &labour), ("good", &good))?;
    let (h, g, everything) = (household.clone(), good.clone(), planned.is_some());
    let good_held = good.clone();
    if let (Some(plan), Some(fixed), Some(ticks)) = (plan, fixed, planned) {
        let household = household.clone();
        let plan = Plan {
            plan,
            fixed,
            ticks,
            scale,
        };
        // After every planning process, so the plan written on the period's first tick is read.
        setup.add_process(daily("plan", "production", move |tick| {
            want_plan(tick, &household, &plan, &good_held, today)
        }));
    }
    setup.add_process(daily("work", "planning", move |tick| {
        work(
            tick, &household, &labour, &good, &reserve, today, everything,
        )
    }));
    setup.add_process(daily("eat", "consumption", move |tick| {
        eat(tick, &h, &g, today, everything)
    }));
    Ok(())
}

fn work(
    tick: &mut Tick<'_>,
    household: &str,
    labour: &str,
    good: &str,
    reserve: &Setting,
    today: &str,
    planned: bool,
) -> Result<(), Failure> {
    let mut tx = tick.begin("work", None, &[], &[])?;
    for id in active(&tx, household) {
        let hours = integer(&tx, id, "hours")?;
        if hours > 0 {
            tx.add(id, labour, hours)?;
        }
        if planned {
            continue; // `want_plan` sets wanted and urgent
        }
        let need = integer(&tx, id, today)?;
        let held = tx.stock(id, good)?;
        let wanted = need
            .checked_add(reserve.of(&tx, id)?)
            .and_then(|n| n.checked_sub(held))
            .ok_or(OVERFLOW)?
            .max(0);
        let urgent = need.checked_sub(held).ok_or(OVERFLOW)?.max(0);
        set_whole(&mut tx, id, "wanted", wanted)?;
        set_whole(&mut tx, id, "urgent", urgent)?;
    }
    commit(tx)
}

/// The plan property, the property that keeps it fixed for the period, and the period.
struct Plan {
    plan: String,
    fixed: String,
    ticks: u64,
    scale: i64,
}

/// Copies the plan into `fixed` on the period's first tick, then sets `wanted` to the day's share
/// of `fixed`, which what is held does not reduce, and `urgent` to the need not held, at most the
/// want.
fn want_plan(
    tick: &mut Tick<'_>,
    household: &str,
    Plan {
        plan,
        fixed,
        ticks,
        scale,
    }: &Plan,
    good: &str,
    today: &str,
) -> Result<(), Failure> {
    let draws = plan_draws(tick, *ticks);
    let number = tick.number();
    let mut tx = tick.begin("plan", None, &[], &[])?;
    for id in active(&tx, household) {
        if (number - 1) % ticks == 0 {
            let planned = integer(&tx, id, plan)?;
            set_whole(&mut tx, id, fixed, planned)?;
        }
        let wanted = planned_today(&tx, &draws, number, id, fixed, *ticks, *scale)?;
        let unheld = integer(&tx, id, today)?
            .checked_sub(tx.stock(id, good)?)
            .ok_or(OVERFLOW)?;
        set_whole(&mut tx, id, "wanted", wanted)?;
        set_whole(&mut tx, id, "urgent", unheld.min(wanted).max(0))?;
    }
    commit(tx)
}

/// Eats the need or what is held, whichever is less, or with a plan everything held, so what was
/// bought does not pile up.
fn eat(
    tick: &mut Tick<'_>,
    household: &str,
    good: &str,
    today: &str,
    everything: bool,
) -> Result<(), Failure> {
    let mut tx = tick.begin("consume", None, &[], &[])?;
    for id in active(&tx, household) {
        let need = integer(&tx, id, today)?;
        let held = tx.stock(id, good)?;
        let eaten = if everything { held } else { need.min(held) };
        if eaten > 0 {
            tx.remove(id, good, eaten)?;
        }
        set_whole(&mut tx, id, "unmet", (need - eaten).max(0))?;
    }
    commit(tx)
}
