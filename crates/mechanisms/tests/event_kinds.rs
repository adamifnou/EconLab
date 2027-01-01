//! Each catalogue module declares exactly the event kinds it can record (ticket 53).

use std::collections::BTreeSet;

use econlab_kernel::{Property, Resource, ResourceNature, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{EntityGroup, Manifest, Model, Module, ModuleUse};

mod common;
use common::double_auction::{manifest as auction_manifest, paper_market};
use common::employment::{Worker, employment_manifest};
use common::expectations::manifest_of;
use common::population::spec;
use common::wages::{fiscal_world, payout_world, reservation_wage_world, tax_only, world_with};
use common::{
    adjusting_village, demand_stub, holders, household, market_modules, money_stub, policy,
    set_parameter, uses, village_of, world_of,
};

fn kinds(manifest: Manifest, modules: &[Module]) -> BTreeSet<String> {
    Model::start(manifest, modules)
        .unwrap_or_else(|error| panic!("start: {error}"))
        .event_kinds()
        .into_iter()
        .collect()
}

/// The kinds `id` adds to `manifest`: those listed with it and not without it.
fn declared_by(manifest: &Manifest, id: &str, modules: &[Module]) -> Vec<String> {
    let mut without = manifest.clone();
    // What provides `household_demand` or `money` is replaced by a stub that does only that.
    let stub = match id {
        "subsistence" | "random_need" => Some("demand_stub"),
        "fixed_money" => Some("money_stub"),
        _ => None,
    };
    without.modules.retain(|used| used.id != id);
    if let Some(stub) = stub {
        without.modules.insert(0, uses(stub));
    }
    let mut modules = modules.to_vec();
    modules.extend([demand_stub(2), money_stub()]);
    let modules = &modules[..];
    // A category nothing uses any more must be declared absent.
    let used: Vec<_> = without
        .modules
        .iter()
        .flat_map(|used| &modules.iter().find(|m| m.id == used.id).unwrap().categories)
        .collect();
    let dropped = &modules.iter().find(|m| m.id == id).unwrap().categories;
    for category in dropped {
        if !used.contains(&category) && !without.absent.contains(category) {
            without.absent.push(*category);
        }
    }
    let without = kinds(without, modules);
    kinds(manifest.clone(), modules)
        .difference(&without)
        .cloned()
        .collect()
}

fn check(id: &str, manifest: Manifest, modules: &[Module], expected: &[&str]) {
    assert_eq!(declared_by(&manifest, id, modules), expected, "{id}");
}

/// The village with `subsistence` replaced by `random_need`, whose households have `need_today`.
fn with_random_need() -> Manifest {
    let mut manifest = village();
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "subsistence")
        .unwrap();
    used.id = "random_need".to_string();
    used.version = 1;
    set_parameter(
        &mut manifest,
        "random_need",
        "variation",
        Value::Integer(10),
    );
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(Property {
            name: "need_today".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    manifest
}

/// The village where `materials_recipe` replaces `recipe`, with a bakery holding wheat.
fn with_materials_recipe() -> Manifest {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let mut manifest = village_of(vec![
        household(0, 24, 0),
        EntityGroup {
            entity_type: "bakery".to_string(),
            count: 1,
            values: vec![],
            stocks: vec![("wheat".to_string(), 7)],
        },
    ]);
    manifest.resources.push(Resource {
        name: "wheat".to_string(),
        unit: "kg".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    });
    let recipe = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "recipe")
        .unwrap();
    *recipe = ModuleUse {
        id: "materials_recipe".to_string(),
        version: 1,
        parameters: vec![
            text("producer", "bakery"),
            text("labour", "labour"),
            text("material", "wheat"),
            text("good", "bread"),
            whole("labour_per_batch", 3),
            whole("material_per_batch", 2),
            whole("good_per_batch", 3),
        ],
    };
    manifest
}

#[test]
fn each_catalogue_module_declares_exactly_the_kinds_of_its_row_and_trade_village_lists_eight() {
    let real = catalogue();
    let market = market_modules();
    for module in &real {
        let id = module.id.as_str();
        let (manifest, modules, expected): (Manifest, &[Module], &[&str]) = match id {
            "subsistence" => (village(), &real, &["consume", "work"]),
            "recipe" => (village(), &real, &["produce"]),
            "administrative_allocation" => (village(), &real, &["allocate", "assign"]),
            "materials_recipe" => (with_materials_recipe(), &real, &["produce"]),
            "accounting" => (common::accounting::fixed_money_world(&[5, 7]), &real, &[]),
            "fixed_money" => (money_village(), &market, &[]),
            "posted_prices" => (money_village(), &market, &["hire", "reprice", "sell"]),
            "adjusting_prices" => (
                adjusting_village(1, 75, 150),
                &market,
                &["hire", "reprice", "sell"],
            ),
            "business" => (
                common::business::adjusting_with_business(1, 1),
                &market,
                &["build", "close", "found", "pay", "plan", "wear"],
            ),
            "bank" => (
                // Accounting names only the state issuer until it accepts a list.
                {
                    let mut manifest = common::bank::bank_world();
                    let accounting = manifest.modules.iter_mut().find(|m| m.id == "accounting");
                    for (name, value) in &mut accounting.unwrap().parameters {
                        if name == "issuer" {
                            *value = Value::String("bank".to_string());
                        }
                    }
                    manifest
                },
                &real,
                &["capitalise", "dividend", "interest", "lend", "repay"],
            ),
            "issued_money" => (
                world_of(
                    vec![holders("household", 2, 5)],
                    policy("household", 0, "day"),
                ),
                &real,
                &["issue", "withdraw"],
            ),
            "population" => (
                spec().manifest(),
                &real,
                &["birth", "count", "death", "leave", "settle"],
            ),
            "random_need" => (with_random_need(), &real, &["consume", "draw need", "work"]),
            "adaptive_expectations" => (
                manifest_of(&[(10, 1000, 50)]),
                &real,
                &["update expectations"],
            ),
            "double_auction" => (
                auction_manifest(&paper_market(1), "zi_constrained", 1, 200),
                &real,
                &["cap", "close", "open", "trade"],
            ),
            "fiscal" => (
                fiscal_world(&[100], tax_only(100, 0)),
                &real,
                &["tax", "transfer"],
            ),
            "employment" => (
                employment_manifest(
                    60,
                    1_000,
                    &[Worker {
                        hours: 8,
                        employer: Some(0),
                    }],
                ),
                &real,
                &["pay", "wage_cut", "work"],
            ),
            "payout" => (payout_world(320, [40, 240], &[], 0), &real, &["payout"]),
            "reservation_wage" => (
                reservation_wage_world(60, 100, 10, false),
                &real,
                &["reservation_wage"],
            ),
            "inventory_pricing" => (
                common::pricing::world(&[common::pricing::Firm {
                    inventory: 24,
                    price: 115,
                }]),
                &real,
                &["inventory_pricing"],
            ),
            "vacancy_wage" => (world_with(100, 1), &real, &["vacancy_wage"]),
            "job_search" => (
                common::search::world(100, &[(150, 1)], 1, true),
                &real,
                &["job_search"],
            ),
            "mean_price" => (
                common::mean_price::manifest_with_prices(&[10, 11]),
                &real,
                &["mean_price"],
            ),
            "planned_spending" => (
                common::planned_spending::manifest_with(100_000_000_000, 1_000_000, (9, 10)),
                &real,
                &["planned_spending"],
            ),
            "planned_shopping" => (
                common::planned_shopping::world(true),
                &real,
                &["search", "sell"],
            ),
            "snapshot" => (common::search::snapshot_world(), &real, &["snapshot"]),
            other => panic!("no case for {other}"),
        };
        check(id, manifest, modules, expected);
    }

    let trade_village = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../experiment/tests/trade-village.json"
    ))
    .unwrap();
    let model = Model::start(Manifest::from_text(&trade_village).unwrap(), &real).unwrap();
    assert_eq!(
        model.event_kinds(),
        [
            "allocate", "assign", "consume", "expire", "produce", "rules", "setup", "work"
        ]
    );
}

