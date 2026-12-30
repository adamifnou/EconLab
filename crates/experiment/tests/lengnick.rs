//! The Lengnick (2013) docking inputs: `docs/docking/lengnick-2013/ic1.json` starts at paper
//! size in the state protocol section 6.1 (IC-1) gives, in the scales of section 8.1.

use std::collections::BTreeSet;

use econlab_experiment::{Experiment, ModuleOverride, Override};
use econlab_kernel::{EntityId, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

const UNIT: i64 = 1_000_000_000;
const GOOD: i64 = 1_000;
const HOUSEHOLDS: usize = 1_000;
const FIRMS: usize = 100;

#[test]
fn ic1_manifest_loads_at_paper_size_and_starts_in_the_protocol_state() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013/ic1.json"
    );
    let text = std::fs::read_to_string(path).expect("ic1.json exists");
    let manifest = Manifest::from_text(&text).expect("manifest file");
    let model = Model::start(manifest, &catalogue()).expect("ic1 starts");
    let world = model.world();
    let whole = |id: EntityId, name: &str| match world.property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{name} of {id:?}: {other:?}"),
    };

    let households: Vec<EntityId> = world.living("household").collect();
    let firms: Vec<EntityId> = world.living("firm").collect();
    assert_eq!(households.len(), HOUSEHOLDS);
    assert_eq!(firms.len(), FIRMS);

    let mut workers = vec![0; FIRMS];
    let mut employer_at = vec![0; HOUSEHOLDS];
    for (i, &h) in households.iter().enumerate() {
        assert_eq!(whole(h, "money"), 100 * UNIT);
        assert_eq!(whole(h, "reservation_wage"), 60 * UNIT);
        assert_eq!(world.property(h, "jobless"), Ok(Value::Boolean(false)));
        let Ok(Value::Reference(employer)) = world.property(h, "employer") else {
            panic!("{h:?} is not employed");
        };
        employer_at[i] = firms.iter().position(|f| *f == employer).expect("a firm");
        workers[employer_at[i]] += 1;
    }
    assert_eq!(workers, vec![10; FIRMS]);

    for &f in &firms {
        assert_eq!(whole(f, "wage"), 60 * UNIT);
        assert_eq!(whole(f, "price"), 1_000_000);
        assert_eq!(world.stock(f, "good"), Ok(360 * GOOD));
        // d_old is 600 goods = 600,000 milli-goods, kept by `adaptive_expectations` in hundredths
        // of the observed unit (docs/creating-worlds.md): 60,000,000.
        assert_eq!(whole(f, "d_old"), 600 * GOOD * 100);
        assert_eq!(whole(f, "money"), 60 * UNIT);
        assert_eq!(whole(f, "employees"), 10);
    }

    let mut sellers: Vec<BTreeSet<EntityId>> = vec![BTreeSet::new(); HOUSEHOLDS];
    let mut links = 0;
    for link in world.living("link") {
        let (Ok(Value::Reference(buyer)), Ok(Value::Reference(seller))) = (
            world.property(link, "buyer"),
            world.property(link, "seller"),
        ) else {
            panic!("{link:?} lacks a buyer or a seller");
        };
        assert!(firms.contains(&seller), "{link:?} sells to a non-firm");
        let at = households
            .iter()
            .position(|h| *h == buyer)
            .expect("household");
        assert!(
            sellers[at].insert(seller),
            "{buyer:?} links {seller:?} twice"
        );
        links += 1;
    }
    assert_eq!(links, 7 * HOUSEHOLDS);
    assert!(sellers.iter().all(|s| s.len() == 7));
    // Protocol 6.1: each household gets 7 distinct random sellers. Links per firm then have mean
    // 70 and, by hand, sd about sqrt(1000 x 0.07 x 0.93) = 8.07 (a cyclic spread gives exactly 70).
    let per_firm: Vec<f64> = firms
        .iter()
        .map(|f| sellers.iter().filter(|s| s.contains(f)).count() as f64)
        .collect();
    let cyclic = employer_at.iter().enumerate().all(|(h, f)| *f == h % FIRMS);
    let mean = per_firm.iter().sum::<f64>() / FIRMS as f64;
    let sd = (per_firm.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / FIRMS as f64).sqrt();
    let own = (0..HOUSEHOLDS)
        .filter(|h| sellers[*h].contains(&firms[employer_at[*h]]))
        .count();
    // Protocol 6.1: workers are assigned by a keyed shuffle, so not household h to firm h mod 100.
    assert!(
        sd > 3.0 && own * 5 < HOUSEHOLDS && !cyclic,
        "links per firm sd {sd} (mean {mean}); {own} of {HOUSEHOLDS} households buy from their employer; cyclic workers: {cyclic}"
    );

    let money: i64 = households
        .iter()
        .chain(&firms)
        .map(|id| whole(*id, "money"))
        .sum();
    assert_eq!(money, 106_000 * UNIT);
}

fn ic1() -> Manifest {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013/ic1.json"
    );
    let text = std::fs::read_to_string(path).expect("ic1.json exists");
    Manifest::from_text(&text).expect("manifest file")
}

#[test]
fn ic1_manifest_holds_every_module_of_protocol_section_5_with_table_1_values() {
    let int = Value::Integer;
    let text = |s: &str| Value::String(s.to_string());
    let month = || text("month");
    let start = || text("start");
    // (module, parameter, expected). A row holds when some use of the module sets the parameter
    // to the value. `None` means the parameter is only named, with any text value.
    let table: Vec<(&str, &str, Option<Value>)> = vec![
        // Section 2.1 and 5: money is a fixed stock.
        ("fixed_money", "property", Some(text("money"))),
        // Section 5: production lambda = 3 goods per worker-day = 3,000 milli-goods, one worker-day a batch.
        ("recipe", "labour_per_batch", Some(int(1))),
        ("recipe", "good_per_batch", Some(int(3_000))),
        // Table 1: psi_Price = psi_Quant = 0.25, xi = 1% (switch at most 1% below), n = 7 visits,
        // 95% stop (section 2.3), 7 links (p.105). Section 5: searches monthly (ticket 78), the
        // draw of the new seller proportional to employees (section 2.2, N13). Ticket 82 and
        // the triage in ticket 43: `planned_shopping` replaces `adjusting_prices` (no labour
        // market, no price writes); the quantity search needs the shortfall properties (named only).
        ("planned_shopping", "price_search_ppm", Some(int(250_000))),
        (
            "planned_shopping",
            "quantity_search_ppm",
            Some(int(250_000)),
        ),
        ("planned_shopping", "switch_percent", Some(int(1))),
        ("planned_shopping", "known", Some(int(7))),
        ("planned_shopping", "visits", Some(int(7))),
        ("planned_shopping", "stop_percent", Some(int(95))),
        ("planned_shopping", "search_period", Some(month())),
        ("planned_shopping", "search_weight", Some(text("employees"))),
        ("planned_shopping", "shortfall", None),
        ("planned_shopping", "shortfall_sum", None),
        // Ticket 82, Decision 2: the plan is planned_spending's, covers a month, and is in
        // sub-units of 65,536 per good: 65,536 x plan_unit 1,000 / 1,000 milli-goods per good (section 8.1).
        ("planned_shopping", "plan", None),
        ("planned_shopping", "plan_period", Some(month())),
        ("planned_shopping", "plan_scale", Some(int(65_536))),
        // Ticket 82, Decision 2: households eat what they buy (consume events), no consumption phase.
        ("planned_shopping", "eat", Some(Value::Boolean(true))),
        // Table 1: phi_ = 0.25, phi-bar = 1, price bounds 1.025 and 1.15 times mc, vartheta = 0.02,
        // theta = 0.75; section 2.2: monthly at the month's start; fn 18 and N1: one vacancy;
        // lambda x 21 days = 63,000 milli-goods per worker-month; d_old is the demand.
        ("inventory_pricing", "every", Some(month())),
        ("inventory_pricing", "at", Some(start())),
        // The bands are phi_ = 0.25 and phi-bar = 1 (Table 1) of d_old, which is in hundredths of a
        // milli-good, so each is divided by 100: 250,000 / 100 and 1,000,000 / 100 ppm.
        ("inventory_pricing", "lower_band_ppm", Some(int(2_500))),
        ("inventory_pricing", "upper_band_ppm", Some(int(10_000))),
        ("inventory_pricing", "lower_bound_ppm", Some(int(1_025_000))),
        ("inventory_pricing", "upper_bound_ppm", Some(int(1_150_000))),
        ("inventory_pricing", "raise_ppm", Some(int(20_000))),
        ("inventory_pricing", "cut_ppm", Some(int(20_000))),
        ("inventory_pricing", "adopt_ppm", Some(int(750_000))),
        ("inventory_pricing", "output", Some(int(63_000))),
        ("inventory_pricing", "demand", Some(text("d_old"))),
        // N1 (employment target) and N3 (a fired worker is marked, the link is cut a month later).
        ("inventory_pricing", "target", None),
        ("inventory_pricing", "marked", None),
        // Table 1: delta = 0.019, gamma = 24; N2: the window slides (no reset).
        ("vacancy_wage", "every", Some(month())),
        ("vacancy_wage", "at", Some(start())),
        ("vacancy_wage", "delta_ppm", Some(int(19_000))),
        ("vacancy_wage", "gamma", Some(int(24))),
        // Section 2.4: monthly pay, emergency wage cut (A8).
        ("employment", "every", Some(month())),
        // Protocol amendment 2026-12-28 (A8): the emergency cut lasts the month only; the posted wage stays.
        ("employment", "cut", Some(text("period"))),
        // Table 1: beta = 5 visits, accept the first acceptable wage; pi = 0.1 (A3, section 2.2).
        ("job_search", "every", Some(month())),
        ("job_search", "at", Some(start())),
        ("job_search", "accept", Some(text("first"))),
        ("job_search", "sample", Some(int(5))),
        ("job_search", "on_the_job_ppm", Some(int(100_000))),
        // Table 1: omega cut 10% per month of unemployment (section 2.4).
        ("reservation_wage", "every", Some(month())),
        ("reservation_wage", "cut_pct", Some(int(10))),
        // Table 1: alpha = 0.9, planned monthly (section 2.2) in milli-goods (section 8.1: 1 good =
        // 1,000; price in nanos per milli-good, so price_unit 1,000 per good).
        ("planned_spending", "every", Some(month())),
        ("planned_spending", "at", Some(start())),
        ("planned_spending", "alpha_num", Some(int(9))),
        ("planned_spending", "alpha_den", Some(int(10))),
        ("planned_spending", "price_unit", Some(int(1_000))),
        ("planned_spending", "plan_unit", Some(int(1_000))),
        // Section 2.2: P_h is the mean price of the household's own sellers.
        ("mean_price", "every", Some(month())),
        ("mean_price", "at", Some(start())),
        ("mean_price", "link", None),
        // Ticket 83: households plan after this month's prices and search (A10), so planning phase.
        ("mean_price", "phase", Some(text("planning"))),
        // Table 1: chi = 0.1 buffer, monthly profit pool pro rata to money (section 2.4).
        ("payout", "every", Some(month())),
        ("payout", "buffer_ppm", Some(int(100_000))),
        // A10: the start-of-month snapshots of price, vacancies and employer.
        ("snapshot", "from", Some(text("price"))),
        ("snapshot", "from", Some(text("vacancies"))),
        ("snapshot", "from", Some(text("employer"))),
        // Section 5: d_old follows last month's demand with speed 100%, summed over the month.
        ("adaptive_expectations", "every", Some(month())),
        ("adaptive_expectations", "speed", Some(int(100))),
        ("adaptive_expectations", "sum", None),
    ];
    let manifest = ic1();
    let missing: Vec<String> = table
        .iter()
        .filter(|(module, parameter, expected)| {
            !manifest
                .modules
                .iter()
                .filter(|used| used.id == *module)
                .any(|used| {
                    used.parameters.iter().any(|(name, value)| {
                        name == parameter
                            && match expected {
                                Some(expected) => value == expected,
                                None => matches!(value, Value::String(_)),
                            }
                    })
                })
        })
        .map(|(module, parameter, expected)| format!("{module}.{parameter} = {expected:?}"))
        .collect();
    assert!(missing.is_empty(), "missing: {missing:#?}");
    // The bands are Table 1's phi_ = 0.25 and phi-bar = 1 in ppm, scaled down by the 100 of d_old.
    let band = |name: &str| {
        manifest
            .modules
            .iter()
            .filter(|m| m.id == "inventory_pricing")
            .flat_map(|m| &m.parameters)
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    };
    assert_eq!(band("lower_band_ppm"), Some(int(250_000 / 100)));
    assert_eq!(band("upper_band_ppm"), Some(int(1_000_000 / 100)));
    // N1 (line 186): unfilled vacancies carry over in the main reading, and fn 18's one new
    // decision a month follows from the monthly target rule. `one_vacancy` (at most one open
    // vacancy) is sensitivity run S5, so the main manifest leaves it unset or false.
    assert!(
        manifest
            .modules
            .iter()
            .flat_map(|m| &m.parameters)
            .all(|(name, value)| name != "one_vacancy" || *value == Value::Boolean(false)),
        "one_vacancy is set in the main manifest"
    );

    // Ticket 82 Decision 2 and ticket 43 triage: no per-need demand, no consumption phase, and
    // the modules that clash with `employment` or `planned_shopping` are not listed.
    let listed: Vec<&str> = manifest.modules.iter().map(|m| m.id.as_str()).collect();
    for banned in [
        "random_need",
        "subsistence",
        "adjusting_prices",
        "posted_prices",
        "administrative_allocation",
    ] {
        assert!(!listed.contains(&banned), "{banned} must not be listed");
    }
    assert!(
        !manifest.phases.iter().any(|p| p.contains("consum")),
        "no consumption phase: {:?}",
        manifest.phases
    );
}

