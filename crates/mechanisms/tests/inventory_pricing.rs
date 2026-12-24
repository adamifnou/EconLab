//! The module `inventory_pricing`: a firm short of stock hires; one with plenty does not.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::employment::MONTH;
use common::number;
use common::population::id;
use common::pricing::{Firm, world, world_with_workers};

/// Firms 0 to 2 hold 24, 25 and 100 against expected demand 100, all priced above the upper bound.
fn vacancies_by_tick(ticks: u64) -> Vec<Vec<i64>> {
    let firms = [24, 25, 100].map(|inventory| Firm {
        inventory,
        price: 115,
    });
    let mut model = Model::start(world(&firms), &catalogue()).unwrap();
    (0..ticks)
        .map(|_| {
            model.step().unwrap();
            (0..3)
                .map(|firm| number(model.world(), id(firm), "vacancies"))
                .collect()
        })
        .collect()
}

#[test]
fn a_firm_below_the_lower_band_adds_a_vacancy_on_each_periods_first_tick_and_others_do_not() {
    let vacancies = vacancies_by_tick(2 * MONTH);
    for (tick, row) in vacancies.iter().enumerate() {
        let periods_started = tick as i64 / MONTH as i64 + 1;
        assert_eq!(
            row[0], periods_started,
            "firm 0 vacancies after tick {tick}"
        );
        assert_eq!(row[1], 0, "firm 1 (i = 25) after tick {tick}");
        assert_eq!(row[2], 0, "firm 2 (i = 100) after tick {tick}");
    }
}

#[test]
fn a_firm_above_the_upper_band_unlinks_one_worker_on_each_periods_first_tick() {
    // Firm 0 (i = 101) has three workers, firm 1 (i = 50) one, firm 2 (i = 101) none.
    let firms = [101, 50, 101].map(|inventory| Firm {
        inventory,
        price: 102,
    });
    let manifest = world_with_workers(&firms, &[0, 0, 0, 1]);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let linked = |model: &Model, firm: u64| {
        common::of_type(model.world(), "worker")
            .into_iter()
            .filter(|worker| {
                model.world().property(*worker, "employer").unwrap() == Value::Reference(id(firm))
            })
            .count()
    };
    let mut counts = vec![];
    for _ in 0..2 * MONTH {
        model.step().unwrap();
        counts.push([linked(&model, 0), linked(&model, 1)]);
    }
    assert_eq!(counts[0], [2, 1], "after the first tick");
    assert_eq!(
        counts[MONTH as usize - 1],
        [2, 1],
        "end of the first period"
    );
    assert_eq!(
        counts[MONTH as usize],
        [1, 1],
        "after the second period's first tick"
    );
    assert_eq!(counts[2 * MONTH as usize - 1], [1, 1]);
}

#[test]
fn a_firm_below_the_band_raises_its_price_only_below_the_upper_bound() {
    // Firms 0 to 19: i = 24, p = 114 (may raise). Firms 20 to 22: i = 24, p = 115 (may not).
    // Firm 23: i = 50, inside the band, p = 114 (not considered).
    let mut firms: Vec<Firm> = (0..20)
        .map(|_| Firm {
            inventory: 24,
            price: 114,
        })
        .collect();
    firms.extend((0..3).map(|_| Firm {
        inventory: 24,
        price: 115,
    }));
    firms.push(Firm {
        inventory: 50,
        price: 114,
    });
    let mut manifest = world(&firms);
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "raise_ppm",
        Value::Integer(1_000_000),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.step().unwrap();
    let read = |firm: u64, name: &str| number(model.world(), id(firm), name);
    let raised: Vec<i64> = (0..20).map(|firm| read(firm, "price")).collect();
    assert!(raised.iter().all(|p| (114..=228).contains(p)), "{raised:?}");
    assert!(
        raised.iter().any(|p| *p > 114),
        "no firm raised: {raised:?}"
    );
    for firm in 20..23 {
        assert_eq!(read(firm, "price"), 115, "firm {firm} above the bound");
        assert_eq!(read(firm, "vacancies"), 1, "firm {firm} still hires");
    }
    assert_eq!(read(23, "price"), 114, "a firm inside the band");
    assert_eq!(read(23, "vacancies"), 0);
}

