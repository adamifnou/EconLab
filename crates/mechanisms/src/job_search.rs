//! An unemployed worker samples firms with vacancies and takes the best wage it accepts.

use econlab_kernel::{Process, Tick, Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, Setting, active, check, commit, daily, integer, optional_text,
    optional_text_parameter, per_agent, period_offset, set_whole, setting, text, text_parameter,
    whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "job_search".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("worker"),
            text_parameter("firm"),
            text_parameter("every"),
            optional_text_parameter("at"),
            optional_text_parameter("accept"),
            Parameter {
                name: "replacement".to_string(),
                value_type: ValueType::Boolean,
                default: Some(Value::Boolean(false)),
                unit: None,
                per_agent: false,
            },
            per_agent(whole_parameter("sample", 1, None)),
            Parameter {
                default: Some(Value::Null),
                ..whole_parameter("staff", 0, None)
            },
        ],
        description: Description {
            inputs: "The names of the worker and firm types, the period `every`, with `at`, which must be `start` (null and `end` are refused), and `sample`, m, a whole number of at least 1 (one number or a per-worker property): how many firms with vacancies a worker looks at. Each worker's employer and reservation_wage, and each firm's wage and vacancies. Optional `accept`, `best` (default) or `first`: with `first`, `sample` is the number of firms a worker visits, in random order among all active firms. Optional `replacement`, a true or false flag, false unless set, which needs `accept = first`: the visits are then draws with replacement, so a firm can be visited twice. Optional `staff`, a whole number of at least 0: how many jobless workers each firm starts with.".to_string(),
            outputs: "The employer of each worker that takes a job, and one fewer vacancy at the firm it joins, set at each period's start.".to_string(),
            constraints: "A vacancy count never falls below 0: a firm with no vacancies is never drawn. A worker never takes a wage below its reservation wage.".to_string(),
            information: "A worker sees only the wage and vacancies of the m firms it draws, and its own reservation wage and employer; it does not see firms it does not draw.".to_string(),
            randomness: "Uses up to three streams. `job_search`, keyed by the worker, draws which firms a worker looks at. `job_order` puts the workers in a new order each period. With `staff`, `job_staff` shuffles the jobless workers handed to the firms on the first tick.".to_string(),
            failure: "Refuses to install if `at` is omitted, null or `end`, `replacement` is true without `accept = first`, `accept` is neither `best` nor `first`, `every` is not a unit or period of the calendar, `sample` is below 1, a type is missing, or a type lacks a needed property: a whole-number `reservation_wage` and an optional mutable Reference `employer` on workers, whole-number `wage` and writable `vacancies` on firms. Stops the run with an error if an amount overflows.".to_string(),
            rule: "At each period's `start`, the active workers with no employer are put in a random order, new each period, and each in turn draws m distinct active firms with at least one vacancy (all of them if fewer). It takes the highest wage at or above its reservation wage, the first drawn among equals, sets its employer to that firm and lowers the firm's vacancies by 1, so the next worker sees the change. With `accept = first`, it instead visits m distinct active firms (vacancies or not) in random order and takes the first with a vacancy and a wage at or above its reservation wage. With `replacement`, the m visits are instead m uniform draws, with replacement, from all active firms. A worker with no acceptable offer stays unemployed. With `staff`, on the run's first tick, in the demographics phase, the jobless active workers are put in a random order and each active firm, in identifier order, takes the next `staff` of them as its employees until the workers run out; vacancies are not changed.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, pp.106-107; the whole-number rounding and order of service are EconLab design.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A worker takes the best wage it accepts among the firms it looks at.".to_string()),
                (Concept::Interaction, "Workers and firms match through vacancies.".to_string()),
                (Concept::Stochasticity, "Which firms a worker looks at is random.".to_string()),
                (Concept::Heterogeneity, "Each worker can look at a different number of firms.".to_string()),
            ],
        },
        install: |setup| {
            setup.declare_events(&["job_search"]);
            // Names any `at` other than start or end in its refusal.
            let offset = period_offset(setup)?;
            if optional_text(setup, "at").as_deref() != Some("start") {
                return Err("set at = start: jobs are sought on a period's first tick, so null and end are refused".into());
            }
            let (worker, firm) = (text(setup, "worker")?, text(setup, "firm")?);
            let every = text(setup, "every")?;
            let first = match optional_text(setup, "accept").as_deref() {
                None | Some("best") => false,
                Some("first") => true,
                Some(other) => return Err(format!("accept must be best or first, not {other}").into()),
            };
            let replacement = setup.parameter("replacement") == Some(&Value::Boolean(true));
            if replacement && !first {
                return Err("replacement needs accept = first".into());
            }
            let sample = setting(setup, "sample", &worker)?;
            let world = setup.world();
            check::entity_type(world, &worker, &["reservation_wage"], &[])?;
            check::reference(world, &worker, "employer")?;
            check::entity_type(world, &firm, &["wage", "vacancies"], &["vacancies"])?;
            check::different("type", ("worker", &worker), ("firm", &firm))?;
            setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            if let Some(Value::Integer(staff)) = setup.parameter("staff") {
                let (staff, worker, firm) = (*staff, worker.clone(), firm.clone());
                setup.add_process(daily("job_staff", "demographics", move |tick| {
                    start_staff(tick, &worker, &firm, staff)
                }));
            }
            setup.add_process(Process {
                name: "job_search".to_string(),
                phase: "planning".to_string(),
                every,
                offset,
                run: Box::new(move |tick| step(tick, &worker, &firm, &sample, first, replacement)),
            });
            Ok(())
        },
    }
}