#[test]
fn ic1_manifest_lists_modules_in_ticket_83_month_start_order() {
    // Ticket 83 Goal, items 1 to 11. Within a phase the kernel runs modules in manifest order, so
    // the manifest lists, in this order: adaptive_expectations (d_old, information); then the
    // planning modules vacancy_wage, snapshot of price, inventory_pricing (hire and price),
    // snapshot of vacancies and employer, planned_shopping (search), job_search, employment,
    // mean_price (phase planning), planned_spending. inventory_pricing's refresh (item 2) is the
    // same use, in information after adaptive_expectations. Allocation and production (item 11)
    // are phases, not positions.
    let manifest = ic1();
    let uses = &manifest.modules;
    let has = |m: &econlab_model::ModuleUse, name: &str, value: &str| {
        m.parameters
            .iter()
            .any(|(n, v)| n == name && *v == Value::String(value.to_string()))
    };
    // (module, optional (parameter, text value) telling one use of it from another)
    let order: [(&str, Option<(&str, &str)>); 10] = [
        ("adaptive_expectations", None),
        ("vacancy_wage", None),
        ("snapshot", Some(("from", "price"))),
        ("inventory_pricing", None),
        ("snapshot", Some(("from", "vacancies"))),
        ("planned_shopping", None),
        ("job_search", None),
        ("employment", None),
        ("mean_price", Some(("phase", "planning"))),
        ("planned_spending", None),
    ];
    let mut next = 0;
    for (module, tell) in order {
        let found = uses[next..]
            .iter()
            .position(|m| m.id == module && tell.is_none_or(|(name, value)| has(m, name, value)));
        let Some(found) = found else {
            panic!("{module} {tell:?} not listed after position {next} in {uses:?}");
        };
        next += found + 1;
    }
    // The employer snapshot sits with the vacancies one (item 6), after inventory_pricing and
    // before planned_shopping.
    let at = |module: &str, from: &str| {
        uses.iter()
            .position(|m| m.id == module && (from.is_empty() || has(m, "from", from)))
    };
    let (pricing, shopping) = (at("inventory_pricing", ""), at("planned_shopping", ""));
    let employer = at("snapshot", "employer");
    assert!(
        employer > pricing && employer < shopping,
        "employer snapshot {employer:?} not between {pricing:?} and {shopping:?}"
    );
}

#[test]
fn ic1_runs_three_months_without_error_and_keeps_total_money() {
    let mut model = Model::start(ic1(), &catalogue()).expect("ic1 starts");
    let total = |model: &Model| -> i64 {
        let world = model.world();
        ["household", "firm"]
            .iter()
            .flat_map(|kind| world.living(kind))
            .map(|id| match world.property(id, "money") {
                Ok(Value::Integer(n)) => n,
                other => panic!("money of {id:?}: {other:?}"),
            })
            .sum()
    };
    let before = total(&model);
    assert_eq!(before, 106_000 * UNIT);
    let (summaries, error) = model.step_days(63);
    assert_eq!((summaries.len(), error), (63, None));
    assert_eq!(total(&model), before);
    // The model did something: production and trade moved some firm's stock off its start.
    let world = model.world();
    assert!(
        world
            .living("firm")
            .any(|f| world.stock(f, "good") != Ok(360 * GOOD)),
        "no firm's stock moved in 63 ticks"
    );
}

#[test]
fn ic1_firm_price_and_wage_change_only_on_a_months_first_tick() {
    // Ticket 43 acceptance: price and wage change only by the monthly rules (section 2.2, A10),
    // never by daily repricing. A month is 21 ticks (section 2.3), so its first ticks are 0, 21, 42, ...
    let mut model = Model::start(ic1(), &catalogue()).expect("ic1 starts");
    let read = |model: &Model| -> Vec<(i64, i64)> {
        let world = model.world();
        let whole = |id: EntityId, name: &str| match world.property(id, name) {
            Ok(Value::Integer(n)) => n,
            other => panic!("{name} of {id:?}: {other:?}"),
        };
        world
            .living("firm")
            .map(|f| (whole(f, "price"), whole(f, "wage")))
            .collect()
    };
    let mut before = read(&model);
    let mut changed_at_month_start = false;
    // Table 1: gamma = 24. Firms inside the stock band neither hire nor reprice, so the first
    // change at a month start is vacancy_wage's wage cut once full_periods reaches 24: nothing
    // happens in period 0, and one more full period counts at each later start, so at tick
    // 21 x 24 = 504. 26 months (546 ticks) cover it.
    for tick in 0..546 {
        let (summaries, error) = model.step_days(1);
        assert_eq!((summaries.len(), error), (1, None), "tick {tick}");
        let after = read(&model);
        let prices = |v: &[(i64, i64)]| v.iter().map(|p| p.0).collect::<Vec<_>>();
        let wages = |v: &[(i64, i64)]| v.iter().map(|p| p.1).collect::<Vec<_>>();
        // Price: only the monthly pricing at a month's first tick. Wage: that tick's vacancy_wage,
        // or the emergency cut when the month's wages are paid on its last tick (A8, section 2.4).
        if tick % 21 == 0 {
            changed_at_month_start |= after != before;
        } else {
            assert_eq!(
                prices(&after),
                prices(&before),
                "a price changed on tick {tick}"
            );
            if tick % 21 != 20 {
                assert_eq!(
                    wages(&after),
                    wages(&before),
                    "a wage changed on tick {tick}"
                );
            }
        }
        before = after;
    }
    assert!(
        changed_at_month_start,
        "no price or wage changed at any month start"
    );
}

