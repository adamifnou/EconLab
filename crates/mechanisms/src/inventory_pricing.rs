//! A firm whose stock of its good falls below a band of its expected demand opens a vacancy.

use econlab_kernel::{Process, Tick, Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, Setting, active, check, commit, integer, maths, optional_text,
    optional_text_parameter, per_agent, period_offset, set_whole, setting, text, text_parameter,
    whole, whole_parameter,
};

/// A whole number of parts per million from 0 to 1,000,000, with no default.
fn ppm(name: &str) -> Parameter {
    Parameter {
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(1_000_000),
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
            whole_parameter("lower_band_ppm", 0, None),
            whole_parameter("upper_band_ppm", 0, None),
            whole_parameter("lower_bound_ppm", 0, None),
            whole_parameter("upper_bound_ppm", 0, None),
            whole_parameter("output", 1, None),
            per_agent(ppm("raise_ppm")),
            per_agent(ppm("cut_ppm")),
        ],
        description: Description {
            inputs: "Each firm's stock of the good and its demand and vacancies properties, the names of the worker and firm types, the good and the demand property, the period `every`, with `at`, which must be `start` (null and `end` are refused), the band limits `lower_band_ppm` and `upper_band_ppm` and price bounds `lower_bound_ppm` and `upper_bound_ppm` in parts per million, `output` per worker a period, and the per-firm price steps `raise_ppm` and `cut_ppm` from 0 to 1,000,000 (a number, or the property each firm reads it from). `lower_bound_ppm`, `output` and `cut_ppm` are read at install but not yet used. Each firm's price and wage must be whole numbers, the price writable.".to_string(),
            outputs: "Each active firm's vacancies, raised by at most 1 at each period's start, the `employer` of at most one worker a period, set to none, and the price of a firm that raises it.".to_string(),
            constraints: "vacancies grows by at most 1 a period and at most one worker is unlinked from a firm a period. A firm's stock is whole and never negative.".to_string(),
            information: "Each firm sees only its own stock and its own demand; it unlinks only workers whose employer is itself.".to_string(),
            randomness: "Uses two streams, each keyed by the firm so results do not depend on visiting order: `fire`, with one draw for each firm above its upper band, and `step`, with one draw for each firm that raises its price.".to_string(),
            failure: "Refuses to install if the worker type lacks an `employer` reference that can be changed, `at` is omitted, null or `end`, `lower_band_ppm` exceeds `upper_band_ppm`, `lower_bound_ppm` exceeds `upper_bound_ppm`, a step is outside 0 to 1,000,000, a type or the good is missing, or the firm type lacks a whole-number `demand` or `wage` or a writable whole-number `vacancies` or `price`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "At each period's `start`, including the run's first, each active firm whose stock i of the good satisfies i times 1,000,000 below `lower_band_ppm` times its demand d adds 1 to its vacancies. Each active firm whose stock satisfies i times 1,000,000 above `upper_band_ppm` times d unlinks one of its active workers, chosen at random with equal chances, by setting that worker's employer to none; a firm with no workers does nothing. Each firm below its lower band whose price p satisfies p times `output` times 1,000,000 below `upper_bound_ppm` times its wage w draws k from 0 to its `raise_ppm` and raises p to p plus p times k divided by 1,000,000, rounded down. Price cuts are not yet implemented.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, p.107; the parts-per-million form is EconLab design.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm decides to hire when its stock is low against the demand it expects.".to_string()),
                (Concept::Heterogeneity, "Each firm holds its own stock, demand and vacancies.".to_string()),
            ],
        },
        install: |setup| {
            setup.declare_events(&["inventory_pricing"]);
            // Names any `at` other than start or end in its refusal; the offset itself is not used.
            period_offset(setup)?;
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
            let raise = setting(setup, "raise_ppm", &firm)?;
            setting(setup, "cut_ppm", &firm)?;
            let world = setup.world();
            check::entity_type(world, &worker, &[], &[])?;
            check::reference(world, &worker, "employer")?;
            check::entity_type(
                world,
                &firm,
                &[&demand, "vacancies", "price", "wage"],
                &["vacancies", "price"],
            )?;
            check::resource(world, &good)?;
            let ticks = setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            let rule = Rule {
                worker,
                firm,
                good,
                demand,
                lower_band,
                upper_band,
                upper_bound,
                output,
                raise,
            };
            setup.add_process(Process {
                name: "inventory_pricing".to_string(),
                phase: "planning".to_string(),
                every,
                offset: u64::from(ticks != 1),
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
    upper_bound: i64,
    output: i64,
    raise: Setting,
}

/// A firm whose stock is below `lower_band_ppm` of its demand adds a vacancy and may raise its
/// price; one above `upper_band_ppm` unlinks a worker.
fn step(tick: &mut Tick<'_>, rule: &Rule) -> Result<(), Failure> {
    // Each draw is keyed by the firm, so it does not depend on visiting order.
    let (fire, steps) = (tick.random("fire"), tick.random("step"));
    let mut tx = tick.begin("inventory_pricing", None, &[], &[])?;
    for id in active(&tx, &rule.firm) {
        let stock = i128::from(tx.stock(id, &rule.good)?);
        let expected = i128::from(integer(&tx, id, &rule.demand)?);
        if stock * 1_000_000 < i128::from(rule.lower_band) * expected {
            let vacancies = integer(&tx, id, "vacancies")?
                .checked_add(1)
                .ok_or(OVERFLOW)?;
            set_whole(&mut tx, id, "vacancies", vacancies)?;
            let (price, wage) = (integer(&tx, id, "price")?, integer(&tx, id, "wage")?);
            let cost = i128::from(price) * i128::from(rule.output) * 1_000_000;
            if cost < i128::from(rule.upper_bound) * i128::from(wage) {
                let max = rule.raise.of(&tx, id)?;
                let k = maths::draw_ppm(&mut steps.for_entity(id), max)?;
                set_whole(&mut tx, id, "price", maths::step(price, k, true)?)?;
            }
        }
        if stock * 1_000_000 > i128::from(rule.upper_band) * expected {
            let staff: Vec<_> = active(&tx, &rule.worker)
                .into_iter()
                .filter(|w| {
                    tx.property(*w, "employer")
                        .is_ok_and(|e| e == Value::Reference(id))
                })
                .collect();
            if !staff.is_empty() {
                let last = i64::try_from(staff.len() - 1).map_err(|_| OVERFLOW)?;
                let pick = fire.for_entity(id).between(0, last)?;
                tx.set_property(staff[usize::try_from(pick)?], "employer", Value::Null)?;
            }
        }
    }
    commit(tx)
}