/// Each jobless worker looks at `sample` firms with vacancies and joins the best acceptable one.
fn step(
    tick: &mut Tick<'_>,
    worker: &str,
    firm: &str,
    sample: &Setting,
    first: bool,
    replacement: bool,
) -> Result<(), Failure> {
    let draws = tick.random("job_search");
    let mut draws_order = tick.random("job_order");
    let mut tx = tick.begin("job_search", None, &[], &[])?;
    let mut order = active(&tx, worker);
    // A separate stream, so the firms each worker draws do not depend on the order.
    draws_order.shuffle(&mut order);
    let firms = active(&tx, firm);
    for id in order {
        if tx.property(id, "employer")? != Value::Null {
            continue;
        }
        let mut open = vec![];
        for f in &firms {
            if first || integer(&tx, *f, "vacancies")? > 0 {
                open.push(*f);
            }
        }
        let mut visits = draws.for_entity(id);
        let m = usize::try_from(sample.of(&tx, id)?)?;
        if replacement {
            open.clear();
            for _ in 0..if firms.is_empty() { 0 } else { m } {
                open.push(firms[visits.between(0, firms.len() as i64 - 1)? as usize]);
            }
        } else {
            visits.shuffle(&mut open);
            open.truncate(m);
        }
        let reservation = integer(&tx, id, "reservation_wage")?;
        let mut best: Option<(i64, _)> = None;
        for f in open {
            let wage = integer(&tx, f, "wage")?;
            let acceptable = wage >= reservation && integer(&tx, f, "vacancies")? > 0;
            if acceptable && (first || best.is_none_or(|(top, _)| wage > top)) {
                best = Some((wage, f));
                if first {
                    break;
                }
            }
        }
        if let Some((_, f)) = best {
            tx.set_property(id, "employer", Value::Reference(f))?;
            let left = integer(&tx, f, "vacancies")? - 1;
            set_whole(&mut tx, f, "vacancies", left)?;
        }
    }
    commit(tx)
}

/// On the run's first tick, each firm in turn takes `staff` random jobless workers.
fn start_staff(tick: &mut Tick<'_>, worker: &str, firm: &str, staff: i64) -> Result<(), Failure> {
    if tick.number() != 1 {
        return Ok(());
    }
    let mut jobless = vec![];
    for id in active(tick, worker) {
        if tick.property(id, "employer")? == Value::Null {
            jobless.push(id);
        }
    }
    tick.random("job_staff").shuffle(&mut jobless);
    let mut tx = tick.begin("job_search", None, &[], &[])?;
    let mut jobless = jobless.into_iter();
    for f in active(&tx, firm) {
        for id in jobless.by_ref().take(usize::try_from(staff)?) {
            tx.set_property(id, "employer", Value::Reference(f))?;
        }
    }
    commit(tx)
}