#[test]
fn ic1_firm_inside_the_stock_band_keeps_its_target_and_price_in_month_two() {
    // Lengnick section 2.2 / Table 1: a firm raises its hiring target and price only when stock i
    // is below phi_ = 0.25 of expected demand d, and lowers them only when i is above phi-bar = 1
    // of d. In between, nothing changes. Observable: the target L* (`target`, set only by this
    // decision: the refresh rewrites vacancies, not L*) and the price. Units: i in milli-goods,
    // d = d_old / 100 milli-goods (adaptive_expectations keeps hundredths), so in band means
    // 0.25 d <= i <= d, that is 400 i >= d_old and 100 i <= d_old.
    // Timing: the decision at tick 21 runs in planning, before that tick's allocation and
    // production, so it sees the stock left by tick 20 (read before) and the d_old that
    // adaptive_expectations sets in information on tick 21 (read after; only month starts change it).
    let mut model = Model::start(ic1(), &catalogue()).expect("ic1 starts");
    let (_, error) = model.step_days(21);
    assert_eq!(error, None);
    let read = |model: &Model| -> Vec<(i64, i64, i64, i64)> {
        let world = model.world();
        let whole = |id: EntityId, name: &str| match world.property(id, name) {
            Ok(Value::Integer(n)) => n,
            other => panic!("{name} of {id:?}: {other:?}"),
        };
        world
            .living("firm")
            .map(|f| {
                let stock = world.stock(f, "good").expect("stock");
                (
                    stock,
                    whole(f, "d_old"),
                    whole(f, "target"),
                    whole(f, "price"),
                )
            })
            .collect()
    };
    let before = read(&model);
    let (_, error) = model.step_days(1);
    assert_eq!(error, None);
    let after = read(&model);
    let mut in_band = 0;
    for (b, a) in before.iter().zip(&after) {
        let (stock, d_old) = (b.0, a.1);
        if 400 * stock >= d_old && 100 * stock <= d_old {
            in_band += 1;
            assert_eq!(
                (a.2, a.3),
                (b.2, b.3),
                "in band (stock {stock}, d_old {d_old}) but target or price changed"
            );
        }
    }
    assert!(
        in_band > 0,
        "no firm is inside the band, so the test shows nothing"
    );
}

fn ic2() -> Manifest {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013/ic2.json"
    );
    let text = std::fs::read_to_string(path).expect("ic2.json exists");
    Manifest::from_text(&text).expect("manifest file")
}

#[test]
fn ic2_has_ic1_modules_and_starts_in_the_protocol_state() {
    // Section 6.1: IC-2 is paper size with the same modules as IC-1; only the start differs.
    assert_eq!(ic2().modules, ic1().modules);
    let model = Model::start(ic2(), &catalogue()).expect("ic2 starts");
    let world = model.world();
    let whole = |id: EntityId, name: &str| match world.property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{name} of {id:?}: {other:?}"),
    };
    let distinct = |values: &[i64]| values.iter().collect::<BTreeSet<_>>().len();
    // A constant fill must fail: a drawn quantity takes at least this many different values.
    const MANY: usize = 20;
    let in_range = |v: i64, low: i64, high: i64| low <= v && v <= high;

    let households: Vec<EntityId> = world.living("household").collect();
    let firms: Vec<EntityId> = world.living("firm").collect();
    assert_eq!((households.len(), firms.len()), (HOUSEHOLDS, FIRMS));

    // Section 6.1 IC-2: 10% of households unemployed (100 of 1,000), the rest employed.
    let employed = |h: EntityId| matches!(world.property(h, "employer"), Ok(Value::Reference(_)));
    let jobless = households
        .iter()
        .filter(|h| world.property(**h, "jobless") == Ok(Value::Boolean(true)))
        .count();
    assert_eq!(jobless, HOUSEHOLDS / 10);
    assert_eq!(households.iter().filter(|h| employed(**h)).count(), 900);
    assert!(
        households
            .iter()
            .all(|h| employed(*h) != (world.property(*h, "jobless") == Ok(Value::Boolean(true)))),
        "a household is both or neither jobless and employed"
    );

    // IC-2: omega and wages drawn x[0.8, 1.2] of 60 units; money uniform on [50, 150] units.
    let omegas: Vec<i64> = households
        .iter()
        .map(|h| whole(*h, "reservation_wage"))
        .collect();
    assert!(omegas.iter().all(|w| in_range(*w, 48 * UNIT, 72 * UNIT)));
    assert!(distinct(&omegas) >= MANY, "omega is not drawn");
    let moneys: Vec<i64> = households.iter().map(|h| whole(*h, "money")).collect();
    assert!(moneys.iter().all(|m| in_range(*m, 50 * UNIT, 150 * UNIT)));
    assert!(distinct(&moneys) >= MANY, "household money is not drawn");
    let wages: Vec<i64> = firms.iter().map(|f| whole(*f, "wage")).collect();
    assert!(wages.iter().all(|w| in_range(*w, 48 * UNIT, 72 * UNIT)));
    assert!(distinct(&wages) >= MANY, "wages are not drawn");

    // IC-2: price x[0.9, 1.1] of the firm's wage-implied price. Reading of section 6.1 IC-1's
    // check: mc = w / 63 goods per worker-day, and the implied price is 1.05 mc (p/mc = 1.05,
    // 60 / 63 x 1.05 = 1.0 unit per good). Prices are nanos per milli-good, so implied =
    // 1.05 w / (63 x 1,000). Bounds, with both sides multiplied out to stay in integers:
    // 0.9 x 1.05 w / 63,000 <= p <= 1.1 x 1.05 w / 63,000, so 9,000 x 105 w <= p x 63,000 x 1,000,000.
    let prices: Vec<i64> = firms.iter().map(|f| whole(*f, "price")).collect();
    for (price, wage) in prices.iter().zip(&wages) {
        let (p, w) = (
            i128::from(*price) * 63_000 * 1_000_000,
            i128::from(*wage) * 105,
        );
        assert!(
            9_000 * w <= p && p <= 11_000 * w,
            "price {price} outside 0.9 to 1.1 of the implied price for wage {wage}"
        );
    }
    assert!(distinct(&prices) >= MANY, "prices are not drawn");

    // The rest is as IC-1: stock, d_old (hundredths of a milli-good), money, 7 links each.
    for &f in &firms {
        assert_eq!(world.stock(f, "good"), Ok(360 * GOOD));
        assert_eq!(whole(f, "d_old"), 600 * GOOD * 100);
        assert_eq!(whole(f, "money"), 60 * UNIT);
    }
    let employees: i64 = firms.iter().map(|f| whole(*f, "employees")).sum();
    assert_eq!(employees, 900);
    assert_eq!(world.living("link").count(), 7 * HOUSEHOLDS);

    // Total money is the sum of its parts (not pinned to 106,000 units).
    let total: i64 = households
        .iter()
        .chain(&firms)
        .map(|id| whole(*id, "money"))
        .sum();
    assert_eq!(total, moneys.iter().sum::<i64>() + 100 * 60 * UNIT);
}

// ---- Experiment files (ticket 43, protocol 6.2) -------------------------------------------

/// Protocol 6.2: label, number of seeds, and the initial condition's manifest. Seeds per 6.2 are
/// `hash_text("lengnick-2013/<label>/<i>")`; run counts are 6.2's table and 7.9 (sens: 20 each).
/// `p8` has 50 runs per grid point.
/// Every label but p7c is one file per seed, `<label>/<i>.json` (ticket 100); this table names `<label>/0` and its
/// count, and the test checks that all `<count>` files exist.
/// `p6` is 50 files `p6/<i>` on the helicopter variant (ticket 84); only `p6/0` is in this table,
/// the other 49 are checked by `every_p6_file_...` below. p7c (ticket 98) is built at run time, not stored:
/// `p7c_file_...` below checks it.
const LABELS: [(&str, usize, &str); 15] = [
    ("main/0", 100, "ic1.json"),
    ("ic2/0", 20, "ic2.json"),
    ("p6/0", 1, "ic1-helicopter.json"),
    ("p7h/0", 20, "ic1-helicopter.json"), // 6.2: p7h starts from the helicopter variant
    ("p8/0", 50, "ic1.json"),
    ("sens-S1/0", 20, "ic1.json"),
    ("sens-S2/0", 20, "ic2.json"), // 7.9: S2 (A6) is IC-2
    ("sens-S3/0", 20, "ic1.json"),
    ("sens-S4/0", 20, "ic1.json"),
    ("sens-S5/0", 20, "ic1.json"),
    ("sens-S6/0", 20, "ic1.json"),
    ("sens-S7/0", 20, "ic1.json"),
    ("sens-S8/0", 20, "ic1.json"),
    ("sens-S9/0", 20, "ic1.json"),
    ("sens-S10/0", 20, "ic1.json"),
];

/// Ticket 67's series, as the names the experiment files give their metrics (this test fixes the
/// names): U_t^start, U_t^end, V_t, the unweighted price index (a distribution of firm prices, its
/// `.mean` is the index), the sales-weighted index's money and goods flows, firm size by demand
/// (C5), the N6 price-change count with the firm count, and the N7 planned total.
const SERIES: [&str; 9] = [
    "unemployed_start",
    "unemployed_end",
    "vacancies",
    "price_index",
    "sales_money",
    "sales_goods",
    "firm_size",
    "price_changed",
    "planned",
];

