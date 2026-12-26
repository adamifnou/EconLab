//! A firm sets its price, hiring and firing by its stock of its good against its expected demand.

use std::sync::Arc;

use econlab_kernel::{EntityId, Process, Random, Tick, Value, ValueType, World};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, Setting, active, check, commit, integer, maths, optional_text,
    optional_text_parameter, per_agent, period_offset, set_whole, setting, text, text_parameter,
    whole, whole_parameter,
};

/// A whole number of parts per million from 0 to `max`, with no default.
fn ppm(name: &str, max: i64) -> Parameter {
    Parameter {
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(max),
        },
        ..whole_parameter(name, 0, None)
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "inventory_pricing".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("worker"),
            text_parameter("firm"),
            text_parameter("good"),
            text_parameter("demand"),
            text_parameter("every"),
            optional_text_parameter("at"),
            optional_text_parameter("target"),
            optional_text_parameter("marked"),
            Parameter {
                name: "one_vacancy".to_string(),
                value_type: ValueType::Boolean,
                default: Some(Value::Boolean(false)),
                unit: None,
                per_agent: false,
            },
            whole_parameter("lower_band_ppm", 0, None),
            whole_parameter("upper_band_ppm", 0, None),
            whole_parameter("lower_bound_ppm", 0, None),
            whole_parameter("upper_bound_ppm", 0, None),
            whole_parameter("output", 1, None),
            per_agent(ppm("raise_ppm", 1_000_000)),
            per_agent(ppm("cut_ppm", 1_000_000)),
            Parameter {
                default: Some(Value::Integer(1_000_000)),
                ..ppm("adopt_ppm", 1_000_000)
            },
        ],
        description: Description {
            inputs: "Each firm's stock of the good, its demand property (the one named by `demand`), its price and wage and its vacancies, each a whole number; each worker's employer; the names of the worker and firm types, the good and the demand property; the period `every`, with `at`, which must be `start` (null and `end` are refused); the band limits `lower_band_ppm` and `upper_band_ppm` and the price bounds `lower_bound_ppm` and `upper_bound_ppm`, in parts per million; `output`, the goods a worker makes in a period, of at least 1; and the largest price steps `raise_ppm` and `cut_ppm`, each `raise_ppm` from 0 to 1,000,000 and `cut_ppm` from 0 to 999,999 (a number, or the property each firm reads it from). Optional: `target`, the name of a writable whole-number firm property holding the firm's employment target L*; `marked`, the name of a writable optional firm reference property holding the worker a fire decision has marked; `one_vacancy`, a true or false flag, false unless set, which needs `target`; and `adopt_ppm`, from 0 to 1,000,000, 1,000,000 unless set, the chance in parts per million that a price change the band calls for is made. With none of the four set a firm hires by adding 1 to its vacancies and fires by unlinking a worker at once, with no target, mark or adoption draw.".to_string(),
            outputs: "Each active firm's vacancies (raised by 1), price, and, for one of its workers, employer (set to none), all at a period's start, the run's first included. With `target`, also each firm's target L* and vacancies (set to the larger of 0 and L* less its workers); with `target` and no `marked`, an immediate fire also lowers L* by 1; with `marked`, the firm's marked worker, set to the worker a fire decision picks, and, at the next start, that worker's employer (set to none).".to_string(),
            constraints: "Without `target`, vacancies grows by at most 1 a period; with it, quits since the last start each open one more at the next refresh, except that a marked worker's quit opens none; with `one_vacancy` vacancies are at most 1. At most one worker is unlinked from a firm a period. With `target`, vacancies is rewritten each period start as max(0, L* - workers), at most 1 with `one_vacancy`, which lowers L* to workers + 1 if it was higher, so there is no carry-over beyond one vacancy; a hire decision raises L* by 1, unless `one_vacancy` is set and a vacancy is already open. With `marked`, a fired worker still works and is paid in the period it is marked; its link is cut at the next start. At most one fire decision a period marks one worker. A price never falls below 1: `cut_ppm` is below 1,000,000, so a cut of a price of at least 1 never reaches 0. Steps are rounded down, so a price under 1,000,000 divided by the step in parts per million (under 50 at 2%) never moves; use prices of order 10^4 or more. The bounds only decide whether a firm raises or cuts, they do not limit the step, so a price may pass a bound by up to one step. Amounts are whole numbers and never floats.".to_string(),
            information: "Each firm sees only its own stock, demand, price, wage, vacancies and step limits; it reads every worker's employer to find its own workers and unlinks only those. Its marked worker and target are its own properties.".to_string(),
            randomness: "Uses three streams, each keyed by the firm so results do not depend on visiting order: `fire`, with one draw for each firm above its upper band that has a worker (with `marked` the draw only marks the worker), `step`, with one draw for each firm that raises or cuts its price, and `adopt`, with one draw for each firm the band calls on to raise or cut its price, only when `adopt_ppm` is below 1,000,000.".to_string(),
            failure: "Refuses to install if the worker type lacks an `employer` reference that can be changed, `at` is omitted, null or `end`, `lower_band_ppm` exceeds `upper_band_ppm`, `lower_bound_ppm` exceeds `upper_bound_ppm`, `raise_ppm` is outside 0 to 1,000,000 or `cut_ppm` outside 0 to 999,999, a type or the good is missing, `one_vacancy` is true without `target`, `adopt_ppm` is outside 0 to 1,000,000, `target` names a property that is not a writable whole number, `marked` names a property that is not a writable optional reference, or the firm type lacks a whole-number `demand` or `wage` or a writable whole-number `vacancies` or `price`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Without `target` and `marked`, at each period's `start`, including the run's first, each active firm compares its stock i of the good with its demand d. Below the lower band (i times 1,000,000 under `lower_band_ppm` times d) it adds 1 to its vacancies, and if its price p times `output` times 1,000,000 is under `upper_bound_ppm` times its wage w it draws k from 0 to its `raise_ppm` and raises p to p plus p times k divided by 1,000,000, rounded down. Above the upper band (i times 1,000,000 over `upper_band_ppm` times d) it unlinks one of its active workers, chosen at random with equal chances, by setting that worker's employer to none (a firm with no workers unlinks none), and if p times `output` times 1,000,000 is over `lower_bound_ppm` times w it draws k from 0 to its `cut_ppm` and cuts p to p minus p times k divided by 1,000,000, rounded down, so a price of at least 1 stays at least 1 and a price of 0 stays 0. Inside the band nothing changes. With `adopt_ppm` below 1,000,000 a firm first draws whether it makes a price change the band calls for, and if not, its price stays (its vacancy or fire decision is unaffected). With `target`, a second process, `inventory_pricing_refresh`, runs first in phase `information` at the same start, before `vacancy_wage` and the decision, which are in `planning`: at the run's first start each active firm sets L* to its workers l_f; if `marked` names a worker it unlinks that worker if still linked, lowers L* by 1 (with `target`) and clears `marked`; then it sets vacancies to max(0, L* - l_f), at most 1 with `one_vacancy` (L* is then lowered to l_f + 1 if above). The refresh also runs with only `marked`, doing the unlink and clear. With `target` and no `marked`, a fire that unlinks a worker at once also lowers L* by 1. The decision below the band with `target` raises L* by 1 and sets vacancies to max(0, L* - l_f), unless `one_vacancy` is set and a vacancy is already open, when both stay; above the band with `marked` it sets `marked` to the drawn worker instead of unlinking it. List it after `vacancy_wage`, which reads last period's vacancies.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, p.107; the parts-per-million form is EconLab design.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm decides to hire and raise its price when its stock is low against the demand it expects, and to fire and cut its price when stock is high.".to_string()),
                (Concept::Stochasticity, "The size of each price step, whether a price change the band calls for is adopted, and the worker fired (or marked, with `marked`) are random draws.".to_string()),
                (Concept::Heterogeneity, "Each firm holds its own stock, demand, price and vacancies.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["inventory_pricing"]);
            let offset = period_offset(setup)?;
            if optional_text(setup, "at").as_deref() != Some("start") {
                return Err("set at = start: prices are set on a period's first tick, so null and end are refused".into());
            }
            let (worker, firm) = (text(setup, "worker")?, text(setup, "firm")?);
            let (good, demand) = (text(setup, "good")?, text(setup, "demand")?);
            let every = text(setup, "every")?;
            let lower_band = whole(setup, "lower_band_ppm")?;
            let upper_band = whole(setup, "upper_band_ppm")?;
            if lower_band > upper_band {
                return Err(format!("lower_band_ppm {lower_band} is above upper_band_ppm {upper_band}").into());
            }
            let output = whole(setup, "output")?;
            let lower_bound = whole(setup, "lower_bound_ppm")?;
            let upper_bound = whole(setup, "upper_bound_ppm")?;
            if lower_bound > upper_bound {
                return Err(format!("lower_bound_ppm {lower_bound} is above upper_bound_ppm {upper_bound}").into());
            }
            let adopt = whole(setup, "adopt_ppm")?;
            let raise = setting(setup, "raise_ppm", &firm)?;
            let cut = setting(setup, "cut_ppm", &firm)?;
            // A cut below 1,000,000 never takes a price of at least 1 to 0.
            match &cut {
                Setting::Same(value) if *value >= 1_000_000 => {
                    return Err(format!("cut_ppm must be from 0 to 999999, not {value}").into());
                }
                Setting::Own(property) => check::own_setting(setup.world(), &firm, property, None, Some(999_999))
                    .map_err(|why| format!("cut_ppm: {why}"))?,
                Setting::Same(_) => {}
            }
            let target = optional_text(setup, "target");
            let marked = optional_text(setup, "marked");
            let one_vacancy = setup.parameter("one_vacancy") == Some(&Value::Boolean(true));
            if one_vacancy && target.is_none() {
                return Err("one_vacancy needs a target".into());
            }
            let world = setup.world();
            check::entity_type(world, &worker, &[], &[])?;
            check::reference(world, &worker, "employer")?;
            let (mut used, mut set) = (vec![demand.as_str(), "vacancies", "price", "wage"], vec!["vacancies", "price"]);
            used.extend(target.as_deref());
            set.extend(target.as_deref());
            check::entity_type(world, &firm, &used, &set)?;
            if let Some(marked) = &marked {
                check::reference(world, &firm, marked)?;
            }
            check::resource(world, &good)?;
            setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            let rule = Arc::new(Rule {
                worker,
                firm,
                good,
                demand,
                lower_band,
                upper_band,
                lower_bound,
                upper_bound,
                output,
                raise,
                cut,
                adopt,
                target,
                marked,
                one_vacancy,
            });
            if rule.target.is_some() || rule.marked.is_some() {
                let shared = Arc::clone(&rule);
                setup.add_process(Process {
                    name: "inventory_pricing_refresh".to_string(),
                    phase: "information".to_string(),
                    every: every.clone(),
                    offset,
                    run: Box::new(move |tick| refresh(tick, &shared)),
                });
            }
            setup.add_process(Process {
                name: "inventory_pricing".to_string(),
                phase: "planning".to_string(),
                every,
                offset,
                run: Box::new(move |tick| step(tick, &rule)),
            });
            Ok(())
        },
    }
}

