//! Sells the good at the prices producers hold, to households that shop around for a plan.

use econlab_kernel::{Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    interface,
    market::{Price, install},
    optional_text_parameter, per_agent, text_parameter, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "planned_shopping".to_string(),
        version: 1,
        categories: vec![Category::Allocation],
        provides: vec![interface("allocation", 1)],
        requires: vec![interface("money", 1)],
        conflicts: vec![
            "adjusting_prices".to_string(),
            "administrative_allocation".to_string(),
            "posted_prices".to_string(),
        ],
        parameters: vec![
            text_parameter("household"),
            text_parameter("producer"),
            text_parameter("good"),
            text_parameter("money"),
            text_parameter("link"),
            Parameter {
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(1_000_000),
                },
                default: Some(Value::Null),
                ..whole_parameter("quantity_search_ppm", 0, None)
            },
            Parameter {
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(1_000_000),
                },
                default: Some(Value::Null),
                ..whole_parameter("price_search_ppm", 0, None)
            },
            Parameter {
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(100),
                },
                default: Some(Value::Null),
                ..whole_parameter("switch_percent", 0, None)
            },
            per_agent(whole_parameter("known", 1, None)),
            whole_parameter("visits", 1, None),
            text_parameter("plan"),
            text_parameter("plan_period"),
            optional_text_parameter("search_period"),
            optional_text_parameter("shortfall_sum"),
            optional_text_parameter("requested"),
            optional_text_parameter("sold"),
            optional_text_parameter("shortfall"),
            optional_text_parameter("search_weight"),
            Parameter {
                default: Some(Value::Null),
                ..whole_parameter("search_weight_offset", 0, None)
            },
            optional_text_parameter("fallbacks"),
            Parameter {
                value_type: ValueType::Boolean,
                default: Some(Value::Null),
                ..text_parameter("uniform_replacement")
            },
            Parameter {
                value_type: ValueType::Boolean,
                default: Some(Value::Null),
                ..text_parameter("eat")
            },
            Parameter {
                value_type: ValueType::Boolean,
                default: Some(Value::Null),
                ..text_parameter("replacement")
            },
            whole_parameter("plan_scale", 1, Some(1)),
            Parameter {
                value_type: ValueType::Integer {
                    min: Some(1),
                    max: Some(100),
                },
                default: Some(Value::Integer(100)),
                ..whole_parameter("stop_percent", 1, None)
            },
        ],
        description: Description {
            inputs: "Each household's money and plan, and each producer's money, stock of the good and `price`, a required whole-number property of the producer type with a minimum of at least 1, which another module sets. `link` names a link entity type with mutable optional Reference properties `buyer` and `seller`, and `known` (required; whole, at least 1, per agent) is how many sellers each household keeps links to. `visits` (whole, at least 1) is how many sellers a household visits a day; `plan` is a household property (required whole number, 0 or more) with the period's planned quantity in sub-units of `plan_scale` (whole, at least 1, default 1) per good, `plan_period` the plan's period (a unit or period of the calendar; day 0 is its first tick), and `stop_percent` (1 to 100, default 100) the share of the day's plan after which a household stops. Optional `requested` names a mutable required whole-number producer property that records the units asked of the producer this tick. Optional `sold` names a mutable required whole-number producer property that records the units the producer sold this tick. Optional `shortfall` names a mutable required whole-number property of the `link` type that records, for each link of an active household, the units asked at that seller this tick and not got. Optional `search_period` names a unit or period of the calendar: the price search and quantity search then run only on the first tick of each such period, while the top-up of links runs every tick. Optional `shortfall_sum` (needs `search_period` and `shortfall`) names a mutable required whole-number property of the `link` type, other than `shortfall`'s, that each tick adds that tick's `shortfall` to, and that each search sets to 0 after it has read it. Optional `replacement` (true or false, false if absent) makes each visit an independent draw among the household's linked active sellers. Optional `quantity_search_ppm` (0 to 1,000,000; needs `shortfall`) is the chance, in parts per million, that a household drops a seller picked in proportion to its shortfall for an unknown one. Optional `price_search_ppm` (0 to 1,000,000) is the chance, in parts per million, that a household looks at one unknown seller, and `switch_percent` (0 to 100, 0 if absent; needs `price_search_ppm`) how far below its known seller's price, in percent, that seller's price must be at most. Optional `search_weight` (needs `quantity_search_ppm` or `price_search_ppm`) names a required whole-number producer property, 0 or more, that weights the replacement draw. Optional `search_weight_offset` (whole, 0 or more, 0 if absent; needs `search_weight`) is added to every such weight in the draw. Optional `fallbacks` (needs `search_weight`) names a mutable required whole-number household property that counts the weighted draws that fell back to uniform. Optional `uniform_replacement` (true or false, false if absent; needs `quantity_search_ppm`) makes the replacement uniform even with `search_weight`, counting no fallback. Optional `eat` (true or false, false if absent) makes households consume what they buy.".to_string(),
            outputs: "The good traded for money, and link entities, created in planning with status Active, the `seller` of an existing link rewritten there when a household moves it to another seller, and links ended there when a household has more than `known` links to active sellers. No labour is traded, no wage or `wanted` amount is used, and no price is written by this module, which only reads each seller's `price`.".to_string(),
            constraints: "Money is conserved. A household buys at most what it still wants of the day's plan and what its money buys. Every trade is at the seller's `price` as it stands, which this module never changes. With `eat`, the goods a household bought are removed from the world, and only by a `consume` event.".to_string(),
            information: "Each household knows the sellers it has a link entity to and sees their prices; each seller sees only the asks made of it. There is no market-wide price.".to_string(),
            randomness: "Uses, in planning, the stream `search`, keyed by household, to pick the sellers a household links to (the top-up draws on the household's stream, quantity search on its split 2 and price search, only with `price_search_ppm`, on its split 3, and the ending of surplus links on its split 4), and, in allocation, the stream `plan`, keyed by household and by the first tick of the plan period, for the phase of its plan, `service` for the order of households and `visits`, keyed by household, for the order or the draws of its visits.".to_string(),
            failure: "Refuses to install if a type or property is missing, a needed interface is not provided, the money parameter names a property the module sets, `plan_period` or `search_period` is not a unit or period of the calendar, `shortfall_sum` is given without `search_period` or `shortfall`, names `shortfall`'s property, or is not a mutable required whole number of the link type, `search_period` and `quantity_search_ppm` are given without `shortfall_sum`, `quantity_search_ppm` is given without `shortfall`, `switch_percent` is given without `price_search_ppm`, `uniform_replacement` (true) is given without `quantity_search_ppm`, `fallbacks` is given without `search_weight`, names the household's money or `plan` property, or is not a mutable required whole number of the household type, `search_weight_offset` is given without `search_weight` or is negative, `search_weight` is given without `quantity_search_ppm` or `price_search_ppm` or is not a required whole number, 0 or more, of the producer type, `shortfall` is not a mutable required whole number of the link type, `requested` or `sold` is not a mutable required whole number of the producer type or names its money or `price` property, `sold` names the same property as `requested`, `plan` is not a required whole number of the household type, the producers' `price` is not a required whole number with a minimum of at least 1, or the link type lacks a mutable optional Reference `buyer` or `seller`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "The search is its own daily process, `search`, in the planning phase, so modules after it in planning see its result the same tick; the trade is the process `goods` in the allocation phase, which only reads the links. In planning, each household with fewer than `known` links to active sellers gets new links to distinct sellers it does not know until it has `known` or knows every active seller (links to closed sellers are reused, their `seller` rewritten, before new links are created); before that, a household with more than `known` links to active sellers keeps `known` of them, drawn by a shuffle of its links in seller identifier order, and ends the rest; this top-up runs every tick. There is no switch step: households move links only by the two searches below, which run on every tick or, with `search_period`, only the first tick of each period. With `price_search_ppm`, each household, with chance `price_search_ppm` / 1,000,000, draws one unknown active seller (in proportion to `search_weight` plus `search_weight_offset` if given) and one known seller and moves that link to the new seller if 100 x new price <= (100 - `switch_percent`) x old price; with `quantity_search_ppm`, each household whose links to active sellers, not moved by that step, carry a positive `shortfall` as it stood at the start of the tick picks one in proportion to its `shortfall` (a draw from 0 to the total less 1, walked over the cumulative `shortfall` in seller identifier order) and with chance `quantity_search_ppm` / 1,000,000 moves that link to an unknown active seller, drawn equally likely or, with `search_weight` and unless `uniform_replacement` is true, in proportion to that property plus `search_weight_offset` by the same walk (equally likely if every weight, offset included, is 0, which adds 1 to the household's `fallbacks` property, if named, in the same transaction as the moves); with `shortfall_sum`, that weight is the link's `shortfall_sum` as it stood at the start of the tick instead of its `shortfall`, and the search then sets the `shortfall_sum` of every link, those of inactive households included, to 0 (a dead link reused by the daily top-up also restarts its sum at 0), so each tick's `shortfall` adds to it after the market. In allocation, households are served one at a time in a random order, new each day. A household's goods for the day are floor((c(d+1)+u)/(T S)) - floor((cd+u)/(T S)) for its plan c, day d (from 0) of a period of T ticks, scale S and a draw u from 0 to T S - 1 made once per household and plan period, from the stream `plan`; it visits its linked active sellers in a fresh random order, each once and at most `visits` (with `replacement`, `visits` times, each visit to a seller drawn equally likely among them, so a seller may be visited more than once and its asks add up), buying at each the least of what it still wants, what its money buys and the seller's stock, at the seller's `price`, and stops once 100 x bought is at least `stop_percent` x the day's goods; what it did not buy lapses. With `requested`, each tick every active producer's property is overwritten with the sum, over the visits to it, of the least of what its buyer still wants and what the buyer's money buys at its price, whether or not the producer could supply it, and 0 if not visited. With `sold`, each tick every active producer's property is overwritten with the units it sold that tick, 0 if not visited. With `shortfall`, each tick every link of an active household is overwritten with what the household asked of that seller (as above) less what it bought there, 0 if not visited. With `eat`, right after the day's trades (in the allocation phase, not the consumption phase) each household's goods bought that day are removed from it and recorded in a `consume` event; goods it held before stay.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "Each household plans a quantity for the period and shops for its share of it each day.".to_string()),
                (Concept::Interaction, "Households visit sellers one at a time and buy at their prices.".to_string()),
                (Concept::Heterogeneity, "Each household keeps its own links to sellers, and `known` can be set per agent.".to_string()),
                (Concept::Stochasticity, "The order of households and visits, the phase of each plan and the search are drawn by chance.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| install(setup, None, Price::Read("price")),
    }
}