#[test]
fn every_protocol_6_2_label_has_a_seeded_experiment_file_that_runs_and_records_ticket_67_series() {
    use serde_json::{Value as Json, json};
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let catalogue = catalogue();
    for (label, runs, initial) in LABELS {
        let base = label.split('/').next().unwrap();
        // One file per seed (ticket 100): every `<base>/<i>.json` exists, for the table's count.
        if label.contains('/') && base != "p6" {
            for i in 0..runs {
                let path = format!("{dir}/experiments/{base}/{i}.json");
                assert!(std::path::Path::new(&path).exists(), "missing {path}");
            }
        }
        let text = std::fs::read_to_string(format!("{dir}/experiments/{label}.json"))
            .unwrap_or_else(|e| panic!("experiments/{label}.json: {e}"));
        let mut file: Json = serde_json::from_str(&text).expect("JSON");
        assert_eq!(
            econlab_experiment::manifest_path(&text).expect("manifest path"),
            // A label with a slash (p6/<i>) sits one folder deeper.
            format!(
                "{}{initial}",
                if label.contains('/') { "../../" } else { "../" }
            ),
            "{label}: wrong initial condition"
        );
        let manifest = std::fs::read_to_string(format!("{dir}/{initial}")).expect("manifest");

        // Seeded per 6.2, in full: the whole file parses and lists exactly the label's runs.
        let whole = Experiment::from_text(&text, &manifest, &catalogue)
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        // A file of its own (p6/<i>) has one seed named by the label alone.
        let expected: Vec<u64> = if label.contains('/') {
            vec![econlab_kernel::hash_text(&format!("lengnick-2013/{label}"))]
        } else {
            (0..runs)
                .map(|i| econlab_kernel::hash_text(&format!("lengnick-2013/{label}/{i}")))
                .collect()
        };
        assert_eq!(whole.seeds(), expected, "{label}: seeds");
        // Series are monthly (21 days, section 2.3).
        assert_eq!(whole.every, 21, "{label}: every");

        // The variation is declared (what the engine can check cheaply, nothing more).
        let scenarios = file["scenarios"].as_array().expect("scenarios");
        // Every (module, parameter, value) the file sets, by a scenario's override or a sweep.
        let mut declared: Vec<(String, String, Json)> = vec![];
        for o in scenarios
            .iter()
            .flat_map(|s| s["overrides"].as_array().expect("overrides"))
        {
            declared.push((
                o["module"].as_str().expect("module").to_string(),
                o["parameter"].as_str().expect("parameter").to_string(),
                o["value"].clone(),
            ));
        }
        for sweep in file["sweeps"].as_array().expect("sweeps") {
            for value in sweep["values"].as_array().expect("values") {
                declared.push((
                    sweep["module"].as_str().expect("module").to_string(),
                    sweep["parameter"].as_str().expect("parameter").to_string(),
                    value.clone(),
                ));
            }
        }
        let int = |n: i64| json!({"Integer": n});
        let yes = || json!({"Boolean": true});
        // (module, parameter, value; None: any value) the label's variation must set.
        let pin_key = if label == "p6/0" { label } else { base };
        let pins: Vec<(&str, &str, Option<Json>)> = match pin_key {
            // P6 (ticket 84): the drop scales every balance by x_i at tick 21,001, the first day
            // of month 1,001 (21,001 mod 21 = 1).
            "p6/0" => vec![
                ("issued_money", "scale_ppm", None),
                ("issued_money", "once", Some(int(21_001))),
            ],
            // S1 (A2, ticket 85): d_old counts units sold, not requested.
            "sens-S1" => vec![
                ("planned_shopping", "sold", Some(json!({"String": "sold"}))),
                (
                    "adaptive_expectations",
                    "observed",
                    Some(json!({"String": "sold"})),
                ),
            ],
            // S4 (A8, amendment 2026-12-28): the base is `period`; S4 restores the original `lasting` cut.
            "sens-S4" => vec![("employment", "cut", Some(json!({"String": "lasting"})))],
            // S5 (N1, line 186): at most one open vacancy per firm.
            "sens-S5" => vec![("inventory_pricing", "one_vacancy", Some(yes()))],
            // S6 (N2): the wage-cut counter resets after each cut.
            "sens-S6" => vec![("vacancy_wage", "reset", Some(yes()))],
            // S7 (N4, protocol 4 and 7.9): the 7 shop visits and the beta = 5 job visits are both
            // with replacement.
            "sens-S7" => vec![
                ("planned_shopping", "replacement", Some(yes())),
                ("job_search", "replacement", Some(yes())),
            ],
            // S8 (N5 and N13, protocol 4 and 7.9): the size-proportional draw weighs each firm by
            // employees + 1. The price and quantity searches share that draw, so one offset of 1
            // on `search_weight` covers both.
            "sens-S8" => vec![("planned_shopping", "search_weight_offset", Some(int(1)))],
            // S9 (N10): k = 10 with n = 10 (n is `visits`).
            "sens-S9" => vec![
                ("planned_shopping", "known", Some(int(10))),
                ("planned_shopping", "visits", Some(int(10))),
            ],
            // S10 (N13): uniform replacement firm in quantity search.
            "sens-S10" => vec![("planned_shopping", "uniform_replacement", Some(yes()))],
            // 7.8 grid, the shared baseline (kappa 10%, theta 0.75, k 7) being the base scenario:
            // P8a kappa in {0, 5, 15, 20, 30, 50}% as `cut_pct`; P8b theta in {0.10, 0.20, 0.30,
            // 0.50, 1.00} as `adopt_ppm` (0.75 is Table 1's value in ic1); P8c k in {3, 4, 5, 6, 10}.
            "p8" => [0, 5, 15, 20, 30, 50]
                .map(|k| ("reservation_wage", "cut_pct", Some(int(k))))
                .into_iter()
                .chain(
                    [100_000, 200_000, 300_000, 500_000, 1_000_000]
                        .map(|t| ("inventory_pricing", "adopt_ppm", Some(int(t)))),
                )
                .chain([3, 4, 5, 6, 10].map(|k| ("planned_shopping", "known", Some(int(k)))))
                .collect(),
            _ => vec![],
        };
        for (module, parameter, value) in pins {
            assert!(
                declared.iter().any(|(m, p, v)| m == module
                    && (parameter == "*" || p == parameter)
                    && value.as_ref().is_none_or(|want| v == want)),
                "{label}: no override {module}.{parameter} = {value:?}"
            );
        }
        // 7.8: 17 distinct configurations with the shared baseline once. S2 is IC-2 (the manifest
        // above) and S3 reads the series, so neither has an override.
        if base == "p8" {
            assert_eq!(whole.scenarios().len(), 17, "p8 configurations");
        }

        // A run of two months through the public API, one seed.
        // S3 (A7) needs V and U both at month end: only sens-S3 records `vacancies_end`.
        let extra: &[&str] = if base == "sens-S3" {
            &["vacancies_end"]
        } else {
            &[]
        };
        // G2 (ticket 100): only main and ic2 record `firm_size`.
        let has_size = base == "main" || base == "ic2";
        let series: Vec<&str> = SERIES
            .iter()
            .copied()
            .filter(|n| has_size || *n != "firm_size")
            .chain(["firms"])
            .chain([
                "money_households",
                "money_firms",
                "idle_firms",
                "wage_cuts",
                "cuts_5pct",
                "cuts_10pct",
                "wage",
            ])
            .chain(extra.iter().copied())
            .collect();
        let names: Vec<&str> = file["metrics"]
            .as_array()
            .expect("metrics")
            .iter()
            .filter_map(|m| m["name"].as_str())
            .collect();
        for name in &series {
            assert!(names.contains(name), "{label}: no metric `{name}`");
        }
        assert_eq!(
            names.contains(&"firm_size"),
            has_size,
            "{label}: firm_size recorded or not"
        );
        // Ticket 88: money by type, idle firms, wage cuts and their size, and the wage distribution.
        let metric_named = |name: &str| {
            file["metrics"]
                .as_array()
                .expect("metrics")
                .iter()
                .find(|m| m["name"] == name)
                .unwrap_or_else(|| panic!("{label}: no metric `{name}`"))
                .clone()
        };
        let money_of =
            |ty: &str| json!({"total": {"entity_type": ty, "property": "money", "over": "end"}});
        for (name, want) in [
            ("money_households", money_of("household")),
            ("money_firms", money_of("firm")),
            (
                "idle_firms",
                json!({"count": "firm", "where": {"property": "employees", "at_most": 0}}),
            ),
            (
                "wage_cuts",
                json!({"flow": {"change": "events", "event": "wage_cut"}}),
            ),
            (
                "cuts_5pct",
                json!({"count": "firm", "where": {"property": "wage_cut_ppm", "at_least": 50_000}}),
            ),
            (
                "cuts_10pct",
                json!({"count": "firm", "where": {"property": "wage_cut_ppm", "at_least": 100_000}}),
            ),
            (
                "wage",
                json!({"distribution": {"entity_type": "firm", "property": "wage"}}),
            ),
        ] {
            let mut got = metric_named(name);
            got.as_object_mut().expect("metric").remove("name");
            assert_eq!(got, want, "{label}: metric `{name}`");
        }
        // The manifest declares the firm's `wage_cut_ppm` and employment writes the cut size to it.
        let manifest_json: Json = serde_json::from_str(&manifest).expect("manifest JSON");
        let firm = manifest_json["entity_types"]
            .as_array()
            .expect("entity_types")
            .iter()
            .find(|t| t["name"] == "firm")
            .expect("firm type");
        let ppm = firm["properties"]
            .as_array()
            .expect("properties")
            .iter()
            .find(|p| p["name"] == "wage_cut_ppm")
            .unwrap_or_else(|| panic!("{label}: firm has no wage_cut_ppm"));
        assert!(
            ppm["value_type"]["Integer"].is_object() && ppm["mutable"] == true,
            "{label}: wage_cut_ppm must be a writable whole number: {ppm}"
        );
        let employment = manifest_json["modules"]
            .as_array()
            .expect("modules")
            .iter()
            .find(|m| m["id"] == "employment")
            .expect("employment");
        assert!(
            employment["parameters"]
                .as_array()
                .expect("parameters")
                .contains(&json!(["cut_size", {"String": "wage_cut_ppm"}])),
            "{label}: employment does not set cut_size = wage_cut_ppm"
        );
        if base == "sens-S3" {
            let metric = file["metrics"]
                .as_array()
                .expect("metrics")
                .iter()
                .find(|m| m["name"] == "vacancies_end")
                .expect("vacancies_end");
            assert_eq!(
                metric["total"],
                json!({"entity_type": "firm", "property": "vacancies", "over": "end"})
            );
        } else {
            // Only sens-S3 records `vacancies_end`.
            assert!(
                !names.contains(&"vacancies_end"),
                "{label}: has vacancies_end"
            );
        }
        file["days"] = Json::from(42);
        file["seeds"] = Json::Array(vec![file["seeds"][0].clone()]);
        let short = Experiment::from_text(&file.to_string(), &manifest, &catalogue)
            .unwrap_or_else(|e| panic!("{label} short: {e}"));
        let output = econlab_experiment::run(&short, &catalogue);
        let output: Json = serde_json::from_str(&output.unwrap_or_else(|e| panic!("{label}: {e}")))
            .expect("output JSON");
        let rows = output["rows"].as_array().expect("rows");
        // Every scenario (p6/0: base and drop) records every series at both month ends.
        let scenario_names: Vec<&str> = file["scenarios"]
            .as_array()
            .expect("scenarios")
            .iter()
            .map(|s| s["name"].as_str().expect("name"))
            .collect();
        let want: Vec<&str> = if label == "p6/0" {
            series.iter().copied().chain(["issued"]).collect()
        } else {
            series.clone()
        };
        for scenario in &scenario_names {
            for name in &want {
                let ticks: BTreeSet<u64> = rows
                    .iter()
                    .filter(|r| {
                        let metric = r["metric"].as_str().unwrap_or("");
                        r["scenario"] == *scenario
                            && (metric == *name || metric.starts_with(&format!("{name}.")))
                    })
                    .map(|r| r["tick"].as_u64().expect("tick"))
                    .collect();
                assert_eq!(
                    ticks,
                    BTreeSet::from([21, 42]),
                    "{label}/{scenario}: `{name}` ticks"
                );
            }
        }
    }
}

