# Creating worlds

A **world** is an economy you describe and then run. You say who lives in it, what they own and which rules they follow. EconLab runs it one day at a time.

A world can be written in Rust, or saved as a manifest file (JSON) that you edit by hand or in the browser editor. You don't need to know Rust well: you can copy the examples here and change the values. Every Rust example here is run by `cargo test`.

You need Rust installed and a copy of this repository. The browser editor also needs Node 26 and `wasm-pack`.

## Change an existing world

Start here. Two worlds come ready-made:

| World | What happens each day |
|---|---|
| `village()` | Ten households work, a bakery bakes, and bread is shared out by rule. |
| `money_village()` | The same, but the bakery pays wages and households buy their bread. |

Create the file `crates/mechanisms/examples/my_world.rs` (and the `examples` folder) with this in it. It raises the price of bread from 2 to 3:

```rust
use econlab_kernel::Value;
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::Model;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Take a world and change it.
    let mut manifest = money_village();
    let market = manifest
        .modules
        .iter_mut()
        .find(|module| module.id == "posted_prices")
        .expect("the village has a market");
    for (name, value) in &mut market.parameters {
        if name == "price" {
            *value = Value::Integer(3);
        }
    }

    // 2. Start it.
    let mut model = Model::start(manifest, &catalogue())?;

    // 3. Run ten days.
    for _ in 0..10 {
        let day = model.step()?;
        let world = model.world();
        let mut hungry = 0;
        let mut unsold = 0;
        for id in world.entity_ids() {
            if world.type_name(id)? == "bakery" {
                unsold = world.stock(id, "bread")?;
            } else if world.property(id, "unmet")? != Value::Integer(0) {
                hungry += 1;
            }
        }
        println!("day {day}: {hungry} hungry households, {unsold} unsold loaves");
#       assert_eq!((hungry, unsold), (10, 10 * day as i64));
    }
    Ok(())
}
```

Leave out any line starting with `#`: it only checks this guide. Then run:

```sh
cargo run -p econlab-mechanisms --example my_world
```

You should see this:

```text
day 1: 10 hungry households, 10 unsold loaves
day 2: 10 hungry households, 20 unsold loaves
day 3: 10 hungry households, 30 unsold loaves
```

and so on. Bread now costs more than wages can buy, so people go hungry while loaves pile up.

Other things to try:

| Change | How |
|---|---|
| Wages of 2 | set `wage` the same way as `price` |
| 20 households | `manifest.initial[0].count = 20;` |
| Different luck | `manifest.seed = 2;` |

The **seed** decides everything left to chance, such as who gets the last loaf. The same world with the same seed always gives the same result. A different seed only matters in a world where something is shared out by chance.

## Build a world from scratch

A world is described by a **manifest**, which has these parts:

| Part | What it is |
|---|---|
| `name`, `version` | yours to choose |
| `engine` | always `engine_version().to_string()` |
| `entity_types` | the kinds of people and businesses, and the properties each has |
| `resources` | what can be made, held, traded and used up |
| `initial` | who exists on day 0, and what they start with |
| `modules` | the rules of the economy, from [the list below](#modules) |
| `absent` | the parts of an economy you are leaving out on purpose |
| `calendar`, `phases` | what a day is, and the order things happen in it |
| `seed` | the source of chance |
| `rules` | optional small rules that change a property, from [Rules](#rules) |

Here is an island where four fishers share one boat. Three hours of work catch one fish, and each fisher eats two fish a day.

```rust
use econlab_kernel::{
    Calendar, EntityType, Property, Resource, ResourceNature, Value, ValueType, engine_version,
};
use econlab_mechanisms::catalogue;
use econlab_model::{Category, EntityGroup, Manifest, Model, ModuleUse, standard_phases};

fn text(name: &str, value: &str) -> (String, Value) {
    (name.to_string(), Value::String(value.to_string()))
}

fn whole(name: &str, value: i64) -> (String, Value) {
    (name.to_string(), Value::Integer(value))
}

/// A whole-number property that starts at 0 unless you say otherwise.
fn property(name: &str, mutable: bool) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min: Some(0), max: None },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable,
    }
}

fn resource(name: &str, unit: &str, nature: ResourceNature) -> Resource {
    Resource {
        name: name.to_string(),
        unit: unit.to_string(),
        nature,
        storable: false, // Whatever is left at the end of the day is lost.
        transformable: true,
        transferable: true,
        location_dependent: false,
    }
}

fn module(id: &str, version: u32, parameters: Vec<(String, Value)>) -> ModuleUse {
    ModuleUse { id: id.to_string(), version, parameters }
}

fn island() -> Manifest {
    let mut phases = standard_phases();
    phases.push("consumption".to_string()); // Where `subsistence` has people eat.

    Manifest {
        name: "island".to_string(),
        purpose: None,
        version: 1,
        engine: engine_version().to_string(),
        entity_types: vec![
            EntityType {
                name: "fisher".to_string(),
                version: 1,
                // `subsistence` asks for these five.
                properties: vec![
                    property("need", false),
                    property("hours", false),
                    property("wanted", true),
                    property("urgent", true),
                    property("unmet", true),
                ],
            },
            EntityType {
                name: "boat".to_string(),
                version: 1,
                properties: vec![],
            },
        ],
        resources: vec![
            resource("labour", "hour", ResourceNature::Renewable),
            resource("fish", "fish", ResourceNature::Consumable),
        ],
        initial: vec![
            EntityGroup {
                entity_type: "fisher".to_string(),
                count: 4,
                values: vec![whole("need", 2), whole("hours", 6)]
                    .into_iter()
                    .map(|(name, value)| (name, value.into()))
                    .collect(),
                stocks: vec![],
            },
            EntityGroup {
                entity_type: "boat".to_string(),
                count: 1,
                values: vec![],
                stocks: vec![],
            },
        ],
        modules: vec![
            module("subsistence", 2, vec![
                text("household", "fisher"),
                text("labour", "labour"),
                text("good", "fish"),
            ]),
            module("recipe", 1, vec![
                text("producer", "boat"),
                text("labour", "labour"),
                text("good", "fish"),
                whole("labour_per_batch", 3),
                whole("good_per_batch", 1),
            ]),
            module("administrative_allocation", 2, vec![
                text("household", "fisher"),
                text("producer", "boat"),
                text("labour", "labour"),
                text("good", "fish"),
            ]),
        ],
        absent: vec![
            Category::Information,
            Category::Demographics,
            Category::Finance,
            Category::Ownership,
            Category::Institutions,
            Category::ExternalSector,
        ],
        calendar: Calendar { unit: "day".to_string(), periods: vec![] },
        phases,
        seed: 1,
        rules: vec![],
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut model = Model::start(island(), &catalogue())?;
    for _ in 0..5 {
        model.step()?;
    }
    let fish = model.world().stock_flow("fish")?;
    println!("{} fish caught, {} eaten or lost", fish.inflows, fish.outflows);
#   assert_eq!((fish.inflows, fish.outflows), (40, 40));
#   for id in model.world().entity_ids() {
#       if model.world().type_name(id)? == "fisher" {
#           assert_eq!(model.world().property(id, "unmet")?, Value::Integer(0));
#       }
#   }
    Ok(())
}
```

It prints `40 fish caught, 40 eaten or lost`: 24 hours of work catch 8 fish a day, which is exactly what four fishers eat.

You choose the names of types and resources, and tell the modules about them in their settings. The names of properties such as `need` and `unmet` are fixed by the modules.

Starting values can differ from one member of a group to the next. Give a whole-number property a range instead of a number:

```json
{"Between": {"low": 1, "high": 3}}
```

Each member draws its own whole number from `low` to `high`, both included. The draws follow the manifest's `seed`, so the same seed gives the same worlds. A range is refused if `low` is above `high`, if the property isn't a whole number, or if it lies outside the property's bounds.

A property's `default` can be a range in the same way. Each household or business founded during a run then draws its own value from that range, unless its creating module sets the property.

A reference property, such as a person's `home`, can't use a range. Instead, a **spread** gives each member of a group a different entity. It names the first entity and how many to cycle over:

```json
{"Spread": {"entity_type": "household", "first": 0, "over": 1000}}
```

Member `i` of the group refers to entity `first + (i mod over)`, in order. The entities are numbered in the order they are created, group by group. So 1,000 people spread over 1,000 households give one person to each household, and 2,000 give two. A spread is refused if its property isn't a reference, if it reaches past the entities created before its group, or if it points at the wrong type. The refusal names the group.

## Save, load and edit a world as a file

A manifest saves as a JSON file, with `"format": 1` first. `Manifest::to_text` gives the text and `Manifest::from_text` reads it back, unchanged. Writing the file to disk is up to you, for example with `std::fs::write`:

```rust
use econlab_mechanisms::village;
use econlab_model::Manifest;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = village();
    let text = manifest.to_text();
    let loaded = Manifest::from_text(&text)?;
    assert_eq!(loaded, manifest);
    Ok(())
}
```

`from_text` refuses a file that is not JSON (with the line and column), that has no `format` or a format other than 1, or that has a field missing, unknown or of the wrong type. The message names the field. A file that reads cleanly but describes a broken economy is refused when the model starts, like any manifest.

The `examples` folder at the root of the repository has four worlds as files: `first-village.json`, `growth-village.json`, `varied-village.json` and `wheat-village.json`, which bakes bread from a starting stock of wheat until it runs out. Open one as a starting point.

### In the browser editor

The browser editor opens, edits, checks and runs a manifest with no code. To start it, run `npm run dev` in the repository and open the address that Vite prints. Then:

| Action | What happens |
|---|---|
| Open example | loads one of the example files |
| Open file | loads a `.json` file of your own. A file that is refused still opens, so you can fix it. |
| Forms | edit the model's name, version and seed, its calendar and phases, entity types, resources, starting groups and modules |
| Save | downloads the file as `<name>.json`. A file that can't be read is not saved. A world that is refused can be saved, so unfinished work is kept. |
| Run for N days or years | runs a copy of the world as it is. Run is only enabled when the check passes. |

The editor checks the world after every change and shows the reason if it is refused. While it runs, the results show the number living per type, the total stock per resource, and each numeric property's sum or mean, as charts. A table gives the latest day. Pause, Resume and Stop control the run. Stop keeps the results so far.

## Modules

Each module is one piece of an economy. This is all of them. A setting without a default must be given.

Some settings can be `{"String": "<property>"}` instead of a number. Each agent then uses its own value of that property, instead of one number for all. A plain number still means the same for everyone. The settings that accept this are `reserve` in `subsistence` and `random_need`, `variation` in `random_need`, `wage_change`, `price_change` and `known` in `adjusting_prices`, `known` in `planned_shopping`, `speed` in `adaptive_expectations`, `sample` in `job_search`, and `raise_ppm` and `cut_ppm` in `inventory_pricing`. The property must be required and whole, and its bounds must keep every value inside the setting's own range. For `wage_change`, `price_change` and `speed` that range is 0 to 100; for `known` and `sample` it is 1 or more; for `raise_ppm` it is 0 to 1,000,000 and for `cut_ppm` 0 to 999,999.

### `subsistence` (version 2, category Behavior)

People work, decide how much they want, and eat.

| Setting | Meaning |
|---|---|
| `household` | the type that works and eats |
| `labour`, `good` | the resources they supply and eat |
| `reserve` | how much they try to keep in store beyond a day's need; 0 by default. May be `{"String": "<property>"}` to read each household's own value from that property. |
| `plan`, `fixed_plan`, `plan_period`, `plan_scale` | optional. `plan` names a required whole-number household property holding the period's planned goods (for example the one `planned_spending` writes); `fixed_plan` (required with `plan`) names a mutable whole-number household property that keeps the plan fixed for the period; `plan_period` is the unit or period of the calendar it covers and is required with `plan`; `plan_scale` (1 or more, 1 if absent) is the plan's sub-units per unit of the good resource (65536 times `plan_unit` when the plan comes from `planned_spending`). |

The household type needs these properties, all whole numbers from 0:

| Property | Meaning |
|---|---|
| `need` | what each one eats a day; you set it |
| `hours` | what each one works a day; you set it |
| `wanted`, `urgent`, `unmet` | set by the module each day, so they must be mutable and have no maximum |

`unmet` is the one to watch: it is how much food each one went without today.

With `plan`, `wanted` is the day's share of the period's plan, split over the period's ticks by cumulative rounding with one random draw per household per period (stream `plan`), so a plan of 43 over 21 ticks gives 2 or 3 a tick. What a household holds is not subtracted and `need` does not cap it. `urgent` is the need it lacks, at most `wanted`. It eats everything it holds, and `unmet` is the need not eaten. `reserve` must be 0. The plan is copied into `fixed_plan` on the period's first tick and `fixed_plan` is what is split, so a change to `plan` waits for the next period. Run `planned_spending` with the same period and `at: start`; with `at: end` the plan uses money one tick earlier, and the first period splits the starting value of `fixed_plan` (nothing if 0). A household created mid-period wants from its `fixed_plan`'s starting value, so nothing if 0. The plan is not neutral to the size of the good unit: the share of money spent is z^(alpha-1) with z in goods (docking protocol A11).

The phases must include `consumption`, as in the island example.

### `random_need` (version 1, category Behavior)

Like `subsistence`, but each household's need changes at random. Each day, each household's `need_today` is its `need` plus or minus a uniform whole-number draw of up to `variation`, and never below 0. It then works and eats as `subsistence` does, using `need_today`. With `variation` 0 it matches `subsistence` exactly.

The floor at 0 has a cost when `variation` is larger than `need`: the days that would fall below 0 count as 0, but the high days stay, so average need rises above `need`. With need 1 and variation 3, a day's need is 0, 0, 0, 1, 2, 3 or 4, averaging about 1.43, not 1. The typical day (the median) is still `need`. Keep `variation` at or below `need` if average demand must stay at `need`.

| Setting | Meaning |
|---|---|
| `household` | the type that works and eats |
| `labour`, `good` | the resources they supply and eat |
| `reserve` | as in `subsistence`; 0 by default. May be `{"String": "<property>"}`, reading each household's own value. The property must be a required whole number of 0 or more. |
| `variation` | how far a day's need can move either way. May be `{"String": "<property>"}`, reading each household's own value. The property must be a required whole number of 0 or more. |

It takes the same `plan`, `fixed_plan`, `plan_period` and `plan_scale` options as `subsistence`, with the same rule and unit note: with a plan the day's need still varies, but `wanted` is the plan's share.

The household type needs the properties `subsistence` needs, plus `need_today`, a mutable whole number from 0 with no maximum, which the module sets each day.

It conflicts with `subsistence`: list one or the other, not both.

The phases must include `consumption`, as in the island example.

### `recipe` (version 1, category Production)

Producers turn labour into a good, in whole batches.

| Setting | Meaning |
|---|---|
| `producer` | the type that produces |
| `labour`, `good` | the resources it uses and makes |
| `labour_per_batch`, `good_per_batch` | how much labour makes how much of the good, both from 1 |

The labour must be transformable.

### `materials_recipe` (version 1, category Production)

Producers turn labour and a material into a good, in whole batches. Each day a producer makes as many batches as its labour and its material both allow. Leftover labour and material stay with it. The material comes from starting stocks, since nothing moves it between producers yet.

| Setting | Meaning |
|---|---|
| `producer` | the type that produces |
| `labour`, `material`, `good` | the resources it uses and makes; all three must be different |
| `labour_per_batch`, `material_per_batch`, `good_per_batch` | how much of each makes how much good, all from 1 |

The labour and the material must be transformable. Like `recipe`, it provides `production`, so `business` and the allocation modules work with it. Use it in place of `recipe`.

### `administrative_allocation` (version 2, category Allocation)

Households give all their labour to the producers, and get what they want in return. If there isn't enough, urgent needs come first and chance settles the rest.

| Setting | Meaning |
|---|---|
| `household`, `producer` | the two types |
| `labour`, `good` | the two resources, both transferable |

List it after `subsistence`.

### `posted_prices` (version 1, category Allocation)

Producers pay for labour, and households pay for the good. Use it instead of `administrative_allocation` or `adjusting_prices`; it can't be listed with either.

| Setting | Meaning |
|---|---|
| `household`, `producer` | the two types |
| `labour`, `good` | the two resources, both transferable |
| `money` | the name of the money property, which both types need |
| `wage`, `price` | money for each unit of labour and of the good, from 1 |
| `hiring` | optional: the name of a producer property, a whole number from 0. When set, a producer demands at most that many hours of labour, besides what it can afford. Unset by default, so nothing changes. |

The money property must be a mutable whole number from 0, with no maximum. Give producers some to start with, or they can't hire anyone.

List it after `subsistence` and after `fixed_money` or `issued_money`, whichever you use.

### `adjusting_prices` (version 1, category Allocation)

Like `posted_prices`, but each seller has its own price, and the prices change. Buyers go to the cheapest sellers first.

After each market, each seller moves its own price for the next day:

- a seller that sold everything it offered raises its price by one step;
- a seller that kept some of it lowers its price by one step, but never below 1;
- a seller with nothing to offer keeps its price.

| Setting | Meaning |
|---|---|
| `household`, `producer` | the two types |
| `labour`, `good` | the two resources, both transferable |
| `money` | the name of the money property, which both types need |
| `wage_change`, `price_change` | from 0 to 100: the percentage of one step. A step is the price times this percentage over 100, rounded down, plus 1 with a chance equal to the fraction left over (so on average it is exact, even where the step is below 1: then it is 0 or 1). 0 means prices never change. Each may be `{"String": "<property>"}` to read each agent's own value: `wage_change` from the household, `price_change` from the producer. The property must be a required whole number with bounds within 0 to 100. |
| `hiring` | optional: the name of a producer property, a whole number from 0. When set, a producer demands at most that many hours of labour, besides what it can afford. Unset by default, so nothing changes. |

The household type needs a `wage` property, and the producer type needs a `price` property. Each must be a required, mutable whole number with a minimum of 1 and no maximum. You set their starting values in `initial`. The money property can't be called `wage` or `price`.

Count money in small units, such as cents. At 5%, a price of 2 still moves by 1, which is half of it. At 200, a 5% step is 10.

Use it instead of `posted_prices` or `administrative_allocation`; it can't be listed with either.

List it after `subsistence` and after `fixed_money` or `issued_money`, whichever you use.

**A village can stop for good.** A producer spends all it can on labour, whatever it sells. If wages outrun sales, its money can reach 0, and then nobody is hired again. This is an outcome, not an error.

Here is `money_village()` with `adjusting_prices` in place of `posted_prices`. Households start at a wage of 75, the bakery at a price of 150, and the bakery has 6000 money. Each market changes prices by 5%:

```rust
use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::{Model, ModuleUse};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Take money_village() and replace posted_prices with adjusting_prices.
    let mut manifest = money_village();
    let market = manifest
        .modules
        .iter()
        .position(|module| module.id == "posted_prices")
        .expect("the village has a market");
    let text = |value: &str| Value::String(value.to_string());
    manifest.modules[market] = ModuleUse {
        id: "adjusting_prices".to_string(),
        version: 1,
        parameters: vec![
            ("household".to_string(), text("household")),
            ("producer".to_string(), text("bakery")),
            ("labour".to_string(), text("labour")),
            ("good".to_string(), text("bread")),
            ("money".to_string(), text("money")),
            ("wage_change".to_string(), Value::Integer(5)),
            ("price_change".to_string(), Value::Integer(5)),
        ],
    };

    // 2. Add the wage and the price to the entity types, and their starting values.
    let seller = |name: &str| Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min: Some(1), max: None },
        optional: false,
        default: Value::Integer(1).into(),
        unit: None,
        mutable: true,
    };
    for entity_type in &mut manifest.entity_types {
        match entity_type.name.as_str() {
            "household" => entity_type.properties.push(seller("wage")),
            "bakery" => entity_type.properties.push(seller("price")),
            _ => {}
        }
    }
    for group in &mut manifest.initial {
        match group.entity_type.as_str() {
            "household" => group.values.push(("wage".to_string(), Value::Integer(75).into())),
            "bakery" => {
                group.values.push(("price".to_string(), Value::Integer(150).into()));
                for (name, value) in &mut group.values {
                    if name == "money" {
                        *value = Value::Integer(6000).into();
                    }
                }
            }
            _ => {}
        }
    }

    // 3. Start it and run ten days, printing the bread price each day.
#   let expected = [143, 136, 129, 122, 116, 110, 116, 122, 128, 135];
    let mut model = Model::start(manifest, &catalogue())?;
    for _ in 0..10 {
        let day = model.step()?;
        let world = model.world();
        for id in world.entity_ids() {
            if world.type_name(id)? == "bakery" {
                let Value::Integer(price) = world.property(id, "price")? else {
                    panic!("price is a whole number");
                };
                println!("day {day}: bread costs {price}");
#               assert_eq!(price, expected[day as usize - 1]);
            }
#           if day == 1 && world.type_name(id)? == "household" {
#               assert!([Value::Integer(78), Value::Integer(79)].contains(&world.property(id, "wage")?));
#           }
        }
    }
    Ok(())
}
```

Save it as `crates/mechanisms/examples/adjusting_prices.rs` and run `cargo run -p econlab-mechanisms --example adjusting_prices`. It prints one line a day:

```text
day 1: bread costs 143
day 2: bread costs 136
day 3: bread costs 129
day 4: bread costs 122
day 5: bread costs 116
day 6: bread costs 110
day 7: bread costs 116
day 8: bread costs 122
day 9: bread costs 128
day 10: bread costs 135
```

On day 1 every household sold all its hours, so every wage rose from 75 by 3.75 on average: some to 78, most to 79, as a step with a fraction is rounded up or down at random. The bakery kept 10 of its 40 loaves, so its price fell from 150 by about 7.5 (here to 143). Over a year both drift down towards 1, because these people want less bread than they can make.

### `planned_shopping` (version 1, category Allocation)

Each household buys a share of its period's plan each day, from the sellers it has links to. It reads each seller's `price` and never changes it. It moves no labour, so it works beside `employment`.

| Setting | Meaning |
|---|---|
| `household`, `producer` | the two types |
| `good`, `money`, `link` | the good resource, the money property, and the link type between a household and a seller |
| `plan`, `plan_period` | the household property holding the period's planned goods, and the period's unit, such as `month` |
| `plan_scale` | the plan's sub-units per unit of the good resource, 1 if absent. With a plan from `planned_spending` it is 65536 × `plan_unit` / k when the good resource counts 1/k of a good: 65536 for milli-goods with `plan_unit` = 1000 |
| `known` | how many sellers each household keeps links to; required, may be per agent |
| `visits` | the most sellers a household visits each day |
| `eat` | `true`: households eat what they buy each day, as `consume` events |

Its search options (`price_search_ppm`, `switch_percent`, `quantity_search_ppm`, `search_weight`, `search_period`, `shortfall`, `shortfall_sum`, `requested`, `replacement`, `uniform_replacement`, `fallbacks`, `stop_percent`) are optional, as in `adjusting_prices`. Without `price_search_ppm` and `quantity_search_ppm` a household only tops up its links; it never switches seller by itself.

For demand and consumption, use `planned_spending` (planning, `at` = start, every month) to write `plan`, then `planned_shopping` with `visits`, `plan_period` = month, `plan_scale` = 65536 (milli-goods, `plan_unit` = 1000) and `eat` = true. Do not add `random_need` or `subsistence`, so no `need`, `need_today`, `wanted`, `urgent`, `unmet` or `hours` for demand, and no consumption phase. Unmet demand is the plan / `plan_scale` minus what was consumed, divided exactly: the daily shares round at random, so one month may be one unit off while the average is exact.

Its search is its own process in the planning phase, so the order of modules within planning matters: a later planning module sees the links it set. Trade is in the allocation phase.

Use it instead of `adjusting_prices`, `posted_prices` or `administrative_allocation`; it can't be listed with any of them.

### `fixed_money` (version 1, category Finance)

Stops the simulation if money is ever made or lost. Use it when nobody creates or destroys money. It can't be listed together with `issued_money`.

| Setting | Meaning |
|---|---|
| `property` | the name of the money property |

### `issued_money` (version 1, categories Finance and Institutions)

An institution, such as a central bank, creates new money or takes it away once each period, and keeps the totals. It replaces `fixed_money`: they can't both be listed.

| Setting | Meaning |
|---|---|
| `property` | the name of the money property |
| `issuer` | the type of the institution, such as `central_bank`. A comma-separated list is also allowed, such as `central_bank,bank`. List the state issuer first: the money the world starts with is recorded there. |
| `holder` | the type that receives new money, and gives it up when money is taken |
| `amount` | a whole number: the money to create each period, or to take away if negative |
| `every` | the period: the calendar's unit, such as `day`, or one of its periods |
| `at` | optional: `start` for the first tick of each period, `end` for the last. Left out, or null, it is `end`. A period of one tick ignores it. |

The issuer type needs these two properties. Both must be required, mutable whole numbers from 0 with no maximum, and start at 0:

| Property | Meaning |
|---|---|
| `issued` | all the money created so far, counting the money the world starts with |
| `destroyed` | all the money taken away so far |

Each issuer type must have exactly one active entity. The holder type needs the money property.

Everyone's money always equals the sum of `issued` minus `destroyed` over all the issuers. An entity of an issuer type that is created after the start creates no money. Nothing else can change the money: if anything tries, the simulation stops.

New money is shared out equally between the active holders, and chance decides who gets the odd unit. Money taken away comes from the holders in proportion to what each holds, so nobody goes below 0. If there is nothing left to take, nothing happens.

Here is `money_village()` with a central bank that creates 10 money a day for the households:

```rust
use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::{Category, EntityGroup, Model, ModuleUse};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Take money_village() and add a central bank.
    let mut manifest = money_village();
    manifest.entity_types.push(EntityType {
        name: "central_bank".to_string(),
        version: 1,
        properties: ["issued", "destroyed"]
            .into_iter()
            .map(|name| Property {
                name: name.to_string(),
                value_type: ValueType::Integer { min: Some(0), max: None },
                optional: false,
                default: Value::Integer(0).into(),
                unit: None,
                mutable: true,
            })
            .collect(),
    });
    manifest.initial.push(EntityGroup {
        entity_type: "central_bank".to_string(),
        count: 1,
        values: vec![],
        stocks: vec![],
    });
    manifest.absent.retain(|category| *category != Category::Institutions);

    // 2. Replace fixed_money, which is module 1, with issued_money.
    manifest.modules[1] = ModuleUse {
        id: "issued_money".to_string(),
        version: 1,
        parameters: vec![
            ("property".to_string(), Value::String("money".to_string())),
            ("issuer".to_string(), Value::String("central_bank".to_string())),
            ("holder".to_string(), Value::String("household".to_string())),
            ("amount".to_string(), Value::Integer(10)),
            ("every".to_string(), Value::String("day".to_string())),
        ],
    };

    // 3. Run ten days.
    let mut model = Model::start(manifest, &catalogue())?;
    let mut day = 0;
    for _ in 0..10 {
        day = model.step()?;
    }

    // 4. Print each household's money.
    let world = model.world();
    for id in world.entity_ids() {
        if world.type_name(id)? == "household" {
            let Value::Integer(money) = world.property(id, "money")? else {
                panic!("money is a whole number");
            };
            println!("day {day}: a household has {money} money");
#           assert_eq!(money, 10);
        }
    }
    Ok(())
}
```

Save it as `crates/mechanisms/examples/issued_money.rs` and run `cargo run -p econlab-mechanisms --example issued_money`. It prints one line for each of the ten households:

```text
day 10: a household has 10 money
```

Each household gets 1 a day, so after ten days each has 10. The bakery keeps its 60.

### `bank` (version 1, category Finance)

A bank lends to firms that are short of the money they need. A loan creates a deposit at the bank, and a repayment destroys one. Each period the bank takes its interest and instalments from the deposits. Only firms borrow. Deposits earn no interest, and there is no reserve requirement. The bank's capital is its equity. It must stay above a share of its loans, and it pays out only what is above its floor.

It replaces `fixed_money`: they can't both be listed. It also needs `issued_money` and `accounting`.

**Lending.** At each lending tick, a borrower that holds less money than it wants asks for the difference. What it wants is its whole-number `wants` property times `per`. The bank serves the requests in a random order, drawn from the stream `lend`. It lends to each until its capital limit is reached, so the last firm may get part of its request. A firm that is behind on payments gets nothing. Each borrower has one revolving claim. A new draw adds to its `principal`. When `principal` and `arrears` both reach 0, the claim ends, and the next draw starts a new one.

**Interest.** Interest is exact and accrues lazily. Each period, the interest is `floor((principal × rate_bp × ticks + remainder) / (10,000 × year))`. The part left over is carried in `remainder`, so no money is lost to rounding over a year. Before a draw changes `principal`, the interest owed so far is carried into `remainder`.

**Repayment.** At each servicing period, the borrower owes its arrears, its interest, and an instalment. The instalment is `repay_bp` of `principal`, rounded up. The bank takes what the borrower can pay, from its deposit, in this order: arrears, then interest, then principal. Interest not paid becomes arrears. Arrears bear no interest. Each payment destroys money.

**Capital and dividends.** At install, the owner pays `capital` into the bank. The bank's equity is then `capital`. The bank must keep equity of at least `capital_bp` of its loans. After servicing, at each servicing period, the bank pays out any equity above the higher of `minimum_capital` and `capital_bp` of its loans. The dividend goes to the owner, if the owner is active. If it is not, nothing is paid.

| Setting | Meaning |
|---|---|
| `money` | the money property |
| `bank` | the type of the bank. It holds `issued` and `destroyed`, as in `issued_money`, and an `owner` reference to a household. It holds no `money`. |
| `claim` | the type of the claim. See below. |
| `borrower` | the type that borrows, such as `firm` |
| `wants` | a whole-number property of the borrower that says how many units of `per` it wants, such as `hiring` |
| `asked` | optional. A whole-number property of the borrower (mutable, 0 or more, no maximum) where the bank writes each active borrower's request, its `wants` times `per` less its money, or 0 if it is not short. It is written every lending tick before any limit applies, also when the bank has no room, in an `ask` event (only when a value changes). Without it no `ask` event runs. |
| `per` | money wanted for each unit of `wants`, a whole number, 0 or more. In a `business` model, set it to `keep_per_hour`. |
| `year` | the length of a year in ticks, 1 or more, such as 360. No default. |
| `rate_bp` | the interest rate per year, in basis points (100 bp is 1%), 0 or more. No default. |
| `capital_bp` | the capital requirement: the equity the bank must hold, in basis points of its loans, from 1 to 10,000. 800 is 8%. No default. |
| `minimum_capital` | the floor the bank keeps before it pays a dividend, in money, 0 or more. No default. |
| `repay_bp` | the share of `principal` repaid each servicing period, in basis points, from 0 to 10,000. 2,500 is 25%. No default. |
| `capital` | the money the owner pays in at install, 0 or more. It must not be more than the owner holds. No default. |
| `every` | the servicing period: a unit or period of the calendar, as in other modules. Servicing and the dividend run once each period. |
| `at` | optional: `start` or `end`, the tick of each period. Null means `end`. |
| `lend_phase` | the phase in which lending happens |
| `service_phase` | the phase in which servicing and the dividend happen |

The claim type needs seven properties. `creditor` and `debtor` are references. `principal`, `rate_bp`, `accrued_since`, `remainder` and `arrears` are whole numbers. `accrued_since` is a tick. With collateral, it also needs `pledged`, a whole number.

**Setup.** Put the world together like this:

- Give the bank type the `issued` and `destroyed` properties, and an `owner` reference. It must have no `money` property. Create exactly one active bank.
- Give the claim type its seven properties.
- In `issued_money`, set `issuer` to the state issuer's type followed by the bank type, such as `central_bank,bank`. The state issuer must come first.
- List `bank` in the manifest after `issued_money`.
- In `accounting`, set `claim` to the claim type, set `issuer` to the same list of types, and set `bank` to the bank type.

**Ordering.** Servicing runs in the same phase as `business` and `payout`, and must come before them. So list `bank` before `business` and `payout`. In a `business` model, set `per` to `keep_per_hour`. Otherwise a firm that borrows more than it keeps pays the excess straight to its owner the same day.

**Defaults.** No deposit interest. No reserve requirement. Only the borrower type borrows.

**Limits.** If an indebted borrower ends, the run stops with an error unless `business` has `claim` set, which settles such debts. Without `claim`, a borrower that ends with pledged units stops the run in the same way.

**Collateral.** Optional. Set `collateral` to a storable resource, such as `capital`, and the bank lends against the units of it a borrower holds. Set these too:

| Setting | Meaning |
|---|---|
| `collateral` | the resource pledged. Default null: no collateral, and the module works as above. |
| `ltv_bp` | the loan-to-value limit, in basis points, from 1 to 10,000. 5,000 is 50%. No default. |
| `labour_per_capital` | the labour per unit of capital that values a unit, 1 or more. No default. |
| `worker` | the worker type, such as `worker` |
| `wage` | the wage property of the worker type, such as `wage_ask` |

A unit is worth `labour_per_capital` times the lowest `wage` asked by any active worker, whether or not it holds labour. With no active worker it is worth 0, and nothing is lent against collateral. A borrower may hold a loan up to its units times that value times `ltv_bp` / 10,000, rounded down. At each draw the bank pledges just enough units to secure the principal, rounded up, and records them as `pledged` on the claim. Neither repayment nor a rise in value releases them; the lien ends with the claim. A debtor cannot transfer away units that would leave it holding fewer than its pledged units, but it may wear or transform them, so after wear `pledged` can exceed the units held. If the value falls, the bank stops new lending and asks nothing back.

Ticket 110 will decide how pledged units are sold at resolution.

### `fiscal` (version 1, category Institutions)

A state collects a tax on what agents hold and pays transfers, such as a basic income or a pension, once each period. Use it with `fixed_money`: the tax and the transfers only move money, so the total never changes. The state can't borrow, so it pays out only what it has collected or already holds.

| Setting | Meaning |
|---|---|
| `state` | the type of the state, with exactly one active entity |
| `money` | the name of the money property |
| `taxed` | the type that pays the tax |
| `tax` | basis points (hundredths of a percent) of the base paid each period, 0 to 10,000. Default 0. |
| `exempt` | a whole number from 0: the part of each holding that is not taxed. Default 0. |
| `paid` | the type that receives transfers |
| `eligible` | optional: a property of `paid`, a required whole number. Only agents whose value is at most `eligible_at_most` are paid. Left out, or null, everyone is paid. |
| `eligible_at_most` | a whole number. Default 0. With `eligible` set to `hours`, 0 pays only households with no worker. |
| `reserve` | a whole number from 0: money the state keeps. Default 0. |
| `at_most` | optional: the most each eligible agent receives in a period. Left out, or null, there is no cap; 0 turns transfers off. |
| `every` | the period: the calendar's unit, such as `day`, or one of its periods |
| `at` | optional: `start` for the first tick of each period, `end` for the last. Left out, or null, it is `end`. A period of one tick ignores it. |
| `announced` | the tick the policy is announced. Default 1. Agents do not read announcements yet. |
| `effective` | optional: the first tick the policy acts. Left out, or null, it is `announced`. Earlier than `announced` is refused. |

The state, `taxed` and `paid` types need the money property, a required, mutable whole number from 0 with no maximum.

Each period the tax comes first, then the transfers, so the money collected is paid out in the same period.

- **Tax.** An agent's base is what it holds above `exempt`, or 0. The state takes `tax` basis points of all the bases together, rounded down, and each agent pays its share in proportion to its base. Chance decides who pays the odd unit, so each pays its exact share on average and never more than its base. With bases of 150 and 50 and `tax` 100, the state takes 2: the first pays 1 or 2, the second the rest.
- **Transfers.** The state pays what it holds above `reserve`, but no more than `at_most` for each eligible agent. The money is shared equally among the active, eligible agents of the `paid` type, and chance decides who gets the odd unit. If nobody is eligible, or there is nothing to pay, nothing happens.
- **Nothing before `effective`.** Before that tick the state neither taxes nor pays.

There must be exactly one active entity of the `state` type. A missing type or property, an `eligible` property that is not a required whole number, and an `at` that is not `start`, `end` or null are refused.

Here is `money_village()` with a state that takes 10% of the bakery's money each day and keeps it:

```rust
use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::{Category, EntityGroup, Model, ModuleUse};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Take money_village() and add a state that holds money, starting at 0.
    let mut manifest = money_village();
    manifest.entity_types.push(EntityType {
        name: "state".to_string(),
        version: 1,
        properties: vec![Property {
            name: "money".to_string(),
            value_type: ValueType::Integer { min: Some(0), max: None },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        }],
    });
    manifest.initial.push(EntityGroup {
        entity_type: "state".to_string(),
        count: 1,
        values: vec![],
        stocks: vec![],
    });
    manifest.absent.retain(|category| *category != Category::Institutions);

    // 2. Add fiscal: 1000 basis points on the bakery each day, with transfers off.
    manifest.modules.push(ModuleUse {
        id: "fiscal".to_string(),
        version: 1,
        parameters: vec![
            ("state".to_string(), Value::String("state".to_string())),
            ("money".to_string(), Value::String("money".to_string())),
            ("taxed".to_string(), Value::String("bakery".to_string())),
            ("tax".to_string(), Value::Integer(1000)),
            ("paid".to_string(), Value::String("household".to_string())),
            ("at_most".to_string(), Value::Integer(0)),
            ("every".to_string(), Value::String("day".to_string())),
        ],
    });

    // 3. Run ten days.
    let mut model = Model::start(manifest, &catalogue())?;
    for _ in 0..10 {
        model.step()?;
    }

    // 4. Print what the state has collected.
    let world = model.world();
    for id in world.entity_ids() {
        if world.type_name(id)? == "state" {
            let Value::Integer(money) = world.property(id, "money")? else {
                panic!("money is a whole number");
            };
            println!("the state has collected {money} money");
#           assert_eq!(money, 34);
        }
    }
    Ok(())
}
```

Save it as `crates/mechanisms/examples/fiscal.rs` and run `cargo run -p econlab-mechanisms --example fiscal`. It prints one line:

```text
the state has collected 34 money
```

There is one bakery, so chance plays no part: each day the state takes a tenth of the bakery's money, rounded down, and 34 is the total over ten days. To pay it back out as a basic income, leave out `at_most`: the state then shares what it holds equally among the households each day.

### `population` (version 1, category Demographics)

People are born, grow up, leave home, grow old and die. Each person lives in a household. The household still works, eats and holds the money and goods; this module sets its `need` and `hours` to the total of its members, so the other modules don't change. It provides and requires nothing, and works with or without money.

| Setting | Meaning |
|---|---|
| `person`, `household`, `ages` | the three types: people, households, and the rows of the age table |
| `recipient` | a type with exactly one active entity, such as the state. It inherits when there are no heirs. |
| `good` | the resource that households store, which must be transferable |
| `money` | the name of the money property; none by default |
| `year` | the calendar's unit or period that is one year |
| `every` | the unit or period after which the module runs. `year` must be a whole number of these. |
| `at` | optional: `start` for the first tick of each `every`, `end` for the last. Left out, or null, it is `end`. A period of one tick ignores it. |
| `adult_age` | in years, from 1 |

The age table has one entity of the `ages` type for each row:

| `from` | `births` | `deaths` | `need` | `hours` |
|---|---|---|---|---|
| 0 | 0 | 200 | 2 | 0 |
| 20 | 5000 | 300 | 3 | 8 |
| 65 | 0 | 6000 | 2 | 0 |

A person uses the row with the highest `from` that is not above their age in years. `births` and `deaths` are chances per 100,000 a year, up to 100,000. One row must start from 0, and no two rows may start from the same age. All five are required whole numbers with a minimum of 0, and `births` and `deaths` need a maximum of at most 100,000.

The types need these properties:

| Type | Properties |
|---|---|
| `person` | `born`: required, immutable, the tick of birth, 0 or below for people alive at the start. `home` and `parent`: optional, mutable references. |
| `household` | `need` and `hours`: required, mutable whole numbers with a minimum of 0 and no maximum. If `money` is set, the household and the recipient types also need it, in the same form. |

People who start without a `home` are placed in the active households in turn. Each active household needs a living member, and nobody may start with `born` above 0. Every active person's `home` must be an active household. `born` has no maximum, since newborns take the current tick.

The module runs on the last tick of each `every`, or the first if `at` is `start`. Each run, in this order:

1. Adults who weren't adults at the last run, and whose household has another adult, found a household of their own. It starts with the type's default values, so a world with `adjusting_prices` should give `wage` a sensible default. It also takes the type's default money, so give `money` a default of 0. With `fixed_money` or `issued_money`, any other default stops the simulation. With `at` = `start` the first run is on tick 1 and counts from one `every` before it, so someone who came of age in that time leaves on tick 1.
2. People die by chance.
3. People give birth by chance. A newborn faces these chances from the next run.
4. Each household's `need` and `hours` are set again.

However often it runs, the chance of dying in a year is the row's `deaths`, and the expected births in a year are its `births`.

When someone dies and no adult is left in the household, it closes. Children left there move to the home of the dead person's oldest grown child, or to another household chosen by chance; if there is no other household, they stay and it stays open. If a household closes while one of its members is inactive, that member moves with the children left there (and stays if they stay). Inactive people don't inherit.

Money and goods are shared equally, with chance deciding the odd unit, between the first of these groups with anyone living: the dead person's children and those who just moved, then the dead person's siblings (people with the same `parent`), then their parent. With none, the recipient gets them. If the household still has an adult, it keeps what it has.

Some limits: each child has one parent. A birth rate taken from figures for women must be halved for this reason. People alive at the start have no known parent. Households may store only `good`; if a closing household holds another resource, the simulation stops with an error. When two adults of one household die in the same run, the later one in identifier order leaves the estate, so the first one's children may get nothing. Hunger kills nobody, and prices don't change births. Ended people and households stay in the world, so very long runs slow down. Ages move only at a run, so `need` and `hours` change at most once per `every`.

Here is `village()` with 20 people, two in each household, run for five years. Births are at 20% a year, so the number of people grows:

```rust
use econlab_kernel::{EntityType, Period, Property, Status, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Model, ModuleUse};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut manifest = village();
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));

    // 1. A year of 360 days, and a month of 30. Households now get their need and hours from
    // the module, so they must be mutable.
    for (name, ticks) in [("month", 30), ("year", 360)] {
        manifest.calendar.periods.push(Period { name: name.to_string(), ticks });
    }
    for property in &mut manifest.entity_types[0].properties {
        property.mutable = true;
    }

    // 2. The three new types: the age table, the people and the state, which inherits.
    let count = |name: &str, max: Option<i64>| Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min: Some(0), max },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: false,
    };
    let reference = |name: &str| Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    };
    let born = Property {
        value_type: ValueType::Integer { min: None, max: None },
        ..count("born", None)
    };
    let kind = |name: &str, properties| EntityType {
        name: name.to_string(),
        version: 1,
        properties,
    };
    manifest.entity_types.push(kind(
        "ages",
        vec![
            count("from", None),
            count("births", Some(100_000)),
            count("deaths", Some(100_000)),
            count("need", None),
            count("hours", None),
        ],
    ));
    manifest.entity_types.push(kind("person", vec![born, reference("home"), reference("parent")]));
    manifest.entity_types.push(kind("state", vec![]));

    // 3. The age table, one state, and 20 adults aged 25, placed two to a household.
    for row in [(0, 0, 200, 2, 0), (20, 20_000, 300, 3, 8), (65, 0, 6_000, 2, 0)] {
        manifest.initial.push(EntityGroup {
            entity_type: "ages".to_string(),
            count: 1,
            values: vec![
                whole("from", row.0),
                whole("births", row.1),
                whole("deaths", row.2),
                whole("need", row.3),
                whole("hours", row.4),
            ]
            .into_iter()
            .map(|(name, value)| (name, value.into()))
            .collect(),
            stocks: vec![],
        });
    }
    for (entity_type, count, values) in
        [("state", 1, vec![]), ("person", 20, vec![whole("born", -9000)])]
    {
        manifest.initial.push(EntityGroup {
            entity_type: entity_type.to_string(),
            count,
            values: values.into_iter().map(|(name, value)| (name, value.into())).collect(),
            stocks: vec![],
        });
    }

    // 4. List the module, once a month.
    manifest.absent.retain(|category| *category != Category::Demographics);
    manifest.modules.push(ModuleUse {
        id: "population".to_string(),
        version: 1,
        parameters: vec![
            text("person", "person"),
            text("household", "household"),
            text("ages", "ages"),
            text("recipient", "state"),
            text("good", "bread"),
            text("year", "year"),
            text("every", "month"),
            whole("adult_age", 20),
        ],
    });

    // 5. Run five years and count the people alive.
    let mut model = Model::start(manifest, &catalogue())?;
    for _ in 0..5 * 360 {
        model.step()?;
    }
    let world = model.world();
    let mut people = 0;
    for id in world.entity_ids() {
        if world.type_name(id)? == "person" && world.status(id)? == Status::Active {
            people += 1;
        }
    }
    println!("after five years: {people} people");
#   assert_eq!(people, 43);
    Ok(())
}
```

Save it as `crates/mechanisms/examples/population.rs` and run `cargo run -p econlab-mechanisms --example population`. It prints:

```text
after five years: 43 people
```

### `business` (version 1, category Ownership)

Producers become businesses. Households found them with their own money. A business that sells well invests in capital and hires more. One that sells badly lets its capital wear out. One that runs out of money closes, and its owner gets what is left. It works beside `recipe` and either price module, and changes their behaviour only through the `hiring` setting.

It requires `money`, `production` and `allocation`, so list it after `recipe`, after `fixed_money` or `issued_money`, and after the market.

| Setting | Meaning |
|---|---|
| `producer`, `owner` | the types: the businesses, and the households that own them |
| `recipient` | a type with exactly one active entity, such as the state. It receives what an owner cannot. |
| `labour`, `good`, `capital` | the resources. `capital` must be storable, transformable and transferable. |
| `money` | the name of the money property |
| `hours_per_capital` | hours of labour one unit of capital employs each day, from 1 |
| `labour_per_capital` | hours of labour that make one unit of capital, from 1 |
| `invest` | from 0 to 100: the percentage of capacity a sold-out business hires above it |
| `wear` | from 0 to 100,000: the chance per 100,000 that a unit of capital wears out at a run |
| `keep_per_hour` | money kept per hour the business will hire tomorrow |
| `close_below` | a business with less money than this at a run closes; from 0 |
| `stake` | money a household pays to found a business, from 1 |
| `claim` | optional: the claim type of `bank`, such as `loan`. Null, or left out, means a closing business settles nothing, as before. With it, a closing business pays its open claims from its money, then writes off what is left. See below. |
| `founding` | from 0 to 100,000: the chance per 100,000 that a household able to pay founds one at a run |
| `every` | the unit or period after which the run happens |
| `at` | optional: `start` for the first tick of each `every`, `end` for the last. Left out, or null, it is `end`. A period of one tick ignores it. Only the run moves: the daily plan and build stay daily. |

The types need these properties:

| Type | Properties |
|---|---|
| `producer` | `owner`: an optional, mutable reference. `hiring`: a required, mutable whole number from 0, with no maximum. `money`: as in `fixed_money`, and with a default of 0. |
| `owner` | `money`, as in `fixed_money` |
| `recipient` | `money`, as in `fixed_money` |

Each day, two things happen. The `hiring` cap is set in the policy phase, and hours above capacity become capital after the labour market:

1. **Plan.** Capacity is the capital held times `hours_per_capital`. A business with no unsold goods has sold out, so it hires `invest`% of its capacity, rounded down but at least `labour_per_capital`, to build capital. Any other business hires only up to its capacity.
2. **Build.** Labour held above capacity becomes capital, in whole units of `labour_per_capital`, in one transformation. The rest is left for `recipe`.

Capital is made only from labour, so it is never created from nothing. A business with no capital and no labour does nothing. A plan or build with nothing to change makes no event.

Each run, on the last tick of each `every` (the first if `at` is `start`), in the settlement phase:

1. **Wear.** Each unit of capital is drawn once, in order: it wears out if its draw, from 0 to 99,999, is below `wear`. No draws happen when `wear` is 0 or 100,000.
2. **Close.** A business with less money than `close_below` closes. Its money, its good and its labour go to the owner. Its capital goes to the recipient, so a household holding capital can still be closed by `population`. Then the business ends and holds nothing. With `claim` set, the claims come first (see below), and if anything is written off the owner gets no money, good or labour: they go to the recipient.
3. **Pay.** Money above `keep_per_hour` times tomorrow's hiring goes to the owner.
4. **Found.** Each household with at least `stake` money founds a business by chance, `founding` in 100,000. The business starts with its type's default values and `owner` set to the household, and `stake` moves from the household to it.

The owner is the business's `owner` if that is an active household. Otherwise everything goes to the recipient. Each wear, close, payment and founding is one transaction, with the business or the founding household as its source. Their event kinds are `wear`, `close`, `pay` and `found`.

**Claims.** With `claim` set, a closing business pays each open claim on it from its money, arrears first, then principal. Each payment is destroyed, since the creditor is an issuer. What is not paid is written off: the claim ends and the creditor's equity falls, with no money destroyed. Interest accrued since the last servicing is forgiven, remainder included, so a business that closes the day before servicing escapes up to one period's interest. With `liquidation` set, a sale's proceeds go to the closing business so it can pay, and each sale lowers the claim's `pledged` to the units still held. Payments and write-offs are the events `resolve` and `write_off`, declared only with `claim` set. A closing business whose open claims have more than one creditor stops the run, naming the claims.

Installing the module refuses the world, with the reason, if:

- a type, property, resource or period is missing or has the wrong form, or two of the types or resources named are the same;
- a producer's `money` default is not 0, since a founding would otherwise create money;
- `capital` is not storable, transformable and transferable;
- there is not exactly one active entity of the `recipient` type.

Some advice for a world author:

- `hours_per_capital` should be a multiple of `recipe`'s `labour_per_batch`, and what one unit of capital should allow.
- Growth needs labour to spare. Start with capacity below the hours on offer, or no business can grow.
- `stake` should be near what a household typically holds, or nobody founds.
- `keep_per_hour` should be about the wage, and at least 1.
- A business with money at or above `close_below` but less than a day's wages never hires and never closes. Set `close_below` to about the wage times `recipe`'s `labour_per_batch`.
- A new business starts with its type's default values. With `adjusting_prices`, give `price` a sensible default.

Capacity caps hiring, not production. Hours above capacity that do not make a whole unit of capital (fewer than `labour_per_capital`) still go to `recipe`. So a sold-out business can produce somewhat above its capacity, and a new business with no capital can produce with fewer than `labour_per_capital` hours.

`business` sets `hiring`, which only `posted_prices` and `adjusting_prices` read, through their `hiring` setting. With `administrative_allocation` the cap has no effect, so a business does not grow or shrink by its sales.

Known limits:

- A business can spend more on wages than it earns. It then runs out of money and closes. That is an outcome, not an error.
- A business decides once a day, from its unsold goods only.
- Wear is the only cause of shrinking capital.
- Most new businesses close soon, since a new one spends its stake on building capital.
- Profits go to the owner, so one household can end up holding much of the money.
- Money paid to the recipient leaves circulation, since nothing spends it yet.
- `population` does not pass businesses to heirs. A business whose owner's household has closed pays the recipient.
- The cost of a run grows with the capital held.

Here is `money_village()` with `adjusting_prices`, as above, where each household eats 4 loaves a day and the bakery starts with 6000 money. Without `business` the bakery stalls and produces on no day in the last 30 days of five years. With `business`, the bakery starts with 10 capital, its first household as owner, and a state to receive what is left. It is producing again:

```rust
use econlab_kernel::{EntityId, EntityType, Property, Resource, ResourceNature, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::{Category, EntityGroup, Manifest, Model, ModuleUse};

/// Runs five years and counts the days producing in the last 30.
fn days_producing_in_last_30(manifest: Manifest) -> Result<usize, Box<dyn std::error::Error>> {
    let mut model = Model::start(manifest, &catalogue())?;
    let mut made = 0;
    for day in 1..=5 * 365 {
        model.step()?;
        let produced = model
            .take_events()
            .iter()
            .filter(|event| event.info.kind == "produce")
            .count();
        if day > 5 * 365 - 30 {
            made += produced;
        }
    }
    Ok(made)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Take money_village() and use adjusting_prices in place of posted_prices. Each household
    // eats 4 loaves a day and starts at a wage of 75. A new bakery's price defaults to 150.
    let mut manifest = money_village();
    let text = |value: &str| Value::String(value.to_string());
    let whole = |value: i64| Value::Integer(value);
    let set = |values: &mut Vec<(String, econlab_model::GroupValue)>, name: &str, value: Value| {
        values.retain(|(known, _)| known != name);
        values.push((name.to_string(), value.into()));
    };
    let market = manifest
        .modules
        .iter()
        .position(|module| module.id == "posted_prices")
        .expect("the village has a market");
    manifest.modules[market] = ModuleUse {
        id: "adjusting_prices".to_string(),
        version: 1,
        parameters: vec![
            ("household".to_string(), text("household")),
            ("producer".to_string(), text("bakery")),
            ("labour".to_string(), text("labour")),
            ("good".to_string(), text("bread")),
            ("money".to_string(), text("money")),
            ("wage_change".to_string(), whole(5)),
            ("price_change".to_string(), whole(5)),
        ],
    };
    let seller = |name: &str, default: i64| Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min: Some(1), max: None },
        optional: false,
        default: Value::Integer(default).into(),
        unit: None,
        mutable: true,
    };
    for entity_type in &mut manifest.entity_types {
        match entity_type.name.as_str() {
            "household" => entity_type.properties.push(seller("wage", 1)),
            "bakery" => entity_type.properties.push(seller("price", 150)),
            _ => {}
        }
    }
    for group in &mut manifest.initial {
        match group.entity_type.as_str() {
            "household" => {
                set(&mut group.values, "need", whole(4));
                set(&mut group.values, "wage", whole(75));
            }
            "bakery" => {
                set(&mut group.values, "money", whole(6000));
                set(&mut group.values, "price", whole(150));
            }
            _ => {}
        }
    }
    manifest.seed = 1;
    let alone = manifest.clone();

    // 2. Add business: the bakery's owner, its hiring cap, capital, and a state to receive
    // what an owner cannot.
    let owner: EntityId = serde_json::from_value(serde_json::json!(0))?;
    let money = manifest
        .entity_types
        .iter()
        .find(|entity_type| entity_type.name == "household")
        .expect("the village has households")
        .properties
        .iter()
        .find(|property| property.name == "money")
        .expect("households have money")
        .clone();
    let market = manifest
        .modules
        .iter_mut()
        .find(|module| module.id == "adjusting_prices")
        .expect("the village has a market");
    market.parameters.push(("hiring".to_string(), text("hiring")));
    for entity_type in &mut manifest.entity_types {
        if entity_type.name == "bakery" {
            entity_type.properties.push(Property {
                name: "owner".to_string(),
                value_type: ValueType::Reference,
                optional: true,
                default: Value::Null.into(),
                unit: None,
                mutable: true,
            });
            entity_type.properties.push(Property {
                name: "hiring".to_string(),
                value_type: ValueType::Integer { min: Some(0), max: None },
                optional: false,
                default: Value::Integer(0).into(),
                unit: None,
                mutable: true,
            });
        }
    }
    manifest.entity_types.push(EntityType {
        name: "state".to_string(),
        version: 1,
        properties: vec![money],
    });
    for group in &mut manifest.initial {
        match group.entity_type.as_str() {
            "bakery" => {
                set(&mut group.values, "owner", Value::Reference(owner));
                group.stocks.push(("capital".to_string(), 10));
            }
            _ => {}
        }
    }
    manifest.initial.push(EntityGroup {
        entity_type: "state".to_string(),
        count: 1,
        values: vec![("money".to_string(), whole(0).into())],
        stocks: vec![],
    });
    manifest.resources.push(Resource {
        name: "capital".to_string(),
        unit: "unit".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    });
    manifest.absent.retain(|category| *category != Category::Ownership);
    let param = |name: &str, value: Value| (name.to_string(), value);
    manifest.modules.push(ModuleUse {
        id: "business".to_string(),
        version: 1,
        parameters: vec![
            param("producer", text("bakery")),
            param("owner", text("household")),
            param("recipient", text("state")),
            param("labour", text("labour")),
            param("good", text("bread")),
            param("capital", text("capital")),
            param("money", text("money")),
            param("hours_per_capital", whole(8)),
            param("labour_per_capital", whole(40)),
            param("invest", whole(25)),
            param("wear", whole(100)),
            param("keep_per_hour", whole(75)),
            param("close_below", whole(1)),
            param("stake", whole(750)),
            param("founding", whole(2_000)),
            param("every", text("day")),
        ],
    });

    // 3. Run both for five years.
    let without = days_producing_in_last_30(alone)?;
    let with = days_producing_in_last_30(manifest)?;
    println!("days producing in the last 30: {without} without business, {with} with it");
    assert_eq!(without, 0);
    assert!(with > 0);
    Ok(())
}
```

Save it as `crates/mechanisms/examples/business.rs` and run `cargo run -p econlab-mechanisms --example business`. It prints one line:

```text
days producing in the last 30: 0 without business, 30 with it
```

### `adaptive_expectations` (version 1, category Information)

Each agent keeps an expectation of a value it observes, and moves it a share of the way towards each new observation. The expectation is kept in hundredths of the observed unit: an observed 150 aims at an expectation of 15000. The `carry` holds the part left over from that division, 0 to 99, so nothing is lost to rounding.

| Setting | Meaning |
|---|---|
| `agent` | the type whose members form expectations |
| `observed` | the property holding what each one observed, in whole units |
| `expected` | the property holding each one's expectation, in hundredths |
| `carry` | the property holding the remainder, 0 to 99 |
| `speed` | from 0 to 100: the percentage of the gap closed at each update. 0 means expectations never move. May be `{"String": "<property>"}` to read each agent's own value. |
| `every` | optional: the period between updates, the calendar's unit or one of its periods. Left out it is `day`. |
| `at` | optional: `start` for the first tick of each period, `end` for the last. Left out, or null, it is `end`. A period of one tick ignores it. With `start` there is no update on tick 1, because no period has finished. |
| `sum` | optional: a property that adds up `observed` over the period. The update then uses the total in place of `observed` and resets it to 0. Null means no sum. |
| `add_phase` | optional: the phase in which the daily add of `observed` to `sum` runs, one of the manifest's phases. Left out it is `information`. With `at` = `start` the update stays in `information`, before that tick's add; with `at` = `end` the update runs in `add_phase` right after that tick's add. Use it when `observed` is written later in the tick (for example in `allocation`), so the period's last day counts in the period. An unknown phase is refused. |

The agent type needs these properties, all required whole numbers from 0 (`sum`, if used, is one more, mutable with no maximum):

| Property | Meaning |
|---|---|
| `observed` | what the agent saw; you or another module set it |
| `expected`, `carry` | set by the module at each update, so they must be mutable and have **no maximum**, even though `carry` always stays within 0 to 99 |

The module runs in the `information` phase (or in `add_phase`, for the add and for an update at `end`), once per `every` period (each tick by default), so it reads `observed` as the previous tick's later phases left it. With `sum` it also logs an `add observation` event each tick, adding `observed` to the sum before the update at `end` and after it at `start`. With `λ` the speed as a share, the expectation follows e_t = e_{t-1} + λ(x_{t-1} − e_{t-1}), where x is the observed value. The phases must include `information`, as the standard phases do.

Only one instance is allowed. Listing it twice is refused with `module adaptive_expectations is listed more than once`.

If the `expected` or `carry` property has a maximum, the world is refused with `module adaptive_expectations failed to install: property carry of type household has a maximum`. Remove the maximum from the property. The module writes these values, and a maximum could be broken in the middle of a run.

Here is `village()` with households that observe 150 and start with no expectation. At a speed of 50%, each household's expectation moves half way to 150 each tick:

```rust
use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, Model, ModuleUse};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Take village() and give households the properties the module uses. Observed is 150.
    let mut manifest = village();
    let property = |name: &str, mutable: bool| Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min: Some(0), max: None },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable,
    };
    for entity_type in &mut manifest.entity_types {
        if entity_type.name == "household" {
            entity_type.properties.extend([
                property("observed", false),
                property("expected", true),
                property("carry", true),
            ]);
        }
    }
    for group in &mut manifest.initial {
        if group.entity_type == "household" {
            group.values.push(("observed".to_string(), Value::Integer(150).into()));
        }
    }

    // 2. Let the module run: information must not be absent, and the module is listed once.
    manifest.absent.retain(|category| *category != Category::Information);
    manifest.modules.push(ModuleUse {
        id: "adaptive_expectations".to_string(),
        version: 1,
        parameters: vec![
            ("agent".to_string(), Value::String("household".to_string())),
            ("observed".to_string(), Value::String("observed".to_string())),
            ("expected".to_string(), Value::String("expected".to_string())),
            ("carry".to_string(), Value::String("carry".to_string())),
            ("speed".to_string(), Value::Integer(50)),
        ],
    });

    // 3. Run two days. Day 1 gives 7500 (0 + 50% of 15000); day 2 gives 11250 (7500 + 50% of 7500).
    let mut model = Model::start(manifest, &catalogue())?;
    model.step()?;
    model.step()?;
    let world = model.world();
    for id in world.living("household") {
        let Value::Integer(expected) = world.property(id, "expected")? else {
            panic!("expected is a whole number");
        };
        println!("after two days a household expects {expected} hundredths");
#       assert_eq!(expected, 11_250);
    }
    Ok(())
}
```

Save it as `crates/mechanisms/examples/adaptive_expectations.rs` and run `cargo run -p econlab-mechanisms --example adaptive_expectations`. It prints one line for each household, all the same:

```text
after two days a household expects 11250 hundredths
```

That is 112.50 against an observed 150.

### `double_auction` (version 1, category Allocation)

Traders buy and sell one unit at a time in a double auction, after Gode and Sunder's zero-intelligence traders. Each tick is one trading period. Sellers get one unit per cost; then traders with units left are drawn at random to submit random orders, until no trade is feasible or the order cap is reached. Each trader uses only its own next limit, in order, and learns nothing.

| Setting | Meaning |
|---|---|
| `buyer`, `seller` | the two types, which must differ |
| `units` | the resource traded; it must be transferable |
| `money` | the money property, which both types need |
| `limits` | the text property holding each trader's limits: whole numbers from 0 separated by single spaces, in trading order (empty text means none). A buyer's values, a seller's costs. Any other text is refused. |
| `surplus` | the property where each trader's realised surplus for the period is written |
| `rule` | `zi_constrained`, `zi_constrained_ignore` or `zi_unconstrained`, see below. Must be given. |
| `lowest`, `highest` | the price bounds, from 0; 1 and 200 by default. `lowest` may not be above `highest`. |
| `cap` | the most orders submitted in a period, from 1; 100,000 by default, with no upper limit. A period that reaches it ends there, with a `cap` event. |

The rules differ in how orders are drawn:

- `zi_constrained`: a buyer bids from `lowest` up to its value, and a seller asks from its cost up to `highest`. No trade is at a loss.
- `zi_constrained_ignore`: orders are drawn over the whole range from `lowest` to `highest`, but a bid above a buyer's value, or an ask below a seller's cost, is ignored. No trade is at a loss.
- `zi_unconstrained`: orders are drawn over the whole range and every one counts. Trades may be at a loss.

Under the first two, every limit must lie within the price bounds, or the world is refused. These limit checks cover the traders that exist when the world is installed. An order that does not improve the standing bid or ask is ignored; one that crosses trades at the standing order's price, and both standing orders are cleared. Units left at the period's end are removed.

The trader types need these properties:

| Property | Meaning |
|---|---|
| `money` | a required whole number from 0, mutable, with no maximum |
| `surplus` | a required whole number with no minimum or maximum, mutable, since the module writes it. It is reset to 0 at each period's start and may go negative under `zi_unconstrained`. |
| `limits` | required text, immutable: set in the manifest and read each period |

Traders created later still trade, because each period reads their limits. If such a trader's limits are invalid, or outside the price bounds under the first two rules, the run stops with an error that names the entity. The run also stops if a buyer cannot pay for a trade, or if an amount overflows. The module needs a money module, such as `fixed_money`, to provide the money. It runs in the `allocation` phase. It has no conflicts and no order notes. It uses two random streams, `arrival` and `orders`.

Here is one trader pair in a world file's `modules` list. Both draw their limits from the `limits` text property, and the rule is `zi_constrained` with the standard price bounds:

```json
{
  "id": "double_auction",
  "version": 1,
  "parameters": [
    ["buyer", {"String": "buyer"}],
    ["seller", {"String": "seller"}],
    ["units", {"String": "units"}],
    ["money", {"String": "money"}],
    ["limits", {"String": "limits"}],
    ["surplus", {"String": "surplus"}],
    ["rule", {"Enumeration": "zi_constrained"}],
    ["lowest", {"Integer": 1}],
    ["highest", {"Integer": 200}]
  ]
}
```

### `employment` (version 1, category Behavior)

Workers supply their hours of labour to their employer each day, and at the end of each pay period the employer pays each linked worker its wage. A firm that cannot pay the whole bill pays what it has and cuts its wage. Firms and workers are linked by the employer property, which other modules such as `job_search` or `inventory_pricing` change.

| Setting | Meaning |
|---|---|
| `worker`, `firm` | the two types, which must differ |
| `labour` | the resource the worker supplies; it must be transferable |
| `money` | the money property, which both types need |
| `every` | the pay period: a unit or period of the calendar |
| `at` | optional: `end`, the default, which is also used when null. `start` is refused, since pay follows the period's last working tick, and so is any other text. |
| `cut` | optional: `lasting`, the default, which is also used when null or absent, or `period`. `period` makes a wage cut apply to that period's pay only: the `wage_cut` event still records the old and new wage, but the posted wage is left unchanged. `lasting` keeps the cut. Anything else is refused. |
| `cut_size` | optional: the name of a firm property, a whole number from 0, mutable, with no maximum. At each pay it is set to the size of that firm's cut, in parts per million, rounded down: (old wage less new wage) times 1,000,000 divided by the old wage. It is 0 if the firm did not cut. No money moves. |

A worker that is not employed supplies no labour. A link to a closed firm, or to anything that is not a firm, is set to none. The pay is the wage in proportion to the days the worker was linked in the period, to whichever firm it served. A worker unlinked before the period's end is paid nothing for that period, so hiring modules should move links accordingly.

A firm that cannot pay pays each worker its due scaled by its money over the bill, rounded down, keeps the rest, and cuts its wage in the same proportion, to at least 1. The `wage_cut` event carries the old and new wage. The work runs daily in the `planning` phase and the pay in the `settlement` phase, at the period's end. Modules that read `income` and `jobless` should do so on the period's last tick, after `settlement`.

The types need these properties:

| Type | Property | Meaning |
|---|---|---|
| worker | `money` | mutable whole number from 0, with no maximum |
| worker | `hours` | required whole number from 0, set by you; read only |
| worker | `worked`, `income` | whole numbers from 0, mutable, with no maximum, set by the module |
| worker | `employer` | an optional, mutable reference |
| worker | `jobless` | a required, mutable true or false flag, set by the module |
| firm | `money`, `wage`, `employees` | whole numbers from 0, mutable, with no maximum |
| firm | `vacancies` | a required whole number from 0, read only: a hiring rule may read it, but this module does not change it |

The `cut_size` property, if named, must be on the firm type and as in the table above, or the world is refused. The run stops with an error if an amount overflows.

Conflicts: `employment` cannot be listed with `posted_prices`, `adjusting_prices`, `subsistence` or `random_need`, whatever resource they use. These are whole-module conflicts. `vacancy_wage` may run before or after it when `cut` is `period`, since then the wage is set back in the same period.

Here is the module in a world file's `modules` list, for one month's pay:

```json
{
  "id": "employment",
  "version": 1,
  "parameters": [
    ["worker", {"String": "household"}],
    ["firm", {"String": "firm"}],
    ["labour", {"String": "labour"}],
    ["money", {"String": "money"}],
    ["every", {"String": "month"}]
  ]
}
```

### `payout` (version 1, category Behavior)

At the end of each period, after the wages are paid, each firm keeps a buffer of its wage bill and pays its profit, the money above that buffer, out to holders. The profits form one pool, which is shared among the holders in proportion to their weights, after Lengnick (2013).

| Setting | Meaning |
|---|---|
| `holder`, `firm` | the two types, which must differ |
| `money` | the money property, which both types need |
| `every` | the pay period: a unit or period of the calendar |
| `at` | optional: `end`, the default, which is also used when null. `start` is refused, and so is any other text. |
| `weight` | optional: a whole-number property of the holder type that sets each holder's share. Null: the holder's money. |
| `buffer_ppm` | the share of a firm's wage bill it keeps, in parts per million, from 0; 0 by default, which means no buffer |

Each firm's buffer is `buffer_ppm` millionths of its wage times its employees, rounded down. Its profit is its money above the buffer, or 0 if it has less. Holders share the pool by chance-rounded shares that add up to the pool, so no unit is lost.

The types need these properties:

| Type | Property | Meaning |
|---|---|---|
| holder | `money` | required, mutable whole number from 0, with no maximum |
| holder | `weight` | if named, a required whole number from 0, only read |
| firm | `money` | required, mutable whole number from 0, with no maximum |
| firm | `wage`, `employees` | required whole numbers from 0, only read |

It runs in the `settlement` phase. It must run after the wages are paid, so list it after `employment`; this is not checked. It has no conflicts. The run stops with an error if an amount overflows. Only the units that do not divide evenly use a random draw, from the `payout` stream. When nothing is paid, no draw is made. When the weights add up to 0, nothing is paid.

Here is the module in a world file's `modules` list, with a buffer of 10% of each firm's wage bill:

```json
{
  "id": "payout",
  "version": 1,
  "parameters": [
    ["holder", {"String": "household"}],
    ["firm", {"String": "firm"}],
    ["money", {"String": "money"}],
    ["every", {"String": "month"}],
    ["buffer_ppm", {"Integer": 100000}]
  ]
}
```

### `reservation_wage` (version 1, category Behavior)

Each worker has a reservation wage, the lowest wage it will accept. At each period's end, a worker whose income is above that wage takes its income as its new reservation wage, even if it is jobless. A jobless worker whose income is not above it cuts its reservation wage by `cut_pct` percent, after Lengnick (2013).

| Setting | Meaning |
|---|---|
| `worker` | the worker type |
| `every` | the period; set it to the pay period of `employment` so that `income` is the whole period's pay |
| `at` | optional: `end`, the default, which is also used when null. `start` is refused, and so is any other text. |
| `cut_pct` | the percentage cut, from 0 to 100, that a jobless worker makes to its reservation wage. Must be given; a value above 100 is refused. |

The cut sets the reservation wage to its value times (100 less `cut_pct`) divided by 100, rounded down, but at least 1. A jobless worker at 0 rises to 1, because the cut floors at 1. A worker that is not jobless and whose income is not above its reservation wage keeps it. Each worker sees only its own income, jobless flag and reservation wage.

The worker type needs these properties:

| Property | Meaning |
|---|---|
| `income` | required whole number from 0, only read |
| `reservation_wage` | required, whole number from 0, mutable, with no maximum |
| `jobless` | a required, mutable true or false flag |

It runs in the `settlement` phase. It reads `income` and `jobless` after the wages are paid, so list it after `employment`. If it is listed before `employment`, or `employment` is absent, the stale `income` and `jobless` are used; neither is checked. It has no conflicts and uses no random streams. The run stops with an error if an amount overflows.

Here is the module in a world file's `modules` list, cutting by 10% a period:

```json
{
  "id": "reservation_wage",
  "version": 1,
  "parameters": [
    ["worker", {"String": "household"}],
    ["every", {"String": "month"}],
    ["cut_pct", {"Integer": 10}]
  ]
}
```

### `vacancy_wage` (version 1, category Behavior)

Firms move their wage with their vacancies, after Lengnick (2013). At each period's start, after the first, a firm with a vacancy raises its wage by a random step. A firm with no vacancy counts the periods in a row without one, and once that count reaches `gamma`, it cuts its wage by a random step.

| Setting | Meaning |
|---|---|
| `firm` | the firm type |
| `every` | the period |
| `at` | must be `start`. Null, `end` and any other text are refused. |
| `delta_ppm` | the largest step, δ, in parts per million, from 0 to 1,000,000; a value above is refused. Must be given. |
| `gamma` | γ, a whole number of at least 1: the periods in a row without a vacancy after which a firm cuts its wage. Must be given. |
| `reset` | optional: a true or false flag, false unless set. True restarts the count after each cut, so a firm cuts every `gamma` full periods (the sensitivity run S6). Without it, the count keeps growing, so a firm cuts each period from the γth on until a vacancy opens. |

Nothing happens in the run's first period. A raise is the wage plus the wage times a draw from 0 to δ divided by 1,000,000, rounded down, and it restarts the count at 0. A cut is the wage minus the same kind of step, rounded down, but at least 1. A cut at wage 0 raises it to 1. `full_periods` is never below 0. It should start at 0: a higher start counts as earlier history and can bring the first cut before period γ+1.

The firm type needs these properties:

| Property | Meaning |
|---|---|
| `wage`, `full_periods` | required whole numbers from 0, both mutable, with no maximum. `full_periods` is set by the module. |
| `vacancies` | a required whole number from 0, only read |

It runs in the `planning` phase, on each period's first tick. Each firm draws only when it raises or cuts, from the `step` stream, keyed by the firm. It may be listed before or after `employment`. It has no conflicts. The run stops with an error if an amount overflows.

Here is the module in a world file's `modules` list, with a step of up to 2% and a cut after three empty periods:

```json
{
  "id": "vacancy_wage",
  "version": 1,
  "parameters": [
    ["firm", {"String": "firm"}],
    ["every", {"String": "month"}],
    ["at", {"String": "start"}],
    ["delta_ppm", {"Integer": 20000}],
    ["gamma", {"Integer": 3}]
  ]
}
```

### `job_search` (version 1, category Behavior)

At each period's start, each unemployed worker looks at a random sample of firms with vacancies. It takes the highest wage it accepts, which is at or above its reservation wage, and fills a vacancy there. Employed workers can also search on the job, if `on_the_job_ppm` is set.

| Setting | Meaning |
|---|---|
| `worker`, `firm` | the two types, which must differ |
| `every` | the period |
| `at` | must be `start`. Null, `end` and any other text are refused. |
| `sample` | m, a whole number of at least 1, or a per-worker property (a required whole number with a minimum of at least 1): how many firms with vacancies a worker looks at. Must be given. |
| `accept` | optional: `best`, the default, or `first`; anything else is refused. With `first`, `sample` is the number of firms a worker visits, in random order among all active firms, and it takes the first with a vacancy and a wage at or above its reservation wage. |
| `replacement` | optional: a true or false flag, false unless set. It needs `accept = first`, or the world is refused. The visits are then draws with replacement, so a firm can be visited twice. |
| `on_the_job_ppm` | optional: a whole number from 0 to 1,000,000 (outside it is refused), the chance in parts per million that an employed worker whose wage is at least its reservation wage looks for another job each period. A worker that earns less always looks. Absent, employed workers never search. |
| `staff` | optional: a whole number of at least 0, how many jobless workers each firm starts with. On the run's first tick, in the `demographics` phase, the jobless workers are shuffled and each firm, in identifier order, takes the next `staff` of them as employees. Vacancies do not change. |

A worker with no acceptable offer stays unemployed. A worker that moves leaves the vacancies of its old firm alone. A vacancy count never falls below 0, since a vacancy is taken only from a firm that has one, and a worker never takes a wage below its reservation wage. With `on_the_job_ppm`, a search visits one active firm drawn at random. A worker can draw its own firm, which never moves it.

The worker type needs these properties:

| Property | Meaning |
|---|---|
| `reservation_wage` | required whole number from 0, only read |
| `employer` | an optional, mutable reference, set by the module |

The firm type needs `wage` (a required whole number from 0, only read) and `vacancies` (a required whole number from 0, mutable, with no maximum, set by the module).

The search runs in the `planning` phase, on each period's first tick. It has no conflicts. It uses up to four random streams. `job_search` draws which firms a worker looks at, and with `on_the_job_ppm` the one firm an employed worker visits. `job_order` puts the workers in a new order each period. `job_switch`, only with `on_the_job_ppm`, decides whether a satisfied employed worker searches. `job_staff`, only with `staff`, shuffles the jobless workers handed to the firms. The run stops with an error if an amount overflows.

Here is the module in a world file's `modules` list, with each worker looking at three firms:

```json
{
  "id": "job_search",
  "version": 1,
  "parameters": [
    ["worker", {"String": "household"}],
    ["firm", {"String": "firm"}],
    ["every", {"String": "month"}],
    ["at", {"String": "start"}],
    ["sample", {"Integer": 3}]
  ]
}
```

### `inventory_pricing` (version 1, category Behavior)

At each period's start, each firm compares its stock of the good with its demand. Below the lower band it hires, adding a vacancy, and may raise its price. Above the upper band it fires, unlinking a worker, and may cut its price. This follows Lengnick (2013), in parts per million.

| Setting | Meaning |
|---|---|
| `worker`, `firm`, `good` | the two types and the good |
| `demand` | the firm property holding its demand, a whole number from 0 |
| `every` | the period |
| `at` | must be `start`. Null, `end` and any other text are refused. |
| `lower_band_ppm`, `upper_band_ppm` | the band, in parts per million of demand. Below the lower band a firm hires; above the upper band it fires. `lower_band_ppm` may not exceed `upper_band_ppm`. |
| `lower_bound_ppm`, `upper_bound_ppm` | the price bounds, in parts per million of the wage. A firm raises its price only when its price times `output` is below the upper bound's share of its wage, and cuts it only when it is above the lower bound's share. `lower_bound_ppm` may not exceed `upper_bound_ppm`. |
| `output` | the goods a worker makes in a period, at least 1 |
| `raise_ppm`, `cut_ppm` | the largest price steps. `raise_ppm` is from 0 to 1,000,000 and `cut_ppm` from 0 to 999,999; a number outside its range is refused. Each may be a number, or a per-firm property whose bounds lie within that range. |
| `target` | optional: the name of a firm property holding the firm's employment target L*: a whole number from 0, mutable, with no maximum |
| `marked` | optional: the name of an optional, mutable firm reference property holding the worker that a fire decision has marked |
| `one_vacancy` | optional: a true or false flag, false unless set. It needs `target`, or the world is refused, and keeps vacancies at most 1. |
| `adopt_ppm` | optional: from 0 to 1,000,000, 1,000,000 unless set. The chance that a price change the band calls for is made. |

With `target`, `marked` and `adopt_ppm` all unset, a firm hires by adding 1 to its vacancies, and fires by unlinking a worker at once, with no target, mark or adoption draw.

Without `target`, vacancies grow by at most 1 a period. At most one worker is unlinked from a firm a period. A cut never takes a price of at least 1 below 1, because `cut_ppm` is below 1,000,000; a price of 0 stays 0. Steps are rounded down, so a price under 1,000,000 divided by the step in parts per million never moves: at 2%, a price under 50. Use prices of order 10,000 or more. The bounds only decide whether a firm raises or cuts, so a price may pass a bound by up to one step.

With `target` or `marked`, the `inventory_pricing_refresh` process runs first in the `information` phase, at the same start, before `vacancy_wage` and the decision in `planning`. With `target`, at the run's first start each firm sets L* to its workers. A `marked` worker is then unlinked if still linked, L* falls by 1 if there is a `target`, and the mark is cleared. With `target`, vacancies become the larger of 0 and L* less its workers, rewritten at each start, so there is no carry-over beyond that. With `one_vacancy`, vacancies are at most 1, and L* is lowered to one more than the workers if higher. With `target` and no `marked`, a fire that unlinks a worker at once also lowers L* by 1. With `marked`, a fired worker still works and is paid in the period it is marked, and its link is cut at the next start.

The firm type needs these properties:

| Property | Meaning |
|---|---|
| `demand`, `wage` | required whole numbers from 0, only read |
| `vacancies`, `price` | required whole numbers from 0, mutable, with no maximum, set by the module |
| `target` | if named, a required whole number from 0, mutable, with no maximum |
| `marked` | if named, an optional, mutable reference |

The worker type needs `employer`, an optional reference the module can change. The module runs in the `planning` phase. It uses three random streams, `fire`, `step` and `adopt`, each keyed by the firm. `adopt` is drawn only when `adopt_ppm` is below 1,000,000. The run stops with an error if an amount overflows.

It has no conflicts. List it after `vacancy_wage`, which reads last period's vacancies; this is not checked.

Here is the module in a world file's `modules` list. A firm hires below 80% of its demand and fires above 120%, and raises or cuts its price by up to 2% a period:

```json
{
  "id": "inventory_pricing",
  "version": 1,
  "parameters": [
    ["worker", {"String": "household"}],
    ["firm", {"String": "firm"}],
    ["good", {"String": "bread"}],
    ["demand", {"String": "demand"}],
    ["every", {"String": "month"}],
    ["at", {"String": "start"}],
    ["lower_band_ppm", {"Integer": 800000}],
    ["upper_band_ppm", {"Integer": 1200000}],
    ["lower_bound_ppm", {"Integer": 900000}],
    ["upper_bound_ppm", {"Integer": 1100000}],
    ["output", {"Integer": 1}],
    ["raise_ppm", {"Integer": 20000}],
    ["cut_ppm", {"Integer": 20000}]
  ]
}
```

### `mean_price` (version 1, category Information)

Each period, every active agent takes the mean of the prices of the sellers it knows, rounded to a whole unit. It gives each agent what it can expect to pay, after Lengnick (2013).

| Setting | Meaning |
|---|---|
| `agent`, `seller` | the agent type and the seller type |
| `price` | the seller property holding each seller's price, a required whole number from 0, only read |
| `mean` | the agent property the mean is written to: a required, mutable whole number from 0, with no maximum |
| `every` | the period: a unit or period of the calendar |
| `at` | optional: `start` or `end`, `end` by default; any other text is refused |
| `phase` | optional: `information`, the default, or `planning`; anything else is refused. In `planning` it runs in manifest order, so listed after this month's pricing and search, it uses their prices and sellers. |
| `link` | optional: a link type with optional, mutable reference properties `buyer` and `seller`. Without it, every agent sees every active seller. With it, an agent sees only the active sellers that a living link naming it as `buyer` names as `seller`. |

The mean is the sum of the prices divided by their number, rounded to the nearest whole unit, with ties going to the even number. With no sellers, an agent keeps its value. It has no conflicts and uses no random streams. In the `information` phase it needs no order note. The run stops with an error if an amount overflows.

Here is the module in a world file's `modules` list, with full information and a daily mean:

```json
{
  "id": "mean_price",
  "version": 1,
  "parameters": [
    ["agent", {"String": "household"}],
    ["seller", {"String": "bakery"}],
    ["price", {"String": "price"}],
    ["mean", {"String": "mean"}],
    ["every", {"String": "day"}]
  ]
}
```

### `snapshot` (version 1, no category)

At each period's start, every active entity of a type has the value of one property copied into another, so that other modules can read the value as it stood at the start. It is repeatable: list it again with a different `to` property to copy more.

| Setting | Meaning |
|---|---|
| `type` | the entity type |
| `from` | the property copied |
| `to` | the mutable property the copy is written to |
| `every` | the period |
| `at` | must be `start`. Null, `end` and any other text are refused. |

The world is refused if the type or either property is missing, if `to` is immutable or cannot hold every value of `from` (see below), or if `every` is not a unit or period of the calendar. The copy runs on the period's first tick, in the `planning` phase, in manifest order. List it before the module whose values it should catch, to keep the previous period's values, or after it, to keep the values that module has just set. An entity created later in the period keeps its starting `to` until the next period's first tick, so a copy of `employer` reads null for a worker created mid-month.

The value is copied as it is, whatever its type, including null and references. So `to` must be able to hold every value `from` can take: the same kind of value, with bounds no narrower and allowed values no fewer, and it must be optional if `from` is. The module needs no conflicts and uses no random streams.

Here is the module in a world file's `modules` list, copying each firm's price to a property kept for the start of the month:

```json
{
  "id": "snapshot",
  "version": 1,
  "parameters": [
    ["type", {"String": "firm"}],
    ["from", {"String": "price"}],
    ["to", {"String": "price_start"}],
    ["every", {"String": "month"}],
    ["at", {"String": "start"}]
  ]
}
```

### `planned_spending` (version 1, category Behavior)

Each period, each agent plans how much of the good it expects to buy, given its money and the mean price, after Lengnick (2013). With `z` the money divided by `price_unit` times the price, in goods, the plan is `z` if that is below one good. Otherwise it is `z` to the power `alpha`, and never more than `z`, so the planned cost never exceeds the money.

| Setting | Meaning |
|---|---|
| `agent` | the agent type |
| `money` | the money property, a required whole number from 0, only read |
| `price` | the property holding the mean price, any required whole number (negative included), only read |
| `plan` | the output: the planned goods, a required, mutable whole number from 0, with no maximum |
| `unpriced` | the output: counts the periods in which the price was 0 or less. A required, mutable whole number from 0, with no maximum. |
| `every` | the period: a unit or period of the calendar |
| `at` | optional: `start` or `end`, `end` by default; any other text is refused |
| `alpha_num`, `alpha_den` | alpha as the fraction `alpha_num` over `alpha_den`. It must be in (0, 1]: `alpha_num` is at least 1 and no more than `alpha_den`. |
| `price_unit` | goods sub-units per price unit, at least 1. 1000 for milli-goods. |
| `plan_unit` | the plan is in 1/`plan_unit` goods, at least 1, with 16 fraction bits. 1000 for the docking protocol. |

With a price of 0 or less the plan is 0 and `unpriced` rises by 1. The run stops with an error if `z` is above 2^20 goods or an amount overflows. The module runs in the `planning` phase. Alpha is not neutral to the good unit: the share of money spent is `z` to the power of (`alpha` minus 1), with `z` in goods, so `price_unit` fixes what a good is. Readers of the plan must use the same unit. A market that reads the plan, such as `adjusting_prices` with `visits`, or `planned_shopping`, reads it with a plan scale of 65536 times `plan_unit` over its inventory unit. `subsistence` and `random_need` with `plan` read it with a scale of 65536 times `plan_unit`. `market` and `posted_prices` cannot read it.

Run it with `at: start` when a reader copies the plan at the period's start, such as `subsistence`, `random_need` or `adjusting_prices`, and with the reader's `plan_period` as its `every`. The module reads only the agent's own money and mean price. It never reads need, so it does not require `subsistence`. It has no conflicts and uses no random streams.

Here is the module in a world file's `modules` list, planning weekly with alpha of 3/4 and docking units:

```json
{
  "id": "planned_spending",
  "version": 1,
  "parameters": [
    ["agent", {"String": "household"}],
    ["money", {"String": "money"}],
    ["price", {"String": "mean"}],
    ["plan", {"String": "plan"}],
    ["unpriced", {"String": "unpriced"}],
    ["every", {"String": "week"}],
    ["at", {"String": "start"}],
    ["alpha_num", {"Integer": 3}],
    ["alpha_den", {"Integer": 4}],
    ["price_unit", {"Integer": 1000}],
    ["plan_unit", {"Integer": 1000}]
  ]
}
```

## Rules

A rule changes a property without writing a module. Rules are a `rules` list in the manifest, beside `modules`. This one makes every household work 4 hours:

```json
{
  "id": "short-days",
  "name": "Short days",
  "description": "Nobody works more than 4 hours.",
  "active": true,
  "phase": "policy",
  "priority": 0,
  "policy": "priority",
  "entity_type": "household",
  "when": {"property": "hours", "compare": ">", "value": 4},
  "then": {"property": "hours", "action": "set", "value": 4}
}
```

| Field | Meaning |
|---|---|
| `id` | must be unique |
| `name`, `description` | for people |
| `active` | an inactive rule is checked at start but never runs |
| `phase` | the phase it runs in |
| `priority` | when rules change the same property of the same entity, the higher wins; a tie goes to the rule listed first |
| `policy` | only `"priority"` for now |
| `entity_type` | the type it acts on, living entities only; a rule sees only its own entity |
| `when` | `property`, `compare` (`<`, `<=`, `=`, `>=`, `>`, `!=`) and a whole `value` |
| `then` | `property`, `action` (`set`, `add`, `at_least`, `at_most`) and a whole `value` |

Each tick, a rule runs in its phase after every module process of that phase. Every rule reads the world as it was when the phase's rules began, the winners are chosen, and all of them are committed together. Rules of the same phase first see a committed change next tick; rules of later phases see it the same tick, as modules do. If a module also writes the property, a rule in the module's write phase or later decides what later phases see that tick, while a rule in an earlier phase is overwritten by the module the same tick.

```rust
use econlab_kernel::Value;
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Model, Rule};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut manifest = village();
    // Households start at 8 hours, a property the village keeps fixed. Allow rules to change it.
    for entity_type in &mut manifest.entity_types {
        for property in &mut entity_type.properties {
            if entity_type.name == "household" && property.name == "hours" {
                property.mutable = true;
            }
        }
    }
    manifest.rules = vec![serde_json::from_str::<Rule>(r#"{
        "id": "short-days",
        "name": "Short days",
        "description": "Nobody works more than 4 hours.",
        "active": true,
        "phase": "policy",
        "priority": 0,
        "policy": "priority",
        "entity_type": "household",
        "when": {"property": "hours", "compare": ">", "value": 4},
        "then": {"property": "hours", "action": "set", "value": 4}
    }"#)?];

    let mut model = Model::start(manifest, &catalogue())?;
    model.step()?;
    let world = model.world();
    for id in world.living("household") {
        println!("{:?} works {:?} hours", id, world.property(id, "hours")?);
#       assert_eq!(world.property(id, "hours")?, Value::Integer(4));
    }
    Ok(())
}
```

Rules cannot change money: `fixed_money` and `issued_money` refuse a rule whose `then` changes the money property, though a rule may read it. A step fails, naming the rule, the entity and the property, if an `add` overflows (in any matching rule, winner or not) or a winning result goes outside the property's bounds. Nothing from that phase's rules is kept, though earlier phases' changes stay, and the run stops: later steps return the same error, and it can't be saved. Nothing is clamped.

`Model::start` refuses a rule, active or not, that names an unknown type, property or phase, uses a property that is optional or isn't a whole number, changes one that isn't mutable or is guarded, repeats an id, or has another policy. The message starts `rule <id>`.

## Long runs

The kernel keeps every event nobody has taken, so a long run grows in memory. You can prevent that in one of two ways.

- Take the events each tick with `take_events()`, and store what you need.
- Or call `retain_events(Some(n))` to keep only the untaken events of the last `n` completed ticks. It takes effect at the next tick. `retain_events(None)` keeps everything again, which is the default. The setting isn't saved in checkpoints, so set it again after loading one.

`dropped_events()` says how many events were lost this way.

Ended entities cost nothing per tick, since modules find the living through `World::living`. Each one still keeps its record, so it uses a little memory.

## When a world is refused

`Model::start` checks the whole manifest and refuses it with a reason. The common ones:

| Message | What to do |
|---|---|
| `category Finance is neither used by a listed module nor declared absent` | Add the category to `absent`, or list a module that belongs to it. |
| `category Finance is declared absent but module fixed_money belongs to it` | Remove the category from `absent`. |
| `module posted_prices requires interface money version 1, which no earlier module provides` | List `fixed_money` or `issued_money` first, before `posted_prices`. |
| `module recipe is asked for at version 2 but the catalogue has version 1` | Use the version it has. |
| `parameter price of module posted_prices has no default and is not set` | Add the setting. |
| `module recipe failed to install: ...` | The rest of the message says what is missing: usually a type, resource or property the module needs. |
| `module adaptive_expectations failed to install: property carry of type household has a maximum` | Remove the maximum from the named property. The module writes `expected` and `carry`, so they may not have one. |

If a day fails, `step()` returns an error and the simulation stops at the last day that worked.

## What isn't possible yet

- Rules with more than one condition or action, or rules about money, resources or other entities.
- Rules, spread values and ranges in the browser editor, which has no forms for them. Write them in the file.
- Making a new mechanism without Rust. A module is written in `crates/mechanisms`, and a file can only use the modules listed in the catalogue.
- Moving a material from one producer to another, such as a farm selling wheat to a bakery.
- Changing a world by hand while it runs.