/// What `step` needs, fixed at install.
struct Rule {
    worker: String,
    firm: String,
    good: String,
    demand: String,
    lower_band: i64,
    upper_band: i64,
    lower_bound: i64,
    upper_bound: i64,
    output: i64,
    raise: Setting,
    cut: Setting,
    adopt: i64,
    target: Option<String>,
    marked: Option<String>,
    one_vacancy: bool,
}

/// The active workers whose employer is the firm.
fn staff(world: &World, worker: &str, firm: EntityId) -> Vec<EntityId> {
    active(world, worker)
        .into_iter()
        .filter(|w| {
            world
                .property(*w, "employer")
                .is_ok_and(|e| e == Value::Reference(firm))
        })
        .collect()
}

/// The vacancies a target leaves open against a firm's workers: max(0, target - workers).
fn vacancies_for(target: i64, workers: i64) -> Result<i64, Failure> {
    Ok(target.checked_sub(workers).ok_or(OVERFLOW)?.max(0))
}

/// The run's first period start sets each firm's target to its workers; a marked worker is then
/// unlinked (if still linked) and the target lowered; vacancies are opened up to the target.
fn refresh(tick: &mut Tick<'_>, rule: &Rule) -> Result<(), Failure> {
    let first = tick.number() == 1;
    let mut tx = tick.begin("inventory_pricing_refresh", None, &[], &[])?;
    let (target, marked) = (rule.target.as_deref(), rule.marked.as_deref());
    for id in active(&tx, &rule.firm) {
        let mut workers = staff(&tx, &rule.worker, id);
        if let Some(target) = target.filter(|_| first) {
            let count = i64::try_from(workers.len()).map_err(|_| OVERFLOW)?;
            set_whole(&mut tx, id, target, count)?;
        }
        if let Some(marked) = marked
            && let Value::Reference(fired) = tx.property(id, marked)?
        {
            if workers.contains(&fired) {
                tx.set_property(fired, "employer", Value::Null)?;
                workers.retain(|w| *w != fired);
            }
            if let Some(target) = target {
                let lowered = integer(&tx, id, target)?.checked_sub(1).ok_or(OVERFLOW)?;
                set_whole(&mut tx, id, target, lowered)?;
            }
            tx.set_property(id, marked, Value::Null)?;
        }
        if let Some(target) = target {
            let count = i64::try_from(workers.len()).map_err(|_| OVERFLOW)?;
            let mut open = vacancies_for(integer(&tx, id, target)?, count)?;
            if rule.one_vacancy && open > 1 {
                open = 1;
                set_whole(&mut tx, id, target, count.checked_add(1).ok_or(OVERFLOW)?)?;
            }
            set_whole(&mut tx, id, "vacancies", open)?;
        }
    }
    commit(tx)
}