#[test]
fn a_firm_above_the_band_cuts_its_price_only_above_the_lower_bound() {
    // i = 101 above the band: 20 firms at p = 103 and 10 at p = 110 may cut, 3 at p = 102 may not.
    let prices = [(20, 103), (10, 110), (3, 102)];
    let firms: Vec<Firm> = prices
        .iter()
        .flat_map(|(count, price)| {
            (0..*count).map(|_| Firm {
                inventory: 101,
                price: *price,
            })
        })
        .collect();
    let mut manifest = world(&firms);
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "cut_ppm",
        Value::Integer(999_999),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.step().unwrap();
    let now = |firm: u64| number(model.world(), id(firm), "price");
    for (range, start) in [(0..20, 103), (20..30, 110)] {
        let after: Vec<i64> = range.map(now).collect();
        assert!(after.iter().all(|p| (1..=start).contains(p)), "{after:?}");
        assert!(
            after.iter().any(|p| *p < start),
            "none cut from {start}: {after:?}"
        );
    }
    for firm in 30..33 {
        assert_eq!(now(firm), 102, "firm {firm} is not above the lower bound");
    }
}

#[test]
fn a_cut_never_takes_the_price_below_one() {
    // With a wage of 1 any price may cut: 20 firms at p = 1 must stay there, 20 at p = 3 fall.
    let firms: Vec<Firm> = [1, 3]
        .iter()
        .flat_map(|price| {
            (0..20).map(|_| Firm {
                inventory: 101,
                price: *price,
            })
        })
        .collect();
    let mut manifest = world(&firms);
    for group in &mut manifest.initial {
        group.values.retain(|(name, _)| name != "wage");
        group
            .values
            .push(("wage".to_string(), Value::Integer(1).into()));
    }
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "cut_ppm",
        Value::Integer(999_999),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for month in 0..4 {
        for _ in 0..MONTH {
            model.step().unwrap();
        }
        let prices: Vec<i64> = (0..40)
            .map(|firm| number(model.world(), id(firm), "price"))
            .collect();
        assert!(prices.iter().all(|p| *p >= 1), "month {month}: {prices:?}");
    }
    let lowest = (20..40)
        .map(|firm| number(model.world(), id(firm), "price"))
        .min()
        .unwrap();
    assert!(lowest < 3, "no firm cut from 3");
}

/// Firms 0 to 4 below the band (p = 114), 5 to 9 above it (p = 110) with three workers each.
fn mixed(seed: u64) -> econlab_model::Manifest {
    let firms: Vec<Firm> = (0..10)
        .map(|firm| Firm {
            inventory: if firm < 5 { 24 } else { 101 },
            price: if firm < 5 { 114 } else { 110 },
        })
        .collect();
    let employers: Vec<u64> = (5..10).flat_map(|firm| [firm; 3]).collect();
    let mut manifest = world_with_workers(&firms, &employers);
    manifest.seed = seed;
    for (name, limit) in [("raise_ppm", 1_000_000), ("cut_ppm", 999_999)] {
        common::set_parameter(
            &mut manifest,
            "inventory_pricing",
            name,
            Value::Integer(limit),
        );
    }
    manifest
}

#[test]
fn each_raise_draws_a_fresh_step() {
    // A wage so high that the upper bound is out of reach, and a price of 1,000,000.
    let mut manifest = world(&[Firm {
        inventory: 24,
        price: 1_000_000,
    }]);
    for group in &mut manifest.initial {
        group.values.retain(|(name, _)| name != "wage");
        group
            .values
            .push(("wage".to_string(), Value::Integer(1_000_000_000_000).into()));
    }
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "raise_ppm",
        Value::Integer(100_000),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let mut before = 1_000_000;
    let mut steps = std::collections::BTreeSet::new();
    for _ in 0..8 {
        for _ in 0..MONTH {
            model.step().unwrap();
        }
        let price = number(model.world(), id(0), "price");
        // The step as a share of the price, in parts per million.
        steps.insert((price - before) * 1_000_000 / before);
        before = price;
    }
    assert!(steps.iter().all(|s| (0..=100_000).contains(s)), "{steps:?}");
    assert!(steps.len() >= 4, "steps repeat: {steps:?}");
}

