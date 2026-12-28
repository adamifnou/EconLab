//! Hires labour and sells the good at prices each seller sets for itself.

use econlab_kernel::{Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    interface,
    market::{Price, install},
    optional_text_parameter, per_agent, setting, text, text_parameter, whole_parameter,
};

/// A percentage from 0 to 100, with no default.
fn percentage(name: &str) -> Parameter {
    Parameter {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(100),
        },
        default: None,
        unit: None,
        per_agent: false,
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "adjusting_prices".to_string(),
        version: 1,
        categories: vec![Category::Allocation],
        provides: vec![interface("allocation", 1)],
        requires: vec![interface("household_demand", 2), interface("money", 1)],
        conflicts: vec![
            "administrative_allocation".to_string(),
            "posted_prices".to_string(),
        ],
        parameters: vec![
            text_parameter("household"),
            text_parameter("producer"),
            text_parameter("labour"),
            text_parameter("good"),
            text_parameter("money"),
            per_agent(percentage("wage_change")),
            per_agent(percentage("price_change")),
            optional_text_parameter("hiring"),
            optional_text_parameter("link"),
            Parameter {
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(1_000_000),
                },
                default: Some(Value::Null),
                ..whole_parameter("switch_ppm", 0, None)
            },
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
            per_agent(Parameter {
                default: Some(Value::Null),
                ..whole_parameter("known", 1, None)
            }),
            Parameter {
                default: Some(Value::Null),
                ..whole_parameter("visits", 1, None)
            },
            optional_text_parameter("plan"),
            optional_text_parameter("plan_period"),
            optional_text_parameter("search_period"),
            optional_text_parameter("shortfall_sum"),
            optional_text_parameter("requested"),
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
            // Left null unless set, so the manifests of models without `visits` do not change.
            Parameter {
                default: Some(Value::Null),
                ..whole_parameter("plan_scale", 1, None)
            },
            Parameter {
                value_type: ValueType::Integer {
                    min: Some(1),
                    max: Some(100),
                },
                default: Some(Value::Null),
                ..whole_parameter("stop_percent", 1, None)
            },
        ],
        description: Description {
            inputs: "As posted_prices, plus each household's wage and each producer's price, and the percentage each moves by. Optional `link` names a link entity type with mutable optional Reference properties `buyer` and `seller`, and `known` (whole, at least 1, per agent) is how many sellers each household keeps links to; `switch_ppm` (0 to 1,000,000, 0 if absent) is how far below its known seller's price, in parts per million, an unknown seller's price must be for a household to switch. Optional `search_period` (needs `link`) names a unit or period of the calendar: the switch, price search and quantity search then run only on the first tick of each such period, while the top-up of links runs every tick. Optional `visits` (whole, at least 1; needs `link`, `plan` and `plan_period`) turns on sequential shopping: `plan` is a household property (required whole number, 0 or more) with the period's planned quantity in sub-units of `plan_scale` (whole, at least 1, default 1) per good, `plan_period` the plan's period (day 0 is its first tick), and `stop_percent` (1 to 100, default 100) the share of the day's plan after which a household stops. Optional `requested` (needs `visits`) names a mutable required whole-number producer property that records the units asked of the producer this tick. Optional `shortfall` (needs `visits`) names a mutable required whole-number property of the `link` type that records, for each link of an active household, the units asked at that seller this tick and not got. Optional `shortfall_sum` (needs `search_period` and `shortfall`) names a mutable required whole-number property of the `link` type, other than `shortfall`'s, that each tick adds that tick's `shortfall` to, and that each search sets to 0 after it has read it. Optional `replacement` (true or false, false if absent; needs `visits`) makes each visit an independent draw among the household's linked active sellers. Optional `quantity_search_ppm` (0 to 1,000,000; needs `shortfall`) is the chance, in parts per million, that a household drops a seller picked in proportion to its shortfall for an unknown one. Optional `search_weight` (needs `quantity_search_ppm` or `price_search_ppm`) names a required whole-number producer property, 0 or more, that weights the replacement draw. Optional `search_weight_offset` (whole, 0 or more, 0 if absent; needs `search_weight`) is added to every such weight in the draw. Optional `fallbacks` (needs `search_weight`) names a mutable required whole-number household property that counts the weighted draws that fell back to uniform. Optional `uniform_replacement` (true or false, false if absent; needs `quantity_search_ppm`) makes the replacement uniform even with `search_weight`, counting no fallback. Optional `price_search_ppm` (0 to 1,000,000; needs `link`) is the chance, in parts per million, that a household looks at one unknown seller, and `switch_percent` (0 to 100, 0 if absent; needs `price_search_ppm`) how far below its known seller's price, in percent, that seller's price must be at most. Optional `eat` (true or false, false if absent; needs `visits`) makes households consume what they buy. `wanted` is then neither read nor required.".to_string(),
            outputs: "Labour and the good traded for money, and each seller's own wage or price moved after the market. With `link`, link entities, created with status Active, and the `seller` of an existing link rewritten when a household replaces or switches a seller, and links ended when a household has more than `known` links to active sellers.".to_string(),
            constraints: "Money is conserved. With `eat`, the goods a household bought are removed from the world, and only by a `consume` event. A price never falls below 1. Each seller changes its price by a percentage from 0 to 100.".to_string(),
            information: "With `link`, each household also knows the sellers it has a link entity to. Each seller sees only whether it sold out, and each buyer sees the sellers' posted prices; there is no market-wide price.".to_string(),
            randomness: "Uses the stream `rationing` to decide by chance who is rationed on the long side of each price group, and, with `link`, the stream `search`, keyed by household, to pick the sellers a household links to (the top-up draws on the household's stream, the switch on its split 1, quantity search on split 2, price search on split 3 and the ending of surplus links on split 4). With `visits`, the stream `plan`, keyed by household and by the first tick of the plan period, for the phase of its plan, `service` for the order of households and `visits`, keyed by household, for the order or the draws of its visits.".to_string(),
            failure: "Refuses to install if a type or property is missing, a needed interface is not provided, the money parameter names a property the module sets, or `known`, `switch_ppm`, `price_search_ppm`, `switch_percent` or `visits` or `search_period` is given without `link`, `search_period` is not a unit or period of the calendar, `shortfall_sum` is given without `search_period` or `shortfall`, names `shortfall`'s property, or is not a mutable required whole number of the link type, `search_period` and `quantity_search_ppm` are given without `shortfall_sum`, `switch_ppm` is given together with `price_search_ppm`, `visits` is given without `plan` or `plan_period` or `plan_period` is not a unit or period of the calendar, or `plan`, `plan_period`, `plan_scale`, `stop_percent`, `requested`, `shortfall`, `replacement` (true) or `eat` (true) is given without `visits`, `quantity_search_ppm` is given without `shortfall`, `switch_percent` is given without `price_search_ppm`, `uniform_replacement` (true) is given without `quantity_search_ppm`, `fallbacks` is given without `search_weight`, names the household's money, wage, `wanted` or `plan` property, or is not a mutable required whole number of the household type, `search_weight_offset` is given without `search_weight` or is negative, `search_weight` is given without `quantity_search_ppm` or `price_search_ppm` or is not a required whole number, 0 or more, of the producer type, `shortfall` is not a mutable required whole number of the link type, `requested` is not a mutable required whole number of the producer type or names its money, price or `hiring` property, or `plan` is not a required whole number of the household type, or the link type lacks a mutable optional Reference `buyer` or `seller`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "With `link`, before trade each household with more than `known` links to active sellers keeps `known` of them, drawn by a shuffle of its links in seller identifier order, and ends the rest; each household with fewer than `known` links to active sellers gets new links to distinct sellers it does not know until it has `known` or knows every active seller (links to closed sellers are reused, their `seller` rewritten, before new links are created); then, on every tick or, with `search_period`, only the first tick of each period, each household draws one unknown active seller and one known seller and moves that link to the new seller if new price x 1,000,000 < old price x (1,000,000 - `switch_ppm`), or, with `price_search_ppm`, which replaces that step, only with chance `price_search_ppm` / 1,000,000 (drawn first, the unknown seller drawn as with `quantity_search_ppm` below, in proportion to `search_weight` plus `search_weight_offset` if given) and if 100 x new price <= (100 - `switch_percent`) x old price; with `quantity_search_ppm`, each household whose links to active sellers, not moved by that step, carry a positive `shortfall` as it stood at the start of the tick picks one in proportion to its `shortfall` (a draw from 0 to the total less 1, walked over the cumulative `shortfall` in seller identifier order) and with chance `quantity_search_ppm` / 1,000,000 moves that link to an unknown active seller, drawn equally likely or, with `search_weight` and unless `uniform_replacement` is true, in proportion to that property plus `search_weight_offset` by the same walk (equally likely if every weight, offset included, is 0, which, here and in price search, adds 1 to the household's `fallbacks` property, if named, in the same transaction as the moves); with `shortfall_sum`, that weight is the link's `shortfall_sum` as it stood at the start of the tick instead of its `shortfall`, and the search (which runs only on the first tick of each `search_period`, if given) then sets the `shortfall_sum` of every link, those of inactive households included, to 0 (a dead link reused by the daily top-up also restarts its sum at 0), so each tick's `shortfall` adds to it after the market and the sum holds the shortfalls since the last search; households are then served one at a time in a random order, new each day, each buying from its linked sellers, cheapest first (ties by identifier), instead of the price groups below. With `visits`, a household's goods for the day are floor((c(d+1)+u)/(T S)) - floor((cd+u)/(T S)) for its plan c, day d (from 0) of a period of T ticks, scale S and a draw u from 0 to T S - 1 made once per household and plan period, from the stream `plan`; it visits its linked active sellers in a fresh random order, each once and at most `visits` (with `replacement`, `visits` times, each visit to a seller drawn equally likely among them, so a seller may be visited more than once and its asks add up), buying at each the least of what it still wants, what its money buys and the seller's stock, and stops once 100 x bought is at least `stop_percent` x the day's goods; what it did not buy lapses. With `requested`, each tick every active producer's property is overwritten with the sum, over the visits to it, of the least of what its buyer still wants and what the buyer's money buys at its price, whether or not the producer could supply it, and 0 if not visited. With `shortfall`, each tick every link of an active household is overwritten with what the household asked of that seller (as above) less what it bought there, 0 if not visited. With `eat`, right after the day's trades (in the allocation phase, not the consumption phase) each household's goods bought that day are removed from it and recorded in a `consume` event; goods it held before stay, and a later consumption-phase module such as `subsistence` finds the bought goods gone, so pairing `eat` with `subsistence` is not useful. Each seller sets its own price. Sellers with something to offer are grouped by price and trade from the cheapest group up; within a group the longer side is rationed by chance. After the market, a seller that sold out raises its price by its percentage and one that did not lowers it (never below 1); sellers with nothing to offer keep their price.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "Each seller sets its own wage or price and raises it after selling out, lowers it otherwise.".to_string()),
                (Concept::Interaction, "Buyers and sellers trade, cheapest price first.".to_string()),
                (Concept::Heterogeneity, "Price-change percentages can be set per agent.".to_string()),
                (Concept::Stochasticity, "The long side of a market is rationed by chance.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            let (household, producer) = (text(setup, "household")?, text(setup, "producer")?);
            let wage_change = setting(setup, "wage_change", &household)?;
            let price_change = setting(setup, "price_change", &producer)?;
            install(
                setup,
                Some(Price::Own("wage", wage_change)),
                Price::Own("price", price_change),
            )
        },
    }
}
