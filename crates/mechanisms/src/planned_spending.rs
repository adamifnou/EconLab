//! Each household plans to buy the goods its money buys at the mean price, scaled by `z^alpha`.

use econlab_kernel::{EntityId, Process, World};
use econlab_model::{Category, Concept, Description, Module};

use crate::{
    Failure, OVERFLOW, active, check, commit, integer, optional_text_parameter, period_offset,
    set_whole, text, text_parameter, whole, whole_parameter,
};

/// The most goods a plan can start from (2^20); beyond it the run stops.
const MOST_GOODS_Q32: i128 = 1 << 52;

pub(crate) fn module() -> Module {
    Module {
        id: "planned_spending".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("agent"),
            text_parameter("money"),
            text_parameter("price"),
            text_parameter("plan"),
            text_parameter("unpriced"),
            text_parameter("every"),
            optional_text_parameter("at"),
            whole_parameter("alpha_num", 1, None),
            whole_parameter("alpha_den", 1, None),
            whole_parameter("price_unit", 1, None),
            whole_parameter("plan_unit", 1, None),
        ],
        description: Description {
            inputs: "The agent type and its properties `money` (a whole number of money sub-units), `price` (the mean price P, money sub-units per 1/`price_unit` of a good), the outputs `plan` and `unpriced`, the period `every`, optionally `at` (`start` or `end`, default `end`), the exponent alpha as `alpha_num` / `alpha_den` (0 < num <= den), `price_unit` (goods sub-units per price unit, 1000 for milli-goods) and `plan_unit` (the plan is in 1/`plan_unit` goods with 16 fraction bits, 1000 for docking).".to_string(),
            outputs: "Each active agent's `plan`, set once each period, and `unpriced`, which counts the periods in which its price was 0 or less.".to_string(),
            constraints: "`money`, `plan` and `unpriced` must be whole numbers from 0, and `price` any whole number; `plan` and `unpriced` must be mutable with no maximum. The parameters `alpha_num`, `alpha_den`, `price_unit` and `plan_unit` are whole numbers of 1 or more, with `alpha_num` no more than `alpha_den`. Alpha is not neutral to the good unit: the share of money spent is z^(alpha-1) with z in goods (docking protocol A11), so `price_unit` fixes what a good is. A market that reads the plan, such as `adjusting_prices` with `visits` (ticket 63) or `planned_shopping`, whose inventory unit is 1/k of a good reads it with plan_scale = 65536 * `plan_unit` / k (65536 in the docking, where both are 1000); `subsistence` and `random_need` with `plan` read it the same way, with plan_scale = 65536 * `plan_unit` (their goods are whole); `market` and `posted_prices` cannot read it. With a reader that copies the plan at the period's start (`subsistence`, `random_need`) this module should run with `at: start` and the same period as the reader's `plan_period`; with `at: end` the plan uses money one tick earlier, and the first period splits the starting value of `fixed_plan` (nothing if 0). With `adjusting_prices` it should run with `at: start`.".to_string(),
            information: "Reads only the agent's own money and mean price. It never reads need and does not require `subsistence`.".to_string(),
            randomness: "Uses no random streams.".to_string(),
            failure: "Refuses to install if a type or property is missing or invalid, `every` is omitted or not a unit or period of the calendar, `at` is not valid, alpha is not in (0, 1], or a unit is below 1. Stops the run with an error if z is above 2^20 goods or an amount overflows.".to_string(),
            rule: "Each period, for each active agent with price P above 0, z = money / (`price_unit` * P) goods, rounded down at 32 fraction bits. If z is below 1 good the plan is z; otherwise it is z^alpha, never more than z, rounded down in 1/`plan_unit` goods with 16 fraction bits, so the planned cost never exceeds the money. With P of 0 or less the plan is 0 and `unpriced` rises by 1.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, p.108, eq 12; the fixed-point arithmetic is the docking spec, docs/docking/lengnick-2013.md 8.1 and 8.2.".to_string(),
            concepts: vec![
                (Concept::Prediction, "A household plans what it expects its money to buy at the mean price.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["planned_spending"]);
            let offset = period_offset(setup)?;
            let every = text(setup, "every")?;
            let agent = text(setup, "agent")?;
            let (money, price) = (text(setup, "money")?, text(setup, "price")?);
            let (plan, unpriced) = (text(setup, "plan")?, text(setup, "unpriced")?);
            let (num, den) = (whole(setup, "alpha_num")?, whole(setup, "alpha_den")?);
            let (price_unit, plan_unit) = (whole(setup, "price_unit")?, whole(setup, "plan_unit")?);
            if num > den {
                return Err("alpha must be at most 1".into());
            }
            check::entity_type(
                setup.world(),
                &agent,
                &[&money, &plan, &unpriced],
                &[&plan, &unpriced],
            )?;
            check::any_whole(setup.world(), &agent, &price)?;
            setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            setup.add_process(Process {
                name: "planned_spending".to_string(),
                phase: "planning".to_string(),
                every,
                offset,
                run: Box::new(move |tick| {
                    let mut tx = tick.begin("planned_spending", None, &[], &[])?;
                    for id in active(&tx, &agent) {
                        let p = integer(&tx, id, &price)?;
                        if p <= 0 {
                            set_whole(&mut tx, id, &plan, 0)?;
                            let count = integer(&tx, id, &unpriced)?;
                            set_whole(&mut tx, id, &unpriced, count.checked_add(1).ok_or(OVERFLOW)?)?;
                            continue;
                        }
                        let planned = planned(&tx, id, &money, p, (num, den), (price_unit, plan_unit))?;
                        set_whole(&mut tx, id, &plan, planned)?;
                    }
                    commit(tx)
                }),
            });
            Ok(())
        },
    }
}

/// The plan, in 1/`plan_unit` goods with 16 fraction bits, of an agent with a positive price.
fn planned(
    world: &World,
    id: EntityId,
    money: &str,
    price: i64,
    (num, den): (i64, i64),
    (price_unit, plan_unit): (i64, i64),
) -> Result<i64, Failure> {
    let money = i128::from(integer(world, id, money)?);
    let z_q32 = (money << 32) / (i128::from(price_unit) * i128::from(price));
    if z_q32 > MOST_GOODS_Q32 {
        return Err("a household's money buys more than 2^20 goods".into());
    }
    let linear = i64::try_from((z_q32 * i128::from(plan_unit)) >> 16).map_err(|_| OVERFLOW)?;
    if z_q32 < 1 << 32 {
        return Ok(linear);
    }
    Ok(crate::maths::pow_ratio(z_q32, num, den, plan_unit)?.min(linear))
}
