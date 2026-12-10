# Creating worlds

A **world** is an economy you describe and then run. You say who lives in it, what they own and which rules they follow. EconLab runs it one day at a time.

For now, worlds are written in Rust. You don't need to know Rust well: you can copy the examples here and change the values. Both examples are run by `cargo test`.

You need Rust installed and a copy of this repository.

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
        default: Value::Integer(0),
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
                values: vec![whole("need", 2), whole("hours", 6)],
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

## Modules

Each module is one piece of an economy. This is all of them. A setting without a default must be given.

### `subsistence` (version 2, category Behavior)

People work, decide how much they want, and eat.

| Setting | Meaning |
|---|---|
| `household` | the type that works and eats |
| `labour`, `good` | the resources they supply and eat |
| `reserve` | how much they try to keep in store beyond a day's need; 0 by default |

The household type needs these properties, all whole numbers from 0:

| Property | Meaning |
|---|---|
| `need` | what each one eats a day; you set it |
| `hours` | what each one works a day; you set it |
| `wanted`, `urgent`, `unmet` | set by the module each day, so they must be mutable and have no maximum |

`unmet` is the one to watch: it is how much food each one went without today.

The phases must include `consumption`, as in the island example.

### `recipe` (version 1, category Production)

Producers turn labour into a good, in whole batches.

| Setting | Meaning |
|---|---|
| `producer` | the type that produces |
| `labour`, `good` | the resources it uses and makes |
| `labour_per_batch`, `good_per_batch` | how much labour makes how much of the good, both from 1 |

The labour must be transformable.

### `administrative_allocation` (version 2, category Allocation)

Households give all their labour to the producers, and get what they want in return. If there isn't enough, urgent needs come first and chance settles the rest.

| Setting | Meaning |
|---|---|
| `household`, `producer` | the two types |
| `labour`, `good` | the two resources, both transferable |

List it after `subsistence`.

### `posted_prices` (version 1, category Allocation)

Producers pay for labour, and households pay for the good. Use it instead of `administrative_allocation`; they can't both be listed.

| Setting | Meaning |
|---|---|
| `household`, `producer` | the two types |
| `labour`, `good` | the two resources, both transferable |
| `money` | the name of the money property, which both types need |
| `wage`, `price` | money for each unit of labour and of the good, from 1 |

The money property must be a mutable whole number from 0, with no maximum. Give producers some to start with, or they can't hire anyone.

List it after `subsistence` and `fixed_money`.

### `fixed_money` (version 1, category Finance)

Stops the simulation if money is ever made or lost.

| Setting | Meaning |
|---|---|
| `property` | the name of the money property |

## When a world is refused

`Model::start` checks the whole manifest and refuses it with a reason. The common ones:

| Message | What to do |
|---|---|
| `category Finance is neither used by a listed module nor declared absent` | Add the category to `absent`, or list a module that belongs to it. |
| `category Finance is declared absent but module fixed_money belongs to it` | Remove the category from `absent`. |
| `module posted_prices requires interface money version 1, which no earlier module provides` | List the module that provides it first: here, `fixed_money`. |
| `module recipe is asked for at version 2 but the catalogue has version 1` | Use the version it has. |
| `parameter price of module posted_prices has no default and is not set` | Add the setting. |
| `module recipe failed to install: ...` | The rest of the message says what is missing: usually a type, resource or property the module needs. |

If a day fails, `step()` returns an error and the simulation stops at the last day that worked.

## What isn't possible yet

- Saving a world to a file, or making one without writing Rust.
- Changing a world by hand while it runs.
- Wages and prices that change.
