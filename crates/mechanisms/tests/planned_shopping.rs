//! The module `planned_shopping` beside `employment` and `recipe` (ticket 82): the economist's
//! worked example.

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::{number, uses};

fn text(name: &str, value: &str) -> (String, Value) {
    (name.to_string(), Value::String(value.to_string()))
}
use common::planned_shopping::world;
use common::population::id;

#[test]
fn a_household_buys_its_monthly_plan_from_the_firm_that_pays_it_and_nothing_else_moves() {
    let mut model = Model::start(world(true), &catalogue()).unwrap();
    let mut kinds = vec![];
    for _ in 0..21 {
        model.step().unwrap();
        kinds.extend(model.take_events().into_iter().map(|e| e.info.kind));
    }
    let world = model.world();
    // 5 + 63 made - 21 sold.
    assert_eq!(world.stock(id(0), "bread"), Ok(47));
    // 300 - 21 x 10 + 30 wage.
    assert_eq!(number(world, id(1), "money"), 120);
    // 100 + 210 sales - 30 wage, so +180.
    assert_eq!(number(world, id(0), "money"), 280);
    assert_eq!(
        number(world, id(0), "money") + number(world, id(1), "money"),
        400
    );
    assert_eq!(number(world, id(0), "price"), 10);
    assert!(
        !kinds.iter().any(|kind| kind == "hire" || kind == "reprice"),
        "{kinds:?}"
    );
}

/// The error of starting this manifest; the test fails if it starts.
fn refusal(manifest: Manifest) -> ManifestError {
    match Model::start(manifest, &catalogue()) {
        Ok(_) => panic!("the manifest started"),
        Err(error) => error,
    }
}

fn conflicts_between(error: ManifestError, a: &str, b: &str) -> bool {
    matches!(error, ManifestError::Conflict { module, with }
        if (module == a && with == b) || (module == b && with == a))
}

#[test]
fn planned_shopping_refuses_to_install_beside_the_three_markets_it_replaces() {
    // The world itself starts.
    assert!(Model::start(world(true), &catalogue()).is_ok());
    for other in [
        "adjusting_prices",
        "posted_prices",
        "administrative_allocation",
    ] {
        // A stub provides the `household_demand` that these modules require, so that nothing
        // but the conflict can refuse them.
        // `employment` also refuses `adjusting_prices` and `posted_prices`, so it is left out.
        let mut manifest = world(true);
        manifest.modules.retain(|m| m.id != "employment");
        manifest.modules.push(uses("demand_stub"));
        let mut module = uses(other);
        if other == "administrative_allocation" {
            module.version = 2;
        }
        module.parameters = vec![
            text("household", "worker"),
            text("producer", "firm"),
            text("labour", "labour"),
            text("good", "bread"),
        ];
        let extra: &[(&str, i64)] = match other {
            "adjusting_prices" => &[("wage_change", 1), ("price_change", 1)],
            "posted_prices" => &[("wage", 1), ("price", 1)],
            _ => &[],
        };
        module.parameters.extend(
            extra
                .iter()
                .map(|(name, value)| (name.to_string(), Value::Integer(*value))),
        );
        if other != "administrative_allocation" {
            module.parameters.push(text("money", "money"));
        }
        manifest.modules.push(module);
        let mut modules = catalogue();
        modules.push(common::demand_stub(2));
        let error = match Model::start(manifest, &modules) {
            Ok(_) => panic!("{other} installed"),
            Err(error) => error,
        };
        let shown = format!("{error:?}");
        assert!(
            conflicts_between(error, "planned_shopping", other),
            "{other}: {shown}"
        );
    }
}