#[test]
fn the_same_seed_gives_the_same_prices_vacancies_and_employers_and_another_seed_differs() {
    let run = |seed| {
        let mut model = Model::start(mixed(seed), &catalogue()).unwrap();
        for _ in 0..3 * MONTH {
            model.step().unwrap();
        }
        common::observe(&model)
    };
    let first = run(1);
    assert_eq!(run(1), first);
    assert!((2..20).any(|seed| run(seed) != first));
}

#[test]
fn a_run_saved_and_loaded_mid_period_matches_an_unbroken_run_across_the_next_boundary() {
    let mut whole = Model::start(mixed(1), &catalogue()).unwrap();
    let mut split = Model::start(mixed(1), &catalogue()).unwrap();
    for _ in 0..MONTH + 10 {
        split.step().unwrap();
    }
    let mut loaded = Model::load(&split.save().unwrap(), &catalogue()).unwrap();
    for _ in 0..MONTH + 10 {
        whole.step().unwrap();
    }
    assert_eq!(common::observe(&loaded), common::observe(&whole));
    for tick in 0..2 * MONTH {
        whole.step().unwrap();
        loaded.step().unwrap();
        assert_eq!(
            common::observe(&loaded),
            common::observe(&whole),
            "tick {tick} after the save"
        );
    }
}