#[test]
fn every_p6_file_is_seeded_monthly_on_the_helicopter_variant_and_declares_the_drop() {
    use serde_json::Value as Json;
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let manifest = std::fs::read_to_string(format!("{dir}/ic1-helicopter.json")).expect("variant");
    let catalogue = catalogue();
    for i in 0..50 {
        let text = std::fs::read_to_string(format!("{dir}/experiments/p6/{i}.json"))
            .unwrap_or_else(|e| panic!("p6/{i}.json: {e}"));
        let file: Json = serde_json::from_str(&text).expect("JSON");
        assert_eq!(
            econlab_experiment::manifest_path(&text).expect("manifest path"),
            "../../ic1-helicopter.json"
        );
        let experiment = Experiment::from_text(&text, &manifest, &catalogue)
            .unwrap_or_else(|e| panic!("p6/{i}: {e}"));
        let seed = econlab_kernel::hash_text(&format!("lengnick-2013/p6/{i}"));
        assert_eq!(experiment.seeds(), vec![seed], "p6/{i}: seeds");
        assert_eq!(experiment.every, 21, "p6/{i}: every");
        assert_eq!(file["days"], 1_600 * 21, "p6/{i}: 1,600 months");
        let names: Vec<&Json> = file["scenarios"]
            .as_array()
            .expect("scenarios")
            .iter()
            .map(|s| &s["name"])
            .collect();
        assert_eq!(names, ["base", "drop"], "p6/{i}: scenarios");
        let x = econlab_kernel::hash_text(&format!("lengnick-2013/p6/{i}/helicopter")) % 1_000_001;
        let int = |n: u64| serde_json::json!({"Integer": n});
        assert_eq!(file["scenarios"][0]["overrides"], serde_json::json!([]));
        assert_eq!(
            file["scenarios"][1]["overrides"],
            serde_json::json!([
                {"module": "issued_money", "parameter": "scale_ppm", "value": int(x)},
                {"module": "issued_money", "parameter": "once", "value": int(21_001)},
            ]),
            "p6/{i}: drop"
        );
        assert!(
            file["metrics"]
                .as_array()
                .expect("metrics")
                .contains(&serde_json::json!({
                    "name": "issued",
                    "total": {"entity_type": "authority", "property": "issued", "over": "end"},
                })),
            "p6/{i}: no issued metric"
        );
    }
}

#[test]
fn main_seed_0_for_twelve_months_is_bit_identical_on_repeat_and_conserves_money() {
    use serde_json::{Value as Json, json};
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let text = std::fs::read_to_string(format!("{dir}/experiments/main/0.json")).expect("main");
    let manifest = std::fs::read_to_string(format!("{dir}/ic1.json")).expect("ic1");
    let mut file: Json = serde_json::from_str(&text).expect("JSON");
    // 12 months of 21 days; seed i = 0 only; two extra metrics read each month's money.
    file["days"] = Json::from(252);
    file["seeds"] = Json::Array(vec![file["seeds"][0].clone()]);
    for kind in ["household", "firm"] {
        file["metrics"]
            .as_array_mut()
            .expect("metrics")
            .push(json!({
                "name": format!("money_{kind}"),
                "total": {"entity_type": kind, "property": "money", "over": "end"},
            }));
    }
    let catalogue = catalogue();
    let experiment =
        Experiment::from_text(&file.to_string(), &manifest, &catalogue).expect("valid");

    // The recorded outputs match byte for byte.
    let first = econlab_experiment::run(&experiment, &catalogue).expect("runs");
    let second = econlab_experiment::run(&experiment, &catalogue).expect("runs again");
    assert_eq!(first, second, "two runs of main/0 differ");

    // Money (section 2.1, 5: a fixed stock) is 106,000 units after every month.
    let output: Json = serde_json::from_str(&first).expect("output JSON");
    let rows = output["rows"].as_array().expect("rows");
    let total = |tick: u64| -> i64 {
        ["money_household", "money_firm"]
            .iter()
            .map(|name| {
                let row = rows
                    .iter()
                    .find(|r| r["metric"] == *name && r["tick"] == tick)
                    .unwrap_or_else(|| panic!("no {name} at tick {tick}"));
                row["value"].as_i64().expect("whole number")
            })
            .sum()
    };
    for month in 1..=12 {
        assert_eq!(
            total(21 * month),
            106_000 * UNIT,
            "money after month {month}"
        );
    }

    // The final world is identical too: the checkpoint text holds the whole state.
    let end = |seed: u64| {
        let mut start = experiment.manifest.clone();
        start.seed = seed;
        let mut model = Model::start(start, &catalogue).expect("starts");
        assert_eq!(model.step_days(252).1, None);
        model.save().expect("saves")
    };
    let seed = experiment.seeds()[0];
    assert_eq!(end(seed), end(seed), "final world differs on repeat");
}