/// `employment`'s world with `random_need` on its workers, which gain the properties it needs.
fn needy_workers(employment: bool) -> Manifest {
    let mut manifest = world(false);
    if !employment {
        manifest.modules.retain(|m| m.id != "employment");
    }
    let mut module = uses("random_need");
    module.parameters = vec![
        text("household", "worker"),
        text("labour", "labour"),
        text("good", "bread"),
        ("variation".to_string(), Value::Integer(1)),
    ];
    manifest.modules.push(module);
    for name in ["need", "need_today", "wanted", "urgent", "unmet"] {
        manifest.entity_types[1].properties.push(Property {
            name: name.to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    }
    manifest
}

#[test]
fn employment_and_random_need_refuse_each_other() {
    // Without employment the same world starts, so the conflict is the only fault.
    assert!(Model::start(needy_workers(false), &catalogue()).is_ok());
    assert!(
        conflicts_between(refusal(needy_workers(true)), "employment", "random_need"),
        "employment and random_need installed together"
    );
}

/// Sets seller B's (entity 3) price to 5 on the first tick, in phase `planning`.
fn install_pricer(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("pricer", "planning", |tick| {
        if tick.number() == 1 {
            let mut tx = tick.begin("pricer", None, &[], &[])?;
            tx.set_property(id(3), "price", Value::Integer(5))?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// `world(true)`: household 1 is linked (link 2) to firm 0, price 10; firm 3 asks 20, so a
/// price search does not move the link, until the `pricer` module (listed before
/// `planned_shopping`, in `planning`) cuts it to 5 on the first tick. The search is monthly and
/// finds the one unknown seller at once, moving if the new price is at most the old. With
/// `observer`, `snapshot` (listed last, in `planning`) copies the link's seller to `seen`.
fn searching(observer: bool) -> (Manifest, Vec<econlab_model::Module>) {
    let mut manifest = world(true);
    let mut seller = manifest.initial[0].clone();
    seller.stocks.clear();
    for (name, value) in &mut seller.values {
        if name == "price" {
            *value = Value::Integer(20).into();
        }
    }
    manifest.initial.push(seller);
    let mut seen = manifest.entity_types[2].properties[1].clone();
    seen.name = "seen".to_string();
    manifest.entity_types[2].properties.push(seen);
    let at = manifest
        .modules
        .iter()
        .position(|m| m.id == "planned_shopping")
        .unwrap();
    manifest.modules.insert(at, uses("pricer"));
    let shopping = &mut manifest.modules[at + 1];
    shopping.parameters.extend([
        text("search_period", "month"),
        ("price_search_ppm".to_string(), Value::Integer(1_000_000)),
        ("switch_percent".to_string(), Value::Integer(0)),
    ]);
    if observer {
        let mut snapshot = uses("snapshot");
        snapshot.parameters = vec![
            text("type", "link"),
            text("from", "seller"),
            text("to", "seen"),
            text("every", "month"),
            text("at", "start"),
        ];
        manifest.modules.push(snapshot);
    }
    let mut modules = catalogue();
    modules.push(common::module(
        "pricer",
        vec![],
        vec![],
        vec![],
        install_pricer,
    ));
    (manifest, modules)
}

fn seller(model: &Model, property: &str) -> Value {
    model.world().property(id(2), property).unwrap()
}

#[test]
fn a_search_on_the_months_first_tick_sees_prices_set_earlier_in_that_ticks_planning() {
    let (manifest, modules) = searching(false);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(1).1, None);
    // Seller 3's price 20 is not below 10, so only its cut to 5 can move the link.
    assert_eq!(seller(&model, "seller"), Value::Reference(id(3)));
}

#[test]
fn the_search_runs_in_planning_so_a_later_planning_module_sees_its_result_the_same_tick() {
    let (manifest, modules) = searching(true);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(seller(&model, "seller"), Value::Reference(id(3)));
    assert_eq!(seller(&model, "seen"), Value::Reference(id(3)));
}

fn set(manifest: &mut Manifest, name: &str, value: Value) {
    common::set_parameter(manifest, "planned_shopping", name, value);
}

/// `world(true)` with Decision 2's composition: `planned_spending` (household 1's own mean
/// price 10, alpha 9/10, plan in whole goods) writes `plan` at each month's start, and
/// `planned_shopping` reads it with `plan_scale` 65,536 and `eat`.
fn composed() -> Manifest {
    let mut manifest = world(true);
    for name in ["price", "unpriced"] {
        manifest.entity_types[1]
            .properties
            .push(common::expectations::whole(name, None));
    }
    manifest.initial[1]
        .values
        .push(("price".to_string(), Value::Integer(10).into()));
    let mut spending = uses("planned_spending");
    spending.parameters = vec![
        text("agent", "worker"),
        text("money", "money"),
        text("price", "price"),
        text("plan", "plan"),
        text("unpriced", "unpriced"),
        text("every", "month"),
        text("at", "start"),
        ("alpha_num".to_string(), Value::Integer(9)),
        ("alpha_den".to_string(), Value::Integer(10)),
        ("price_unit".to_string(), Value::Integer(1)),
        ("plan_unit".to_string(), Value::Integer(1)),
    ];
    let at = manifest
        .modules
        .iter()
        .position(|m| m.id == "planned_shopping")
        .unwrap();
    manifest.modules.insert(at, spending);
    set(&mut manifest, "plan_scale", Value::Integer(65_536));
    set(&mut manifest, "eat", Value::Boolean(true));
    manifest
}

/// What `kind` events removed from, and what `sell` events transferred to, household 1.
fn bought_and_eaten(events: &[econlab_kernel::Event]) -> (i64, i64) {
    let (mut bought, mut eaten) = (0, 0);
    for event in events {
        for change in &event.changes {
            match change {
                econlab_kernel::Change::Transferred {
                    to,
                    resource,
                    amount,
                    ..
                } if event.info.kind == "sell" && *to == id(1) && resource == "bread" => {
                    bought += amount;
                }
                econlab_kernel::Change::Removed {
                    entity,
                    resource,
                    amount,
                } if event.info.kind == "consume" && *entity == id(1) && resource == "bread" => {
                    eaten += amount;
                }
                _ => {}
            }
        }
    }
    (bought, eaten)
}

#[test]
fn households_eat_what_they_buy_of_a_planned_spending_plan_and_money_is_conserved() {
    let mut model = Model::start(composed(), &catalogue()).unwrap();
    let (mut bought, mut eaten) = (0, 0);
    let mut plan = 0;
    for day in 1..=21 {
        model.step().unwrap();
        let events = model.take_events();
        assert!(
            !events
                .iter()
                .any(|e| e.info.kind == "hire" || e.info.kind == "reprice"),
            "day {day}"
        );
        let (day_bought, day_eaten) = bought_and_eaten(&events);
        assert_eq!(
            day_bought, day_eaten,
            "day {day}: bought goods are eaten the same tick"
        );
        bought += day_bought;
        eaten += day_eaten;
        let world = model.world();
        assert_eq!(world.stock(id(1), "bread"), Ok(0), "day {day}");
        assert_eq!(
            number(world, id(0), "money") + number(world, id(1), "money"),
            400,
            "day {day}"
        );
        if day == 1 {
            plan = number(world, id(1), "plan");
        }
    }
    // Money 300 at price 10 is z = 30 goods, so the plan is 30^0.9 = 21.35 goods in units of
    // 1/65,536; a month buys that many whole goods, or one more.
    let expected = 30f64.powf(0.9) * 65_536.0;
    assert!(
        (plan as f64 - expected).abs() <= expected * 1e-9 + 1.0,
        "plan {plan}"
    );
    let goods = plan / 65_536;
    assert!(
        bought == goods || bought == goods + 1,
        "bought {bought}, plan {plan}"
    );
    assert_eq!(eaten, bought);
}

/// A household with plan 210 a month (more than seller 0 holds, so it falls short) linked to
/// firm 0; firm 3 holds 100 goods and is unknown. Quantity search at month starts only, with
/// the shortfalls summed in the link's `total`.
fn short_of_goods() -> Manifest {
    let mut manifest = world(true);
    manifest.initial[1]
        .values
        .retain(|(name, _)| name != "plan");
    manifest.initial[1]
        .values
        .push(("plan".to_string(), Value::Integer(210).into()));
    let mut seller = manifest.initial[0].clone();
    seller.stocks = vec![("bread".to_string(), 100)];
    manifest.initial.push(seller);
    for name in ["short", "total"] {
        manifest.entity_types[2]
            .properties
            .push(common::expectations::whole(name, None));
    }
    set(
        &mut manifest,
        "search_period",
        Value::String("month".into()),
    );
    set(
        &mut manifest,
        "quantity_search_ppm",
        Value::Integer(1_000_000),
    );
    set(&mut manifest, "shortfall", Value::String("short".into()));
    set(
        &mut manifest,
        "shortfall_sum",
        Value::String("total".into()),
    );
    manifest
}

fn link_seller(model: &Model) -> Value {
    model.world().property(id(2), "seller").unwrap()
}

#[test]
fn the_quantity_search_moves_a_link_only_on_a_months_first_tick() {
    let mut model = Model::start(short_of_goods(), &catalogue()).unwrap();
    // Firm 0 has 5 goods and makes 3 a day against 10 asked, so the shortfall grows every day,
    // and a search on any other tick would move the link; it stays until the next month starts.
    assert_eq!(model.step_days(21).1, None);
    assert_eq!(link_seller(&model), Value::Reference(id(0)));
    assert!(number(model.world(), id(2), "total") > 0);
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(link_seller(&model), Value::Reference(id(3)));
}

fn install_closer(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("closer", "planning", |tick| {
        if tick.number() == 2 {
            let mut tx = tick.begin("closer", None, &[], &[])?;
            tx.set_status(id(0), econlab_kernel::Status::Inactive)?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn the_link_top_up_runs_every_day_not_only_on_a_months_first_tick() {
    let mut manifest = short_of_goods();
    let at = manifest
        .modules
        .iter()
        .position(|m| m.id == "planned_shopping")
        .unwrap();
    manifest.modules.insert(at, uses("closer"));
    let mut modules = catalogue();
    modules.push(common::module(
        "closer",
        vec![],
        vec![],
        vec![],
        install_closer,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(link_seller(&model), Value::Reference(id(0)));
    // Firm 0 closes on day 2; the top-up reuses its dead link for firm 3 that same day.
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(link_seller(&model), Value::Reference(id(3)));
}

#[test]
fn planned_shopping_refuses_a_missing_required_parameter() {
    assert!(Model::start(short_of_goods(), &catalogue()).is_ok());
    for name in ["visits", "plan", "plan_period", "link"] {
        let mut manifest = short_of_goods();
        let shopping = manifest
            .modules
            .iter_mut()
            .find(|m| m.id == "planned_shopping")
            .unwrap();
        shopping.parameters.retain(|(known, _)| known != name);
        let error = refusal(manifest);
        assert!(
            matches!(&error, ManifestError::MissingParameter { module, parameter }
                if module == "planned_shopping" && parameter == name),
            "{name}: {error:?}"
        );
    }
}

#[test]
fn planned_shopping_refuses_a_shortfall_sum_without_a_search_period() {
    let mut manifest = short_of_goods();
    manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "planned_shopping")
        .unwrap()
        .parameters
        .retain(|(name, _)| name != "search_period");
    // The same world with `search_period` starts (above).
    let error = format!("{:?}", refusal(manifest));
    assert!(error.contains("shortfall_sum"), "{error}");
}

#[test]
fn planned_shopping_refuses_a_search_weight_offset_that_is_negative_or_lacks_a_search_weight() {
    let offset_world = |offset: i64, weighted: bool| {
        let mut manifest = short_of_goods();
        manifest.entity_types[0]
            .properties
            .push(common::expectations::whole("weight", None));
        if weighted {
            set(
                &mut manifest,
                "search_weight",
                Value::String("weight".into()),
            );
        }
        set(
            &mut manifest,
            "search_weight_offset",
            Value::Integer(offset),
        );
        manifest
    };
    // The same world with an offset of 0 or more and a `search_weight` starts.
    for offset in [0, 1] {
        assert!(Model::start(offset_world(offset, true), &catalogue()).is_ok());
    }

    let error = format!("{:?}", refusal(offset_world(1, false)));
    assert!(
        error.contains("search_weight_offset")
            && error.contains("needs the parameter search_weight"),
        "{error}"
    );
    let error = format!("{:?}", refusal(offset_world(-1, true)));
    assert!(error.contains("search_weight_offset"), "{error}");
}

#[test]
fn planned_shopping_refuses_a_producer_price_that_may_be_zero() {
    let mut manifest = world(true);
    let price = manifest.entity_types[0]
        .properties
        .iter_mut()
        .find(|p| p.name == "price")
        .unwrap();
    price.value_type = ValueType::Integer {
        min: Some(0),
        max: None,
    };
    let error = format!("{:?}", refusal(manifest));
    assert!(
        error.contains("price") && error.contains("minimum"),
        "{error}"
    );
}

#[test]
fn without_a_search_option_a_household_never_moves_to_a_cheaper_unknown_seller() {
    let mut manifest = world(true);
    let mut cheaper = manifest.initial[0].clone();
    cheaper.stocks = vec![("bread".to_string(), 100)];
    for (name, value) in &mut cheaper.values {
        if name == "price" {
            *value = Value::Integer(5).into();
        }
    }
    manifest.initial.push(cheaper);
    // The world starts, with the household linked to firm 0 (price 10) and firm 3 (price 5)
    // unknown; `known` is 1 and no search option is given.
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(model.step_days(5).1, None);
    assert_eq!(link_seller(&model), Value::Reference(id(0)));
}

#[test]
fn planned_shopping_has_no_switch_ppm_hiring_or_labour_parameter() {
    for (name, value) in [
        ("switch_ppm", Value::Integer(0)),
        ("hiring", Value::String("hiring".into())),
        ("labour", Value::String("labour".into())),
    ] {
        let mut manifest = world(true);
        set(&mut manifest, name, value);
        let error = refusal(manifest);
        assert!(
            matches!(&error, ManifestError::UnknownParameter { module, parameter }
                if module == "planned_shopping" && parameter == name),
            "{name}: {error:?}"
        );
    }
}

#[test]
fn planned_shopping_runs_with_weighted_replacement_requests_and_fallbacks() {
    let mut manifest = short_of_goods();
    for name in ["weight", "asked"] {
        manifest.entity_types[0]
            .properties
            .push(common::expectations::whole(name, None));
    }
    manifest.entity_types[1]
        .properties
        .push(common::expectations::whole("fallbacks", None));
    for (name, value) in [
        ("search_weight", Value::String("weight".into())),
        ("requested", Value::String("asked".into())),
        ("fallbacks", Value::String("fallbacks".into())),
        ("replacement", Value::Boolean(true)),
        ("uniform_replacement", Value::Boolean(true)),
    ] {
        set(&mut manifest, name, value);
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let total = |model: &Model| -> i64 {
        [0, 1, 3]
            .map(|n| number(model.world(), id(n), "money"))
            .iter()
            .sum()
    };
    let before = total(&model);
    assert_eq!(model.step_days(1).1, None);
    // Plan 210 a 21-day month is 10 goods a day; the one linked seller is asked for all 10
    // (the household's 300 buys 30), and the unlinked firm 3 for none.
    assert_eq!(number(model.world(), id(0), "asked"), 10);
    assert_eq!(number(model.world(), id(3), "asked"), 0);
    assert_eq!(model.step_days(4).1, None);
    assert_eq!(total(&model), before);
}

#[test]
fn planned_shopping_writes_the_units_each_producer_sold_this_tick_and_zero_when_unvisited() {
    let mut manifest = short_of_goods();
    for name in ["asked", "sold"] {
        manifest.entity_types[0]
            .properties
            .push(common::expectations::whole(name, None));
    }
    set(&mut manifest, "requested", Value::String("asked".into()));
    set(&mut manifest, "sold", Value::String("sold".into()));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let money_before = number(model.world(), id(1), "money");
    assert_eq!(model.step_days(1).1, None);
    let world = model.world();
    // Plan 210 a 21-day month is 10 goods a day, all asked of the linked firm 0. It holds
    // 5 goods and makes 3 hours' worth, so it can sell 8 of the 10, at price 10.
    assert_eq!(number(world, id(0), "asked"), 10);
    assert_eq!(number(world, id(0), "sold"), 8);
    assert_eq!(money_before - number(world, id(1), "money"), 80);
    // The unlinked firm 3 is not visited.
    assert_eq!(number(world, id(3), "sold"), 0);
}

#[test]
fn planned_shopping_refuses_a_sold_property_that_is_requested_or_the_price() {
    let sold_world = |sold: &str| {
        let mut manifest = short_of_goods();
        manifest.entity_types[0]
            .properties
            .push(common::expectations::whole("asked", None));
        set(&mut manifest, "requested", Value::String("asked".into()));
        set(&mut manifest, "sold", Value::String(sold.into()));
        manifest
    };
    // A distinct property starts (the world is otherwise valid).
    let mut valid = sold_world("asked");
    valid.entity_types[0]
        .properties
        .push(common::expectations::whole("sold", None));
    set(&mut valid, "sold", Value::String("sold".into()));
    assert!(Model::start(valid, &catalogue()).is_ok());
    for name in ["asked", "price"] {
        let error = format!("{:?}", refusal(sold_world(name)));
        assert!(error.contains("sold"), "{name}: {error}");
    }
}

#[test]
fn a_producer_that_sold_yesterday_and_is_not_bought_from_today_reads_zero_sold() {
    let mut manifest = short_of_goods();
    manifest.entity_types[0]
        .properties
        .push(common::expectations::whole("sold", None));
    set(&mut manifest, "sold", Value::String("sold".into()));
    // The household's 80 money buys 8 goods on day 1 and nothing after.
    manifest.initial[1]
        .values
        .retain(|(name, _)| name != "money");
    manifest.initial[1]
        .values
        .push(("money".to_string(), Value::Integer(80).into()));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(number(model.world(), id(0), "sold"), 8);
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(number(model.world(), id(0), "sold"), 0);
}

/// `world(true)` with `known` 2 and household 1 linked to three firms: 0 (link 2), 3 (link 5)
/// and 4 (link 6).
fn three_links_known_two() -> Manifest {
    let mut manifest = world(true);
    for _ in 0..2 {
        let firm = manifest.initial[0].clone();
        manifest.initial.push(firm);
    }
    for firm in [3, 4] {
        manifest.initial.push(econlab_model::EntityGroup {
            entity_type: "link".to_string(),
            count: 1,
            values: vec![
                ("buyer".to_string(), Value::Reference(id(1)).into()),
                ("seller".to_string(), Value::Reference(id(firm)).into()),
            ],
            stocks: vec![],
        });
    }
    set(&mut manifest, "known", Value::Integer(2));
    manifest
}

#[test]
fn a_household_with_more_links_than_known_ends_the_surplus_and_keeps_known_of_its_sellers() {
    let mut model = Model::start(three_links_known_two(), &catalogue()).unwrap();
    let links = [id(2), id(5), id(6)];
    let sellers: Vec<_> = links
        .iter()
        .map(|l| model.world().property(*l, "seller").unwrap())
        .collect();
    assert_eq!(
        sellers,
        [id(0), id(3), id(4)].map(Value::Reference),
        "setup: three links to three firms"
    );
    assert_eq!(model.step_days(1).1, None);
    let world = model.world();
    let kept: Vec<_> = links
        .iter()
        .filter(|l| world.status(**l) == Ok(econlab_kernel::Status::Active))
        .collect();
    assert_eq!(kept.len(), 2, "the household keeps exactly `known` links");
    for link in kept {
        let seller = world.property(*link, "seller").unwrap();
        assert!(
            sellers.contains(&seller),
            "a kept link is to a seller it knew"
        );
    }
}

/// Firms 0 to 2 and `households` unemployed households (ids 3 onwards), each linked to the
/// first `links` firms, with `known` as given.
fn crowd(households: u64, links: u64, known: i64) -> Manifest {
    let mut manifest = world(true);
    let mut household = manifest.initial[1].clone();
    household.values.retain(|(name, _)| name != "employer");
    household.count = u32::try_from(households).unwrap();
    let firm = manifest.initial[0].clone();
    manifest.initial = vec![econlab_model::EntityGroup { count: 3, ..firm }, household];
    for buyer in 3..3 + households {
        for firm in 0..links {
            manifest.initial.push(econlab_model::EntityGroup {
                entity_type: "link".to_string(),
                count: 1,
                values: vec![
                    ("buyer".to_string(), Value::Reference(id(buyer)).into()),
                    ("seller".to_string(), Value::Reference(id(firm)).into()),
                ],
                stocks: vec![],
            });
        }
    }
    set(&mut manifest, "known", Value::Integer(known));
    manifest
}

/// The (buyer, seller) of every active link after one day.
fn links_after_a_day(manifest: Manifest) -> Vec<(Value, Value)> {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(model.step_days(1).1, None);
    let world = model.world();
    world
        .living("link")
        .filter(|l| world.status(*l) == Ok(econlab_kernel::Status::Active))
        .map(|l| {
            (
                world.property(l, "buyer").unwrap(),
                world.property(l, "seller").unwrap(),
            )
        })
        .collect()
}

#[test]
fn over_300_households_with_three_links_and_known_two_each_seller_is_kept_about_200_times() {
    let kept = links_after_a_day(crowd(300, 3, 2));
    assert_eq!(kept.len(), 600);
    for firm in 0..3 {
        let times = kept
            .iter()
            .filter(|(_, seller)| *seller == Value::Reference(id(firm)))
            .count();
        assert!(
            times.abs_diff(200) <= 30,
            "seller {firm} kept {times} times"
        );
    }
}

#[test]
fn the_seller_kept_under_known_one_is_among_those_kept_under_known_two_on_the_same_seed() {
    let one = links_after_a_day(crowd(300, 3, 1));
    let two = links_after_a_day(crowd(300, 3, 2));
    assert_eq!((one.len(), two.len()), (300, 600));
    for link in &one {
        assert!(
            two.contains(link),
            "{link:?} kept at known 1 but not at known 2"
        );
    }
}

#[test]
fn a_household_with_exactly_known_links_gives_no_search_event() {
    let searched = |links| {
        let mut model = Model::start(crowd(1, links, 2), &catalogue()).unwrap();
        model.step().unwrap();
        model.take_events().iter().any(|e| e.info.kind == "search")
    };
    // The control: a surplus link is ended by a `search` transaction.
    assert!(searched(3));
    assert!(!searched(2));
}