/// Lifts every firm's expected demand to 1000 on tick 10, so each goes below the band (i = 50)
/// from the start of period 2.
fn install_demand_jump(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("jump", "policy", |tick| {
        if tick.number() != 10 {
            return Ok(());
        }
        let mut tx = tick.begin("jump", None, &[], &[])?;
        for firm in 0..20 {
            tx.set_property(id(firm), "demand", Value::Integer(1_000))?;
        }
        common::finish(tx)?;
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_vacancy_opened_at_a_period_start_raises_the_wage_a_period_later_when_vacancy_wage_is_listed_first()
 {
    let firms: Vec<Firm> = (0..20)
        .map(|_| Firm {
            inventory: 50,
            price: 115,
        })
        .collect();
    let mut manifest = world(&firms);
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    let mut property = kind.properties[0].clone();
    property.name = "full_periods".to_string();
    kind.properties.push(property);
    let mut wage = common::uses("vacancy_wage");
    wage.parameters = vec![
        ("firm".to_string(), Value::String("firm".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("at".to_string(), Value::String("start".to_string())),
        ("delta_ppm".to_string(), Value::Integer(500_000)),
        ("gamma".to_string(), Value::Integer(100)),
    ];
    manifest.modules.insert(manifest.modules.len() - 1, wage);
    manifest.modules.push(common::uses("jump"));
    let mut modules = catalogue();
    modules.push(common::module(
        "jump",
        vec![],
        vec![],
        vec![],
        install_demand_jump,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    let mut wages = vec![];
    for _ in 0..3 {
        for _ in 0..MONTH {
            model.step().unwrap();
        }
        wages.push(
            (0..20)
                .map(|firm| number(model.world(), id(firm), "wage"))
                .collect::<Vec<_>>(),
        );
    }
    let start = common::pricing::WAGE;
    assert!(
        wages[0].iter().all(|w| *w == start),
        "period 1: {:?}",
        wages[0]
    );
    // The vacancy opened on period 2's first tick is not yet read by vacancy_wage.
    assert!(
        wages[1].iter().all(|w| *w == start),
        "period 2: {:?}",
        wages[1]
    );
    assert!(
        wages[2].iter().all(|w| (start..=start * 3 / 2).contains(w)),
        "period 3: {:?}",
        wages[2]
    );
    assert!(
        wages[2].iter().any(|w| *w > start),
        "no wage rose in period 3"
    );
}

#[test]
fn a_firm_exactly_at_the_upper_band_keeps_its_worker_and_its_price_while_one_just_above_loses_both()
{
    // Firms 0 to 2 hold 25, 100 and 101 against demand 100, price 115 (a cut is allowed), and each
    // has one worker (entities 3 to 5). The cut step may be as large as the price.
    let firms = [25, 100, 101].map(|inventory| Firm {
        inventory,
        price: 115,
    });
    let mut manifest = world_with_workers(&firms, &[0, 1, 2]);
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "cut_ppm",
        Value::Integer(999_999),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..3 * MONTH {
        model.step().unwrap();
        for firm in 0..2 {
            assert_eq!(number(model.world(), id(firm), "price"), 115, "firm {firm}");
            assert_eq!(
                model.world().property(id(firm + 3), "employer").unwrap(),
                Value::Reference(id(firm)),
                "firm {firm}'s worker"
            );
        }
    }
    // The control: the firm just above the band did lose its worker.
    assert_eq!(
        model.world().property(id(5), "employer").unwrap(),
        Value::Null
    );
}

#[test]
fn the_worker_a_firm_above_the_band_unlinks_is_one_of_its_own_picked_at_random() {
    // Thirty firms above the band, each with four workers: firm f's are entities 30 + 4f to 33 + 4f.
    let firms = vec![
        Firm {
            inventory: 101,
            price: 102
        };
        30
    ];
    let employers: Vec<u64> = (0..30).flat_map(|firm| [firm; 4]).collect();
    let mut model = Model::start(world_with_workers(&firms, &employers), &catalogue()).unwrap();
    model.step().unwrap();
    let mut picked = vec![];
    for firm in 0..30u64 {
        let unlinked: Vec<u64> = (0..4)
            .filter(|n| {
                model
                    .world()
                    .property(id(30 + 4 * firm + n), "employer")
                    .unwrap()
                    == Value::Null
            })
            .collect();
        assert_eq!(unlinked.len(), 1, "firm {firm}");
        for n in 0..4 {
            if unlinked[0] != n {
                assert_eq!(
                    model
                        .world()
                        .property(id(30 + 4 * firm + n), "employer")
                        .unwrap(),
                    Value::Reference(id(firm)),
                    "firm {firm}'s worker {n}"
                );
            }
        }
        picked.push(unlinked[0]);
    }
    for n in 0..4 {
        assert!(picked.contains(&n), "worker {n} never picked: {picked:?}");
    }
}

type Change = dyn Fn(&mut econlab_model::Manifest);

#[test]
fn it_refuses_a_missing_null_or_end_at_and_bands_or_bounds_the_wrong_way_round() {
    let cases: [(&str, &Change); 5] = [
        ("at omitted", &|m| {
            m.modules[1].parameters.retain(|(name, _)| name != "at");
        }),
        ("at null", &|m| {
            common::set_parameter(m, "inventory_pricing", "at", Value::Null);
        }),
        ("at end", &|m| {
            common::set_parameter(
                m,
                "inventory_pricing",
                "at",
                Value::String("end".to_string()),
            );
        }),
        ("lower band above upper", &|m| {
            common::set_parameter(
                m,
                "inventory_pricing",
                "lower_band_ppm",
                Value::Integer(1_000_001),
            );
        }),
        ("lower bound above upper", &|m| {
            common::set_parameter(
                m,
                "inventory_pricing",
                "lower_bound_ppm",
                Value::Integer(1_150_001),
            );
        }),
    ];
    for (case, change) in cases {
        let mut manifest = world(&[Firm {
            inventory: 24,
            price: 115,
        }]);
        assert_eq!(manifest.modules[1].id, "inventory_pricing");
        change(&mut manifest);
        match Model::start(manifest, &catalogue()).err() {
            Some(econlab_model::ManifestError::Install { module, .. }) => {
                assert_eq!(module, "inventory_pricing", "{case}");
            }
            other => panic!("{case}: {other:?}"),
        }
    }
}

#[test]
fn it_refuses_a_cut_step_of_a_whole_price_and_accepts_one_part_per_million_less() {
    let start = |cut: i64| {
        let mut manifest = world(&[Firm {
            inventory: 24,
            price: 115,
        }]);
        common::set_parameter(
            &mut manifest,
            "inventory_pricing",
            "cut_ppm",
            Value::Integer(cut),
        );
        Model::start(manifest, &catalogue()).err()
    };
    assert!(start(999_999).is_none());
    match start(1_000_000) {
        Some(econlab_model::ManifestError::Install { module, reason }) => {
            assert_eq!(module, "inventory_pricing");
            assert!(reason.contains("cut_ppm"), "{reason}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_price_and_output_too_large_to_compare_stop_the_run_with_an_error_not_a_panic() {
    let mut manifest = world(&[Firm {
        inventory: 24,
        price: i64::MAX / 2,
    }]);
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "output",
        Value::Integer(i64::MAX / 2),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert!(model.step().is_err());
}

#[test]
fn bread_and_money_summed_over_every_entity_never_change_over_several_months() {
    let mut model = Model::start(mixed(3), &catalogue()).unwrap();
    let totals = |model: &Model| {
        let world = model.world();
        let bread: i64 = world
            .entity_ids()
            .map(|entity| world.stock(entity, "bread").unwrap_or(0))
            .sum();
        let money: i64 = world
            .entity_ids()
            .map(|entity| match world.property(entity, "money") {
                Ok(Value::Integer(n)) => n,
                _ => 0,
            })
            .sum();
        (bread, money)
    };
    let before = totals(&model);
    assert_eq!(before.0, 5 * 24 + 5 * 101);
    assert!(before.1 > 0);
    for _ in 0..4 * MONTH {
        model.step().unwrap();
        assert_eq!(totals(&model), before);
    }
}

/// One firm above the band with three workers, then (if `with_neighbour`) a firm below the band
/// with other stock, price and wage, after it. Returns firm 0's price, vacancies and employed
/// worker count at each tick.
fn firm_zero_trace(with_neighbour: bool) -> Vec<(i64, i64, usize)> {
    let mut firms = vec![Firm {
        inventory: 101,
        price: 110,
    }];
    if with_neighbour {
        firms.push(Firm {
            inventory: 5,
            price: 7_777,
        });
    }
    let mut manifest = world_with_workers(&firms, &[0, 0, 0]);
    manifest.seed = 11;
    for (name, limit) in [("raise_ppm", 1_000_000), ("cut_ppm", 999_999)] {
        common::set_parameter(
            &mut manifest,
            "inventory_pricing",
            name,
            Value::Integer(limit),
        );
    }
    if with_neighbour {
        let neighbour = &mut manifest.initial[1];
        neighbour.values.retain(|(name, _)| name != "wage");
        neighbour
            .values
            .push(("wage".to_string(), Value::Integer(12_345).into()));
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    (0..4 * MONTH)
        .map(|_| {
            model.step().unwrap();
            let world = model.world();
            let employed = world
                .living("worker")
                .filter(|worker| world.property(*worker, "employer") == Ok(Value::Reference(id(0))))
                .count();
            (
                number(world, id(0), "price"),
                number(world, id(0), "vacancies"),
                employed,
            )
        })
        .collect()
}

#[test]
fn a_firms_price_vacancies_and_workers_do_not_depend_on_another_firm_in_the_world() {
    let alone = firm_zero_trace(false);
    assert_eq!(alone, firm_zero_trace(true));
    // The comparison is not vacuous: firm 0 cut its price and fired.
    assert!(alone.last().unwrap().0 < 110);
    assert!(alone.last().unwrap().2 < 3);
}