/// Whether a firm adopts a price change the band calls for: always at 1,000,000, with no draw.
fn adopts(adopt: &Random, id: EntityId, ppm: i64) -> Result<bool, Failure> {
    Ok(ppm >= 1_000_000 || maths::chance(&mut adopt.for_entity(id), ppm, 1_000_000)?)
}

/// A firm below its lower band adds a vacancy and may raise its price; one above its upper band
/// unlinks a worker (or, with `marked`, marks one) and may cut its price. With `adopt_ppm` below
/// 1,000,000 a firm makes a price change the band calls for only by chance.
fn step(tick: &mut Tick<'_>, rule: &Rule) -> Result<(), Failure> {
    // Each draw is keyed by the firm, so it does not depend on visiting order.
    let (fire, steps, adopt) = (
        tick.random("fire"),
        tick.random("step"),
        tick.random("adopt"),
    );
    let mut tx = tick.begin("inventory_pricing", None, &[], &[])?;
    for id in active(&tx, &rule.firm) {
        let stock = i128::from(tx.stock(id, &rule.good)?);
        let expected = i128::from(integer(&tx, id, &rule.demand)?);
        let (price, wage) = (integer(&tx, id, "price")?, integer(&tx, id, "wage")?);
        // What a worker's output sells for in a period, in parts per million, against its wage.
        let revenue_ppm = (i128::from(price) * i128::from(rule.output))
            .checked_mul(1_000_000)
            .ok_or(OVERFLOW)?;
        if stock * 1_000_000 < i128::from(rule.lower_band) * expected {
            let open = integer(&tx, id, "vacancies")?;
            let vacancies = match &rule.target {
                _ if rule.one_vacancy && open >= 1 => open,
                Some(target) => {
                    let goal = integer(&tx, id, target)?.checked_add(1).ok_or(OVERFLOW)?;
                    set_whole(&mut tx, id, target, goal)?;
                    let workers =
                        i64::try_from(staff(&tx, &rule.worker, id).len()).map_err(|_| OVERFLOW)?;
                    vacancies_for(goal, workers)?
                }
                None => open.checked_add(1).ok_or(OVERFLOW)?,
            };
            set_whole(&mut tx, id, "vacancies", vacancies)?;
            if revenue_ppm < i128::from(rule.upper_bound) * i128::from(wage)
                && adopts(&adopt, id, rule.adopt)?
            {
                let max = rule.raise.of(&tx, id)?;
                let k = maths::draw_ppm(&mut steps.for_entity(id), max)?;
                set_whole(&mut tx, id, "price", maths::step(price, k, true)?)?;
            }
        }
        if stock * 1_000_000 > i128::from(rule.upper_band) * expected {
            if revenue_ppm > i128::from(rule.lower_bound) * i128::from(wage)
                && adopts(&adopt, id, rule.adopt)?
            {
                let max = rule.cut.of(&tx, id)?;
                let k = maths::draw_ppm(&mut steps.for_entity(id), max)?;
                set_whole(&mut tx, id, "price", maths::step(price, k, false)?)?;
            }
            let staff = staff(&tx, &rule.worker, id);
            if !staff.is_empty() {
                let last = i64::try_from(staff.len() - 1).map_err(|_| OVERFLOW)?;
                let pick = fire.for_entity(id).between(0, last)?;
                let drawn = staff[usize::try_from(pick)?];
                match &rule.marked {
                    Some(marked) => tx.set_property(id, marked, Value::Reference(drawn))?,
                    None => {
                        tx.set_property(drawn, "employer", Value::Null)?;
                        if let Some(target) = &rule.target {
                            let lowered =
                                integer(&tx, id, target)?.checked_sub(1).ok_or(OVERFLOW)?;
                            set_whole(&mut tx, id, target, lowered)?;
                        }
                    }
                }
            }
        }
    }
    commit(tx)
}