#[test]
fn ic1_firm_stock_output_and_demand_bookkeeping_agree_month_by_month() {
    use econlab_kernel::Change;
    // Three months of IC-1, one tick at a time. Per firm and tick the stock change must equal
    // produced minus sold (read from the tick's events: `produce` adds or transforms into the
    // good, `sell` transfers the good from the firm). Then, per month:
    //  2. month 1 output is 10 workers x 3,000 milli-goods x 21 days = 630,000 (protocol 2.3, 5);
    //  3. d_old, once the month-end update has run (adaptive_expectations, information phase of
    //     the next month's first tick), is 100 x the sum of `requested` over the month's 21 ticks
    //     (speed 100%, hundredths of a milli-good; ticket 67 note on the one-day lag included).
    let mut model = Model::start(ic1(), &catalogue()).expect("ic1 starts");
    let firms: Vec<EntityId> = model.world().living("firm").collect();
    let n = firms.len();
    let whole = |model: &Model, id: EntityId, name: &str| match model.world().property(id, name) {
        Ok(Value::Integer(v)) => v,
        other => panic!("{name} of {id:?}: {other:?}"),
    };
    let stocks = |model: &Model| -> Vec<i64> {
        firms
            .iter()
            .map(|f| model.world().stock(*f, "good").expect("stock"))
            .collect()
    };
    let at = |f: EntityId| firms.iter().position(|x| *x == f);
    let mut problems: Vec<String> = vec![];
    let mut end_stock = vec![stocks(&model)]; // end_stock[m] at the end of month m
    let (mut produced, mut sold) = (vec![vec![0_i64; n]; 4], vec![vec![0_i64; n]; 4]);
    let mut requested = vec![vec![0_i64; n]; 4]; // sum over month m's ticks
    let mut d_old = vec![vec![0_i64; n]; 4]; // after month m's end-of-month update
    let mut d_carry = vec![vec![0_i64; n]; 4];
    for tick in 0..63_usize {
        let month = tick / 21 + 1;
        let before = stocks(&model);
        model.step().expect("steps");
        let (mut made, mut gone) = (vec![0_i64; n], vec![0_i64; n]);
        for event in model.take_events() {
            for change in &event.changes {
                match change {
                    Change::Added {
                        entity,
                        resource,
                        amount,
                    } if resource == "good" && event.info.kind == "produce" => {
                        if let Some(i) = at(*entity) {
                            made[i] += amount
                        }
                    }
                    Change::Transformed {
                        entity, outputs, ..
                    } => {
                        if let Some(i) = at(*entity) {
                            made[i] += outputs
                                .iter()
                                .filter(|o| o.0 == "good")
                                .map(|o| o.1)
                                .sum::<i64>()
                        }
                    }
                    Change::Transferred {
                        from,
                        resource,
                        amount,
                        ..
                    } if resource == "good" => {
                        if let Some(i) = at(*from) {
                            gone[i] += amount
                        }
                    }
                    _ => {}
                }
            }
        }
        let after = stocks(&model);
        for i in 0..n {
            if after[i] - before[i] != made[i] - gone[i] && problems.len() < 5 {
                problems.push(format!(
                    "tick {tick} firm {i}: stock {} -> {}, but produced {} sold {}",
                    before[i], after[i], made[i], gone[i]
                ));
            }
            produced[month][i] += made[i];
            sold[month][i] += gone[i];
            requested[month][i] += whole(&model, firms[i], "requested");
        }
        if tick % 21 == 20 {
            end_stock.push(after);
        }
        // The month-end update runs on the next month's first tick, so month m-1's d_old is read now.
        if tick % 21 == 0 && tick > 0 {
            for i in 0..n {
                d_old[month - 1][i] = whole(&model, firms[i], "d_old");
                d_carry[month - 1][i] = whole(&model, firms[i], "d_carry");
            }
        }
    }
    for m in 1..=3 {
        for i in 0..n {
            if end_stock[m][i] != end_stock[m - 1][i] + produced[m][i] - sold[m][i]
                && problems.len() < 10
            {
                problems.push(format!("month {m} firm {i}: stock flow does not close"));
            }
        }
    }
    for (i, made) in produced[1].iter().enumerate() {
        if *made != 10 * 3_000 * 21 && problems.len() < 15 {
            problems.push(format!("month 1 firm {i}: produced {made} not 630,000"));
        }
    }
    for m in 1..=2 {
        for i in 0..n {
            if d_old[m][i] != 100 * requested[m][i] && problems.len() < 20 {
                problems.push(format!(
                    "month {m} firm {i}: d_old {} is not 100 x sum requested {}",
                    d_old[m][i], requested[m][i]
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn sens_s1_firms_record_the_units_they_sold_each_tick_and_they_sum_to_the_goods_sold() {
    use econlab_kernel::Change;
    // Ticket 85: with `planned_shopping.sold` set, each firm's `sold` is what it sold that tick,
    // so Σ sold is the tick's `sales_goods` flow (goods that leave firms to households) and no firm
    // sells more than it was asked for.
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let text = std::fs::read_to_string(format!("{dir}/experiments/sens-S1/0.json"))
        .unwrap_or_else(|e| panic!("experiments/sens-S1/0.json: {e}"));
    let initial = std::fs::read_to_string(format!("{dir}/ic1.json")).expect("ic1");
    let experiment = Experiment::from_text(&text, &initial, &catalogue()).expect("sens-S1");
    let manifest = experiment
        .manifest_for("sens-S1", experiment.seeds()[0])
        .expect("overrides");
    let mut model = Model::start(manifest, &catalogue()).expect("sens-S1 starts");
    let firms: Vec<EntityId> = model.world().living("firm").collect();
    let whole = |model: &Model, id: EntityId, name: &str| match model.world().property(id, name) {
        Ok(Value::Integer(v)) => v,
        other => panic!("{name} of {id:?}: {other:?}"),
    };
    let mut total = 0;
    for tick in 0..5 {
        model.step().expect("steps");
        let flow: i64 = model
            .take_events()
            .iter()
            .flat_map(|e| &e.changes)
            .map(|c| match c {
                Change::Transferred {
                    from,
                    resource,
                    amount,
                    ..
                } if resource == "good" && firms.contains(from) => *amount,
                _ => 0,
            })
            .sum();
        let sold: i64 = firms.iter().map(|f| whole(&model, *f, "sold")).sum();
        assert_eq!(sold, flow, "tick {tick}: Σ sold is not the goods sold");
        for f in &firms {
            let (s, r) = (whole(&model, *f, "sold"), whole(&model, *f, "requested"));
            assert!(s <= r, "tick {tick}: sold {s} exceeds requested {r}");
        }
        total += sold;
    }
    assert!(total > 0, "nothing was sold");
    // A firm that sells less than it is asked for is covered in
    // crates/mechanisms/tests/planned_shopping.rs.
}

#[test]
fn pilot_s5_file_is_the_pilot_with_exactly_the_sens_s5_override() {
    use serde_json::Value as Json;
    let read = |name: &str| -> Json {
        let path = format!(
            "{}/../../docs/docking/lengnick-2013/experiments/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    let (pilot, s5) = (read("pilot"), read("sens-S5/0"));
    let mut expected = pilot.clone();
    expected["scenarios"][0]["overrides"] = s5["scenarios"][0]["overrides"].clone();
    assert_eq!(
        expected["scenarios"][0]["overrides"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    assert_eq!(read("pilot-S5"), expected);
}

/// Ticket 89: the `p8` file's k sweep takes effect. Every household has exactly k links to
/// active firms after tick 1 and after tick 21 (k = 7 in the base), with no `visits` override.
#[test]
fn p8_runs_at_k_3_4_5_6_10_and_the_base_with_exactly_k_links_per_household() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let text = std::fs::read_to_string(format!("{dir}/experiments/p8/0.json")).expect("p8.json");
    let initial = std::fs::read_to_string(format!("{dir}/ic1.json")).expect("ic1");
    let experiment = Experiment::from_text(&text, &initial, &catalogue()).expect("p8");
    let mut checked = vec![];
    for scenario in experiment.definitions() {
        let modules: Vec<&ModuleOverride> = scenario
            .overrides
            .iter()
            .filter_map(|o| match o {
                Override::Module(m) => Some(m),
                _ => None,
            })
            .collect();
        let known = modules
            .iter()
            .find(|o| o.module == "planned_shopping" && o.parameter == "known");
        let k = match known {
            Some(over) => match over.value {
                Value::Integer(k) => k as usize,
                ref other => panic!("{}: known is {other:?}", scenario.name),
            },
            None if scenario.name == "base" => 7,
            None => continue,
        };
        assert!(
            modules.iter().all(|o| o.parameter != "visits"),
            "{}: no visits override",
            scenario.name
        );
        let manifest = experiment
            .manifest_for(&scenario.name, experiment.seeds()[0])
            .expect("overrides");
        let mut model = Model::start(manifest, &catalogue()).expect("p8 starts");
        for (day, ticks) in [(1, 1), (21, 20)] {
            let (_, error) = model.step_days(ticks);
            assert_eq!(error, None, "{} day {day}", scenario.name);
            let world = model.world();
            let mut links: std::collections::BTreeMap<EntityId, usize> =
                world.living("household").map(|h| (h, 0)).collect();
            for link in world.living("link") {
                let (Ok(Value::Reference(buyer)), Ok(Value::Reference(seller))) = (
                    world.property(link, "buyer"),
                    world.property(link, "seller"),
                ) else {
                    continue;
                };
                if world.status(link) == Ok(econlab_kernel::Status::Active)
                    && world.status(seller) == Ok(econlab_kernel::Status::Active)
                {
                    *links.entry(buyer).or_default() += 1;
                }
            }
            assert_eq!(links.len(), HOUSEHOLDS);
            let off: Vec<_> = links.iter().filter(|(_, n)| **n != k).take(3).collect();
            assert!(
                off.is_empty(),
                "{} day {day}: want {k} links, got {off:?}",
                scenario.name
            );
        }
        checked.push(k);
    }
    checked.sort();
    assert_eq!(checked, [3, 4, 5, 6, 7, 10]);
}

#[test]
fn ic1_helicopter_is_ic1_with_an_issuer_and_records_the_same_twelve_months() {
    use serde_json::{Value as Json, json};
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let read = |path: &str| std::fs::read_to_string(format!("{dir}/{path}")).expect(path);
    let base_text = read("ic1.json");
    let variant_text = read("ic1-helicopter.json");
    let base: Json = serde_json::from_str(&base_text).expect("ic1 JSON");
    let variant: Json = serde_json::from_str(&variant_text).expect("variant JSON");

    // Structure: only fixed_money (same position), the authority type and the last entity differ.
    let at = base["modules"]
        .as_array()
        .expect("modules")
        .iter()
        .position(|m| m["id"] == "fixed_money")
        .expect("ic1 has fixed_money");
    assert_eq!(
        variant["modules"][at],
        json!({"id": "issued_money", "version": 1, "parameters": [
            ["property", {"String": "money"}],
            ["issuer", {"String": "authority"}],
            ["holder", {"String": "household,firm"}],
            ["amount", {"Integer": 0}],
            ["every", {"String": "month"}],
            ["at", {"String": "start"}],
            ["scale_ppm", "Null"],
            ["once", "Null"],
        ]})
    );
    let mut modules = variant["modules"].clone();
    modules[at] = base["modules"][at].clone();
    assert_eq!(modules, base["modules"], "other modules differ");

    let types = variant["entity_types"].as_array().expect("entity_types");
    let authority = types
        .iter()
        .find(|t| t["name"] == "authority")
        .expect("authority type");
    let mut names: Vec<&str> = authority["properties"]
        .as_array()
        .expect("properties")
        .iter()
        .map(|p| p["name"].as_str().expect("name"))
        .collect();
    names.sort();
    assert_eq!(names, ["destroyed", "issued"]);
    let others: Vec<&Json> = types.iter().filter(|t| t["name"] != "authority").collect();
    assert_eq!(
        others,
        base["entity_types"]
            .as_array()
            .unwrap()
            .iter()
            .collect::<Vec<_>>()
    );

    let initial = variant["initial"].as_array().expect("initial");
    let (last, rest) = initial.split_last().expect("entities");
    assert_eq!(last["entity_type"], "authority");
    assert_eq!(last["count"], 1);
    assert_eq!(
        rest,
        base["initial"].as_array().unwrap().as_slice(),
        "ids shifted"
    );

    // Behaviour: under main/0's seed every series equals ic1's for 12 months.
    let mut file: Json = serde_json::from_str(&read("experiments/main/0.json")).expect("main");
    file["days"] = Json::from(252);
    file["seeds"] = Json::Array(vec![file["seeds"][0].clone()]);
    let catalogue = catalogue();
    let rows = |manifest: &str| -> Json {
        let experiment =
            Experiment::from_text(&file.to_string(), manifest, &catalogue).expect("valid");
        let out = econlab_experiment::run(&experiment, &catalogue).expect("runs");
        let out: Json = serde_json::from_str(&out).expect("output JSON");
        out["rows"].clone()
    };
    let (want, got) = (rows(&base_text), rows(&variant_text));
    assert!(!want.as_array().expect("rows").is_empty(), "no series");
    assert_eq!(got, want, "the variant's series differ from ic1's");
}

#[test]
fn ic1_helicopter_money_equals_issued_minus_destroyed_at_every_row() {
    use serde_json::{Value as Json, json};
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let read = |path: &str| std::fs::read_to_string(format!("{dir}/{path}")).expect(path);
    let mut file: Json = serde_json::from_str(&read("experiments/main/0.json")).expect("main");
    file["days"] = Json::from(252);
    file["seeds"] = Json::Array(vec![file["seeds"][0].clone()]);
    let metrics = file["metrics"].as_array_mut().expect("metrics");
    for (name, kind, property) in [
        ("money_household", "household", "money"),
        ("money_firm", "firm", "money"),
        ("authority_issued", "authority", "issued"),
        ("authority_destroyed", "authority", "destroyed"),
    ] {
        metrics.push(json!({
            "name": name,
            "total": {"entity_type": kind, "property": property, "over": "end"},
        }));
    }
    let catalogue = catalogue();
    let experiment =
        Experiment::from_text(&file.to_string(), &read("ic1-helicopter.json"), &catalogue)
            .expect("valid");
    let out: Json =
        serde_json::from_str(&econlab_experiment::run(&experiment, &catalogue).expect("runs"))
            .expect("output JSON");
    let rows = out["rows"].as_array().expect("rows");
    let value = |name: &str, tick: u64| -> i64 {
        rows.iter()
            .find(|r| r["metric"] == name && r["tick"] == tick)
            .unwrap_or_else(|| panic!("no {name} at tick {tick}"))["value"]
            .as_i64()
            .expect("whole number")
    };
    let mut ticks: Vec<u64> = rows
        .iter()
        .filter(|r| r["metric"] == "authority_issued")
        .map(|r| r["tick"].as_u64().expect("tick"))
        .collect();
    ticks.sort();
    assert_eq!(ticks.len(), 12, "one row per month");
    assert_eq!(
        value("authority_issued", ticks[0]),
        1_000 * 100 * UNIT + 100 * 60 * UNIT
    );
    for tick in ticks {
        assert_eq!(
            value("money_household", tick) + value("money_firm", tick),
            value("authority_issued", tick) - value("authority_destroyed", tick),
            "money differs from issued - destroyed at tick {tick}"
        );
    }
}

#[test]
fn ic1_helicopter_drop_gives_each_holder_its_balance_times_scale_rounded_down() {
    use econlab_kernel::Change;
    use econlab_model::GroupValue;
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013/ic1-helicopter.json"
    );
    let text = std::fs::read_to_string(path).expect("variant exists");
    let mut manifest = Manifest::from_text(&text).expect("manifest file");
    // The second household group holds 999,999 nanos instead of 100·10^9 (issued is recorded on
    // install, so the books stay consistent).
    let mut seen = 0;
    for group in &mut manifest.initial {
        if group.entity_type == "household" {
            seen += 1;
            if seen == 2 {
                let money = group.values.iter_mut().find(|(n, _)| n == "money").unwrap();
                money.1 = GroupValue::Plain(Value::Integer(999_999));
            }
        }
    }
    let with_drop = |once: i64| {
        let mut m = manifest.clone();
        let module = m
            .modules
            .iter_mut()
            .find(|u| u.id == "issued_money")
            .unwrap();
        for (name, value) in &mut module.parameters {
            match name.as_str() {
                "scale_ppm" => *value = Value::Integer(123_457),
                "once" => *value = Value::Integer(once),
                _ => {}
            }
        }
        m
    };
    let catalogue = catalogue();
    let start = |m: Manifest| Model::start(m, &catalogue).expect("starts");
    let whole = |model: &Model, id: EntityId, name: &str| match model.world().property(id, name) {
        Ok(Value::Integer(v)) => v,
        other => panic!("{name} of {id:?}: {other:?}"),
    };
    // Every holder's money, then the authority's issued.
    let books = |model: &mut Model| -> (Vec<i64>, i64) {
        let holders: Vec<EntityId> = ["household", "firm"]
            .iter()
            .flat_map(|kind| model.world().living(kind).collect::<Vec<_>>())
            .collect();
        let money = holders
            .iter()
            .map(|id| whole(model, *id, "money"))
            .collect();
        let authority = model.world().living("authority").next().expect("authority");
        (money, whole(model, authority, "issued"))
    };

    let mut base = start(manifest.clone());
    let mut drop = start(with_drop(1));
    let mut late = start(with_drop(22));
    let before = books(&mut base);
    assert_eq!(books(&mut drop), before, "identical before the tick");
    assert_eq!(before.0[1], 999_999);
    assert_eq!(before.0[0], 100 * UNIT);
    assert_eq!(*before.0.last().unwrap(), 60 * UNIT);

    // The money changes the policy made this tick, as (holder, before, after).
    let issued_by_policy = |model: &mut Model| -> Vec<(EntityId, i64, i64)> {
        model.step().expect("steps");
        let mut changes = vec![];
        for event in model.take_events() {
            if event.info.kind != "issue" {
                continue;
            }
            for change in &event.changes {
                if let Change::Property {
                    entity,
                    name,
                    before: Value::Integer(b),
                    after: Value::Integer(a),
                } = change
                    && name == "money"
                {
                    changes.push((*entity, *b, *a));
                }
            }
        }
        changes
    };

    // Before its tick (22) a drop copy issues nothing and is the base; so is the base itself.
    for _ in 0..21 {
        assert!(
            issued_by_policy(&mut late).is_empty(),
            "late copy issued early"
        );
        assert!(issued_by_policy(&mut base).is_empty(), "base issued");
    }
    assert_eq!(
        books(&mut late),
        books(&mut base),
        "changed before its tick"
    );
    assert_eq!(issued_by_policy(&mut base).len(), 0);
    let on_tick = issued_by_policy(&mut late);
    assert!(on_tick.len() > 1000, "holders gain on the once tick");
    for (_, was, now) in on_tick {
        assert_eq!(now - was, was * 123_457 / 1_000_000, "balance {was}");
    }

    // The once tick of the first copy: each holder gains balance x 123,457 / 10^6, rounded down.
    let gains = issued_by_policy(&mut drop);
    assert_eq!(gains.len(), 1100);
    let gain = |at: usize| gains[at].2 - gains[at].1;
    assert_eq!(gains[0].1, 100 * UNIT);
    assert_eq!(gain(0), 12_345_700_000, "household with 100·10^9");
    assert_eq!(gains[1].1, 999_999);
    assert_eq!(gain(1), 123_456, "balance 999,999");
    assert_eq!(gains[1099].1, 60 * UNIT);
    assert_eq!(gain(1099), 7_407_420_000, "firm with 60·10^9");
    let (_, issued_after) = books(&mut drop);
    assert_eq!(
        issued_after - before.1,
        (0..gains.len()).map(gain).sum::<i64>(),
        "issued rises by the sum of the gains"
    );
    // Nothing is issued on later ticks.
    for _ in 0..3 {
        assert!(
            issued_by_policy(&mut drop).is_empty(),
            "issued after the once tick"
        );
    }
}

#[test]
fn p6_files_drop_x_i_from_the_generator_key_on_the_first_day_of_month_1001() {
    use serde_json::Value as Json;
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let catalogue = catalogue();
    for i in [0_u64, 49] {
        let folder = format!("{dir}/experiments/p6");
        let text = std::fs::read_to_string(format!("{folder}/{i}.json"))
            .unwrap_or_else(|e| panic!("p6/{i}.json: {e}"));
        let file: Json = serde_json::from_str(&text).expect("JSON");
        let helicopter = std::fs::read_to_string(format!("{dir}/ic1-helicopter.json")).unwrap();
        Experiment::from_text(&text, &helicopter, &catalogue).expect("p6 file is valid");
        let x = econlab_kernel::hash_text(&format!("lengnick-2013/p6/{i}/helicopter")) % 1_000_001;
        let drop = &file["scenarios"][1];
        assert_eq!(drop["name"], "drop");
        let value = |parameter: &str| {
            drop["overrides"]
                .as_array()
                .expect("overrides")
                .iter()
                .find(|o| o["module"] == "issued_money" && o["parameter"] == parameter)
                .unwrap_or_else(|| panic!("no override of {parameter}"))["value"]["Integer"]
                .as_u64()
                .expect("whole number")
        };
        assert_eq!(value("scale_ppm"), x, "x_{i}");
        assert_eq!(value("once"), 21_001);
        assert_eq!(
            file["seeds"][0].as_u64(),
            Some(econlab_kernel::hash_text(&format!("lengnick-2013/p6/{i}")))
        );
    }
}

/// The generator's run-time mode (ticket 98): `generate.ts p7c <tick>` prints the file text.
fn p7c_text(tick: u64) -> String {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let out = std::process::Command::new("node")
        .current_dir(root)
        .args([
            "tools/docking/lengnick/generate.ts",
            "p7c",
            &tick.to_string(),
        ])
        .output()
        .expect("start node");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("UTF-8")
}

/// A small helicopter economy: 7 firms, their 70 workers, 7 links each, plus a `reserve` that holds
/// 100·10^9 and trades with nobody, so its 5% is exact whatever else moves.
fn small_helicopter() -> Manifest {
    use serde_json::{Value as Json, json};
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let mut m: Json = serde_json::from_str(
        &std::fs::read_to_string(format!("{dir}/ic1-helicopter.json")).unwrap(),
    )
    .unwrap();
    let (firms, workers) = (7_u64, 70_u64);
    let initial = m["initial"].as_array().unwrap().clone();
    let of = |kind: &str| -> Vec<Json> {
        initial
            .iter()
            .filter(|g| g["entity_type"] == kind)
            .cloned()
            .collect()
    };
    let mut firm_group = of("firm").remove(0);
    firm_group["count"] = json!(firms);
    let mut groups: Vec<Json> = vec![firm_group];
    let mut kept = vec![];
    for household in of("household") {
        let employer = household["values"][3][1]["Spread"]["first"]
            .as_u64()
            .unwrap();
        if employer < firms {
            kept.push(household);
        }
    }
    assert_eq!(kept.len() as u64, workers);
    groups.extend(kept);
    for h in 0..workers {
        for k in 0..firms {
            groups.push(json!({"entity_type": "link", "count": 1, "stocks": [], "values": [
                ["buyer", {"Spread": {"entity_type": "household", "first": firms + h, "over": 1}}],
                ["seller", {"Spread": {"entity_type": "firm", "first": (h + k) % firms, "over": 1}}]]}));
        }
    }
    groups.push(json!({"entity_type": "authority", "count": 1, "values": [], "stocks": []}));
    groups.push(json!({"entity_type": "reserve", "count": 1, "stocks": [],
        "values": [["money", {"Integer": 100 * UNIT}]]}));
    m["initial"] = Json::Array(groups);
    let money = m["entity_types"][0]["properties"][0].clone();
    m["entity_types"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "reserve", "version": 1, "properties": [money]}));
    for module in m["modules"].as_array_mut().unwrap() {
        if module["id"] == "issued_money" {
            for (name, value) in module["parameters"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .map(|p| {
                    let pair = p.as_array_mut().unwrap();
                    (pair[0].clone(), &mut pair[1])
                })
            {
                if name == "holder" {
                    *value = json!({"String": "household,firm,reserve"});
                }
            }
        }
    }
    Manifest::from_text(&m.to_string()).expect("small manifest")
}

#[test]
fn p7c_file_for_tick_22281_is_labelled_and_its_drop_gives_five_percent_on_the_next_tick_only() {
    use econlab_kernel::Change;
    use serde_json::Value as Json;
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let catalogue = catalogue();
    let text = p7c_text(22_281);
    let file: Json = serde_json::from_str(&text).expect("JSON");
    let helicopter = std::fs::read_to_string(format!("{dir}/ic1-helicopter.json")).unwrap();
    let experiment = Experiment::from_text(&text, &helicopter, &catalogue).expect("valid");

    // Labels: the manifest, the grid, the 125 seeds of ADR 0004, the scenarios and the metrics.
    assert_eq!(file["manifest"], "../ic1-helicopter.json");
    assert_eq!(file["every"], 21);
    assert_eq!(file["days"], 1_260);
    assert_eq!(file["baseline"], "base");
    let seeds: Vec<u64> = (0..125)
        .map(|j| econlab_kernel::hash_text(&format!("lengnick-2013/p7c/{j}")))
        .collect();
    assert_eq!(experiment.seeds(), seeds);
    for (j, seed) in seeds.iter().enumerate() {
        assert_eq!(
            *seed,
            econlab_experiment::branch_seed("lengnick-2013/p7c", j as u64)
        );
    }
    assert_eq!(experiment.scenarios(), ["base", "drop"]);
    assert_eq!(file["scenarios"][0]["overrides"], serde_json::json!([]));
    let pin = |parameter: &str| {
        file["scenarios"][1]["overrides"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["module"] == "issued_money" && o["parameter"] == parameter)
            .unwrap_or_else(|| panic!("no override of {parameter}"))["value"]["Integer"]
            .as_i64()
    };
    assert_eq!(pin("scale_ppm"), Some(50_000));
    assert_eq!(pin("once"), Some(22_282));
    assert_eq!(
        file["scenarios"][1]["overrides"].as_array().unwrap().len(),
        2
    );
    let p7h: Json = serde_json::from_str(
        &std::fs::read_to_string(format!("{dir}/experiments/p7h/0.json")).unwrap(),
    )
    .unwrap();
    let names = |metrics: &Json| -> Vec<String> {
        metrics
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["name"].as_str().unwrap().to_string())
            .collect()
    };
    // G2 (ticket 100): p7c leaves `firm_size` out.
    for series in SERIES {
        assert_eq!(
            names(&file["metrics"]).iter().any(|n| n == series),
            series != "firm_size",
            "metric {series}"
        );
    }
    let mut want = names(&p7h["metrics"]);
    want.push("issued".to_string());
    assert_eq!(names(&file["metrics"]), want, "p7h's metrics, then issued");
    assert_eq!(
        file["metrics"].as_array().unwrap().last().unwrap()["total"],
        serde_json::json!({"entity_type": "authority", "property": "issued", "over": "end"})
    );

    // The drop, on a small economy run to tick 22,281 and saved from the model itself.
    let mut parent = Model::start(small_helicopter(), &catalogue).expect("starts");
    assert_eq!(parent.step_days(22_280).1, None);
    let at_22280 = parent.save().expect("saves");
    assert_eq!(parent.step_days(1).1, None);
    let at_22281 = parent.save().expect("saves");
    let whole = |model: &Model, id: EntityId, name: &str| match model.world().property(id, name) {
        Ok(Value::Integer(v)) => v,
        other => panic!("{name} of {id:?}: {other:?}"),
    };
    let authority = |model: &Model| model.world().living("authority").next().expect("authority");
    let reserve = |model: &Model| model.world().living("reserve").next().expect("reserve");
    // One step from the checkpoint (the day after it; the drop's `once` is 22,282): the issuance's own money changes and the authority's issued.
    let one_tick = |checkpoint: &str, scenario: &str| {
        let parent = Model::load(checkpoint, &catalogue).expect("loads");
        let changed = experiment
            .apply_overrides(scenario, parent.manifest().clone())
            .expect("overrides apply");
        let seed = econlab_experiment::branch_seed("lengnick-2013/p7c", 3);
        let (mut model, _) =
            Model::branch_changed(checkpoint, &catalogue, seed, &changed).expect("branches");
        let (r, a) = (reserve(&model), authority(&model));
        let (reserve_before, issued_before) =
            (whole(&model, r, "money"), whole(&model, a, "issued"));
        let holders: Vec<EntityId> = ["household", "firm", "reserve"]
            .iter()
            .flat_map(|kind| model.world().living(kind).collect::<Vec<_>>())
            .collect();
        let positive = holders
            .iter()
            .filter(|id| whole(&model, **id, "money") * 50_000 / 1_000_000 > 0)
            .count();
        model.step().expect("steps");
        let mut gains = vec![];
        for event in model.take_events() {
            if event.info.kind == "issue" {
                for change in &event.changes {
                    if let Change::Property {
                        name,
                        before: Value::Integer(b),
                        after: Value::Integer(a),
                        ..
                    } = change
                        && name == "money"
                    {
                        // Each holder gains its balance times 50,000 per million, rounded down.
                        assert_eq!(a - b, b * 50_000 / 1_000_000, "balance {b}");
                        gains.push(a - b);
                    }
                }
            }
        }
        let issued = whole(&model, a, "issued") - issued_before;
        (
            reserve_before,
            whole(&model, r, "money"),
            gains,
            issued,
            positive,
        )
    };

    let (before, after, gains, issued, positive) = one_tick(&at_22281, "drop");
    assert_eq!(before, 100 * UNIT);
    assert_eq!(
        after - before,
        5_000_000_000,
        "the reserve gains 5% of 100·10^9"
    );
    assert_eq!(
        gains.len(),
        positive,
        "every holder whose 5% rounds to at least 1 gains"
    );
    assert_eq!(
        issued,
        gains.iter().sum::<i64>(),
        "issued rises by the sum of the gains"
    );
    let (_, _, gains, issued, _) = one_tick(&at_22281, "base");
    assert!(gains.is_empty(), "base issues nothing");
    assert_eq!(issued, 0);
    // From the 22,280 checkpoint the step is day 22,281, the day before `once`: nothing issued.
    let (_, _, gains, issued, _) = one_tick(&at_22280, "drop");
    assert!(gains.is_empty(), "nothing issued on tick 22,281");
    assert_eq!(issued, 0);
}

/// Ticket 100, G3: `circ.json` is the money-circulation run, one seed on IC-1, every day. A two-day
/// cut of it records exactly the two money totals each day, and together they are 106,000 units.
#[test]
fn circ_file_records_money_by_type_every_day_and_money_is_conserved() {
    use serde_json::Value as Json;
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013"
    );
    let text = std::fs::read_to_string(format!("{dir}/experiments/circ.json"))
        .unwrap_or_else(|e| panic!("experiments/circ.json: {e}"));
    let manifest = std::fs::read_to_string(format!("{dir}/ic1.json")).expect("ic1");
    assert_eq!(
        econlab_experiment::manifest_path(&text).expect("manifest path"),
        "../ic1.json"
    );
    let catalogue = catalogue();
    let whole = Experiment::from_text(&text, &manifest, &catalogue).expect("circ parses");
    assert_eq!(
        whole.seeds(),
        vec![econlab_kernel::hash_text("lengnick-2013/circ/0")]
    );
    assert_eq!(whole.every, 1);

    let mut file: Json = serde_json::from_str(&text).expect("JSON");
    file["days"] = Json::from(2);
    let short =
        Experiment::from_text(&file.to_string(), &manifest, &catalogue).expect("short circ");
    let output = econlab_experiment::run(&short, &catalogue).expect("runs");
    let output: Json = serde_json::from_str(&output).expect("output JSON");
    let rows = output["rows"].as_array().expect("rows");
    let metrics: BTreeSet<&str> = rows
        .iter()
        .map(|r| r["metric"].as_str().expect("metric"))
        .collect();
    assert_eq!(metrics, BTreeSet::from(["money_firms", "money_households"]));
    for tick in [1, 2] {
        let total: i64 = ["money_households", "money_firms"]
            .iter()
            .map(|name| {
                let row = rows
                    .iter()
                    .find(|r| r["metric"] == *name && r["tick"] == tick)
                    .unwrap_or_else(|| panic!("no {name} at tick {tick}"));
                row["value"].as_i64().expect("whole number")
            })
            .sum();
        assert_eq!(total, 106_000 * UNIT, "money at day {tick}");
    }
}