/// Runs the manifest in `path` for `days` days and returns the file name and every kind it
/// recorded (tick 0 included) that its `event_kinds()` does not list.
fn stray_kinds(path: &std::path::Path, days: u64, seed: Option<u64>) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap();
    let mut manifest = Manifest::from_text(&text).unwrap();
    if let Some(seed) = seed {
        manifest.seed = seed;
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let listed = model.event_kinds();
    let mut recorded = BTreeSet::new();
    recorded.extend(model.take_events().into_iter().map(|e| e.info.kind));
    for _ in 0..days {
        model
            .step()
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        recorded.extend(model.take_events().into_iter().map(|e| e.info.kind));
    }
    recorded
        .into_iter()
        .filter(|kind| !listed.contains(kind))
        .map(|kind| format!("{}: stray kind {kind:?}", path.display()))
        .collect()
}

#[test]
fn examples_for_60_days_and_the_flagship_for_360_record_only_listed_kinds() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut strays = vec![];
    let mut examples: Vec<_> = std::fs::read_dir(root.join("examples"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    examples.sort();
    assert!(!examples.is_empty());
    for path in &examples {
        strays.extend(stray_kinds(path, 60, None));
    }
    let flagship = root.join("docs/research/2026-12-19-flagship/model.json");
    strays.extend(stray_kinds(&flagship, 360, Some(1)));
    assert!(strays.is_empty(), "{strays:#?}");
}
