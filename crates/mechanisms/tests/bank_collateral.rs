//! Ticket 123: `bank` with a `collateral` resource installs only with the parameters it needs.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::bank::{collateral_world, firm_holds, firm_wants, workers_asking};
use common::number;
use common::without_property;

fn set_bank(manifest: &mut Manifest, name: &str, value: Option<Value>) {
    let bank = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "bank")
        .unwrap();
    bank.parameters.retain(|(held, _)| held != name);
    if let Some(value) = value {
        bank.parameters.push((name.to_string(), value));
    }
}

fn whole(n: i64) -> Option<Value> {
    Some(Value::Integer(n))
}

fn text(s: &str) -> Option<Value> {
    Some(Value::String(s.to_string()))
}

type Row = (&'static str, fn(&mut Manifest), &'static str);

/// Each change to the collateral world is refused by `bank`, and the reason names the word.
const REFUSED: &[Row] = &[
    (
        "the claim type lacks pledged",
        |m| without_property(m, "loan", "pledged"),
        "pledged",
    ),
    (
        "ltv_bp is missing",
        |m| set_bank(m, "ltv_bp", None),
        "ltv_bp",
    ),
    ("ltv_bp is 0", |m| set_bank(m, "ltv_bp", whole(0)), "ltv_bp"),
    (
        "ltv_bp is above 10,000",
        |m| set_bank(m, "ltv_bp", whole(10_001)),
        "ltv_bp",
    ),
    (
        "the resource is unknown",
        |m| set_bank(m, "collateral", text("ghost")),
        "ghost",
    ),
    (
        "the resource is not storable",
        |m| set_bank(m, "collateral", text("idea")),
        "idea",
    ),
    (
        "worker is missing",
        |m| set_bank(m, "worker", None),
        "worker",
    ),
    ("wage is missing", |m| set_bank(m, "wage", None), "wage"),
    (
        "labour_per_capital is missing",
        |m| set_bank(m, "labour_per_capital", None),
        "labour_per_capital",
    ),
    (
        "labour_per_capital is 0",
        |m| set_bank(m, "labour_per_capital", whole(0)),
        "labour_per_capital",
    ),
];

#[test]
fn collateral_installs_when_valid_and_each_wrong_setup_is_refused_naming_the_problem() {
    assert!(Model::start(collateral_world(), &catalogue()).is_ok());
    let mut wrong = vec![];
    for (case, change, word) in REFUSED {
        let mut manifest = collateral_world();
        change(&mut manifest);
        let (module, said) = match Model::start(manifest, &catalogue()) {
            Err(ManifestError::Install { module, reason }) => (module, reason),
            Err(ManifestError::MissingParameter { module, parameter })
            | Err(ManifestError::InvalidParameter {
                module, parameter, ..
            }) => (module, parameter),
            other => {
                wrong.push(format!("{case}: expected a refusal, got {:?}", other.err()));
                continue;
            }
        };
        if module != "bank" || !said.contains(word) {
            wrong.push(format!(
                "{case}: {module}: {said:?}, wanted bank naming {word:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Ends the fourth worker (entity 7) on day 1, before the bank lends in `planning`.
fn end_worker() -> econlab_model::Module {
    common::module("end_worker", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("end_worker", "demographics", |tick| {
            if tick.number() != 1 {
                return Ok(());
            }
            let worker = tick.entity_ids().nth(7).unwrap();
            let mut tx = tick.begin("end_worker", None, &[], &[])?;
            tx.set_status(worker, econlab_kernel::Status::Ended)?;
            common::finish(tx)
        }));
        Ok(())
    })
}

/// F holds 10 `capital` and 0 money and wants 15,000 (hiring 150 x per 100). Workers ask 60, 75,
/// 90 and 50, and the last is ended on day 1. Returns F's money, the principal and `pledged` of
/// its claim after day 1.
fn day_one(collateral: bool) -> (i64, i64, i64) {
    let mut manifest = collateral_world();
    if !collateral {
        let bank = manifest
            .modules
            .iter_mut()
            .find(|m| m.id == "bank")
            .unwrap();
        bank.parameters.retain(|(name, _)| {
            ![
                "collateral",
                "ltv_bp",
                "worker",
                "wage",
                "labour_per_capital",
            ]
            .contains(&name.as_str())
        });
    }
    firm_wants(&mut manifest, 0, 150);
    firm_holds(&mut manifest, "capital", 10);
    workers_asking(&mut manifest, &[60, 75, 90, 50]);
    manifest.modules.push(common::uses("end_worker"));
    let mut modules = catalogue();
    modules.push(end_worker());
    let mut model = Model::start(manifest, &modules).unwrap();
    let firm = model.world().entity_ids().nth(3).unwrap();
    assert_eq!(model.step(), Ok(1));
    let loans: Vec<_> = model.world().living("loan").collect();
    assert_eq!(loans.len(), 1);
    (
        number(model.world(), firm, "money"),
        number(model.world(), loans[0], "principal"),
        number(model.world(), loans[0], "pledged"),
    )
}

#[test]
fn the_loan_to_value_limit_caps_the_draw_and_pledges_the_units() {
    // Control: without collateral the bank (capital 2,000 at 800 bp, room 25,000) lends all
    // 15,000, so the capital requirement does not bind; any cut below is the collateral limit.
    assert_eq!(day_one(false), (15_000, 15_000, 0));

    // v = 40 x 60 = 2,400 (the ended worker's 50 is ignored); limit = 10 x 2,400 x 5,000 /
    // 10,000 = 12,000; pledged = ceil(12,000 x 10,000 / (2,400 x 5,000)) = 10.
    assert_eq!(day_one(true), (12_000, 12_000, 10));
}

type Plan = Vec<(u64, usize, &'static str, i64)>;

thread_local! {
    static PLAN: std::cell::RefCell<Plan> = const { std::cell::RefCell::new(Vec::new()) };
}

/// On each listed day sets the property of the entity with that position (tick, position,
/// property, value), before the bank lends.
fn plan_module() -> econlab_model::Module {
    common::module("plan", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("plan", "demographics", |tick| {
            let now = tick.number();
            let ids: Vec<_> = tick.entity_ids().collect();
            let mut tx = tick.begin("plan", None, &[], &[])?;
            for (day, at, name, value) in PLAN.with(|plan| plan.borrow().clone()) {
                if day == now {
                    tx.set_property(ids[at], name, Value::Integer(value))?;
                }
            }
            common::finish(tx)
        }));
        Ok(())
    })
}

fn start(mut manifest: Manifest, plan: Plan) -> Model {
    PLAN.with(|held| *held.borrow_mut() = plan);
    manifest.modules.push(common::uses("plan"));
    let mut modules = catalogue();
    modules.push(plan_module());
    Model::start(manifest, &modules).unwrap()
}

/// F (id 3) holds `units` of `capital`, and workers (ids 4...) ask `wages`.
fn one_firm(units: i64, wages: &[i64]) -> Manifest {
    let mut manifest = collateral_world();
    firm_wants(&mut manifest, 0, 0);
    firm_holds(&mut manifest, "capital", units);
    workers_asking(&mut manifest, wages);
    manifest
}

/// F's claims: (principal, pledged) of each.
fn claims(model: &Model) -> Vec<(i64, i64)> {
    let world = model.world();
    world
        .living("loan")
        .map(|id| (number(world, id, "principal"), number(world, id, "pledged")))
        .collect()
}

fn money_of_f(model: &Model) -> i64 {
    number(
        model.world(),
        model.world().entity_ids().nth(3).unwrap(),
        "money",
    )
}

#[test]
fn with_no_active_worker_the_unit_is_worth_nothing_and_nothing_is_lent() {
    let mut model = start(one_firm(10, &[]), vec![(1, 3, "hiring", 50)]);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(claims(&model), vec![]);
    assert_eq!(money_of_f(&model), 0);
}

#[test]
fn pledged_rounds_up_to_just_enough_units() {
    // 5,000 needs 5 units at 12,000 / 10 = 1,200 each (4 secure only 4,800).
    let mut model = start(one_firm(10, &[60, 75, 90]), vec![(1, 3, "hiring", 50)]);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(claims(&model), vec![(5_000, 5)]);
}

#[test]
fn a_top_up_is_capped_by_the_room_left_and_pledges_more() {
    // Day 2: F wants 14,000 and holds 5,000, so asks 9,000; room is 12,000 - 5,000 = 7,000.
    let plan = vec![(1, 3, "hiring", 50), (2, 3, "hiring", 140)];
    let mut model = start(one_firm(10, &[60, 75, 90]), plan);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(claims(&model), vec![(5_000, 5)]);
    assert_eq!(model.step(), Ok(2));
    assert_eq!(claims(&model), vec![(12_000, 10)]);
    assert_eq!(money_of_f(&model), 12_000);
}

#[test]
fn when_the_value_falls_nothing_new_is_lent_and_nothing_is_called_in() {
    // Day 2: the lowest ask drops 60 to 30 (v = 1,200, limit 6,000 < principal 12,000) and F
    // wants 8,000 more. Servicing is on day 30, so none runs.
    let plan = vec![
        (1, 3, "hiring", 150),
        (2, 4, "wage", 30),
        (2, 3, "hiring", 200),
    ];
    let mut model = start(one_firm(10, &[60, 75, 90]), plan);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(claims(&model), vec![(12_000, 10)]);
    model.take_events();
    assert_eq!(model.step(), Ok(2));
    assert!(model.take_events().iter().all(|e| e.info.kind != "lend"));
    assert_eq!(claims(&model), vec![(12_000, 10)]);
    assert_eq!(money_of_f(&model), 12_000);
}

/// Bank capital 1,000 (room 12,500). F0 holds 300 units and draws 12,000 on day 1, leaving room
/// 500. Workers ask 2 (v = 80, 40 of limit a unit). On day 2 the small and the large firm each
/// ask 400. `created` lists the roles in creation order; the large firm holds 25 units (limit
/// 1,000), the small one `small` units. Returns (large, small) money after day 2.
fn rationed(seed: u64, small: i64, created: [&str; 3]) -> (i64, i64) {
    let mut manifest = one_firm(0, &[2]);
    manifest.initial.retain(|group| group.entity_type != "firm");
    let at = manifest.initial.len() - 1; // before the worker
    for (place, role) in created.iter().enumerate() {
        let units = match *role {
            "F0" => 300,
            "large" => 25,
            _ => small,
        };
        let mut group = common::holders("firm", 1, 0);
        group
            .values
            .push(("hiring".to_string(), Value::Integer(0).into()));
        group.stocks.push(("capital".to_string(), units));
        manifest.initial.insert(at + place, group);
    }
    common::set_parameter(&mut manifest, "bank", "capital", Value::Integer(1000));
    manifest.seed = seed;
    let id = |role: &str| 3 + created.iter().position(|r| *r == role).unwrap();
    let plan = vec![
        (1, id("F0"), "hiring", 120),
        (2, id("large"), "hiring", 4),
        (2, id("small"), "hiring", 4),
    ];
    let mut model = start(manifest, plan);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(
        number(
            model.world(),
            model.world().entity_ids().nth(id("F0")).unwrap(),
            "money"
        ),
        12_000
    );
    assert_eq!(model.step(), Ok(2));
    let money = |role: &str| {
        number(
            model.world(),
            model.world().entity_ids().nth(id(role)).unwrap(),
            "money",
        )
    };
    (money("large"), money("small"))
}

#[test]
fn capital_room_and_own_limits_combine_without_order_bias() {
    let order = ["F0", "large", "small"];
    let swapped = ["F0", "small", "large"];
    let mut large_first = 0;
    for seed in 1..=20 {
        // Both have 1,000 of limit: room 500 gives the first drawn 400 and the second 100.
        let (large, small) = rationed(seed, 25, order);
        assert!(
            (large, small) == (400, 100) || (large, small) == (100, 400),
            "seed {seed}: {large}, {small}"
        );
        assert_eq!(
            rationed(seed, 25, order),
            (large, small),
            "seed {seed} repeats"
        );
        large_first += (large == 400) as i32;
        // The ticket's own limit of 50 is not reachable: a unit adds 40 of limit (2 x 40 x
        // 5,000 / 10,000), so the small firm's 1 unit gives 40. It gets 40 whoever goes first.
        assert_eq!(rationed(seed, 1, order), (400, 40), "seed {seed}");
        assert_eq!(rationed(seed, 1, swapped), (400, 40), "seed {seed} swapped");
    }
    assert!(
        (4..=16).contains(&large_first),
        "large first {large_first} of 20"
    );
}

#[derive(Clone)]
enum Act {
    /// Transfer `amount` of `capital` from the entity at the first position to the second.
    Give(usize, usize, i64),
    /// Use: transform `amount` of `capital` into as much `idea` (which expires), for the entity at this position.
    Use(usize, i64),
    /// Wear: remove `amount` of `capital` from the entity at this position.
    Wear(usize, i64),
    /// Set a whole-number property of the entity at this position.
    Set(usize, &'static str, i64),
}

type Outcome = Result<(), econlab_kernel::TransactionError>;

thread_local! {
    static ACTS: std::cell::RefCell<Vec<(u64, Act)>> = const { std::cell::RefCell::new(Vec::new()) };
    static OUTCOMES: std::cell::RefCell<Vec<(u64, Outcome)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Each listed action runs on its day in a transaction of its own, before the bank acts; the
/// commit's outcome is kept, so a refusal by an invariant is seen and the run goes on.
fn mover() -> econlab_model::Module {
    common::module("mover", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("mover", "demographics", |tick| {
            let now = tick.number();
            let ids: Vec<_> = tick.entity_ids().collect();
            for (day, act) in ACTS.with(|acts| acts.borrow().clone()) {
                if day != now {
                    continue;
                }
                let mut tx = tick.begin("mover", None, &[], &[])?;
                match act {
                    Act::Give(from, to, n) => tx.transfer(ids[from], ids[to], "capital", n)?,
                    Act::Use(at, n) => tx.transform(ids[at], &[("capital", n)], &[("idea", n)])?,
                    Act::Wear(at, n) => tx.remove(ids[at], "capital", n)?,
                    Act::Set(at, name, n) => tx.set_property(ids[at], name, Value::Integer(n))?,
                }
                let outcome = tx.commit().map(|_| ());
                OUTCOMES.with(|all| all.borrow_mut().push((now, outcome)));
            }
            Ok(())
        }));
        Ok(())
    })
}

/// F (id 3) holds 10 units, has 1,000 money and wants 7,200, so borrows 6,200 on day 1 and
/// pledges ceil(6,200 / 1,200) = 6 units. H (id 1) is the one given units.
fn lien_model(acts: Vec<(u64, Act)>, repay_bp: i64) -> Model {
    let mut manifest = one_firm(10, &[60, 75, 90]);
    firm_wants(&mut manifest, 1000, 72);
    common::set_parameter(&mut manifest, "bank", "repay_bp", Value::Integer(repay_bp));
    manifest.modules.push(common::uses("mover"));
    let mut modules = catalogue();
    modules.push(mover());
    ACTS.with(|held| *held.borrow_mut() = acts);
    OUTCOMES.with(|held| held.borrow_mut().clear());
    Model::start(manifest, &modules).unwrap()
}

fn outcomes() -> Vec<(u64, Outcome)> {
    OUTCOMES.with(|all| all.borrow().clone())
}

fn units(model: &Model, at: usize) -> i64 {
    let id = model.world().entity_ids().nth(at).unwrap();
    model.world().stock(id, "capital").unwrap()
}

/// True when the refusal is an invariant's and names this claim.
fn names_the_claim(outcome: &Outcome, claim: econlab_kernel::EntityId) -> bool {
    matches!(outcome, Err(econlab_kernel::TransactionError::Invariant { reason, .. })
        if reason.contains(&format!("{claim:?}")))
}

#[test]
fn units_cannot_be_given_away_below_what_the_claim_pledges_but_wear_is_allowed() {
    let acts = vec![
        (2, Act::Give(3, 1, 5)),
        (3, Act::Give(3, 1, 4)),
        (4, Act::Wear(3, 2)),
        (5, Act::Give(3, 1, 1)),
    ];
    let mut model = lien_model(acts, 2500);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(claims(&model), vec![(6_200, 6)]);
    let claim = model.world().living("loan").next().unwrap();

    // 10 held, 6 pledged: giving 5 leaves 5 < 6, refused, and nothing moves.
    assert_eq!(model.step(), Ok(2));
    assert!(names_the_claim(&outcomes()[0].1, claim), "{:?}", outcomes());
    assert_eq!((units(&model, 3), units(&model, 1)), (10, 0));
    // Giving 4 leaves 6.
    assert_eq!(model.step(), Ok(3));
    assert_eq!(outcomes()[1].1, Ok(()));
    assert_eq!((units(&model, 3), units(&model, 1)), (6, 4));
    // Wear is not a transfer: removing 2 leaves 4, below the 6 pledged, and is accepted.
    assert_eq!(model.step(), Ok(4));
    assert_eq!(outcomes()[2].1, Ok(()));
    assert_eq!(units(&model, 3), 4);
    // Now even 1 more away is refused.
    assert_eq!(model.step(), Ok(5));
    assert!(names_the_claim(&outcomes()[3].1, claim), "{:?}", outcomes());
    assert_eq!((units(&model, 3), units(&model, 1)), (4, 4));
}

#[test]
fn once_the_claim_is_repaid_every_unit_can_be_given_away() {
    // Day 2: F stops wanting money, and a gift of 5 is refused while the claim is open. A
    // servicing repaying 100% (tick 30, or near it) clears principal and arrears; on day 35 all
    // 10 units go.
    let acts = vec![
        (2, Act::Set(3, "hiring", 0)),
        (2, Act::Give(3, 1, 5)),
        (35, Act::Give(3, 1, 10)),
    ];
    let mut model = lien_model(acts, 10_000);
    assert_eq!(model.step(), Ok(1));
    let claim = model.world().living("loan").next().unwrap();
    assert_eq!(model.step(), Ok(2));
    assert_eq!(outcomes()[0].1, Ok(()));
    assert!(names_the_claim(&outcomes()[1].1, claim), "{:?}", outcomes());
    for day in 3..=34 {
        assert_eq!(model.step(), Ok(day));
    }
    assert_eq!(claims(&model), vec![], "the claim ends once repaid");
    assert_eq!(model.step(), Ok(35));
    assert_eq!(outcomes()[2].1, Ok(()));
    assert_eq!((units(&model, 3), units(&model, 1)), (0, 10));
}

#[test]
fn a_business_closing_a_debtor_with_pledged_units_stops_the_run_naming_the_claim() {
    // F borrows on day 1 and closes that day in `settlement` (its money is below 20,000): the
    // capital goes to the recipient by a transfer, which the lien refuses.
    let mut manifest = common::bank::business_over_the_bank(20_000);
    firm_wants(&mut manifest, 0, 72);
    firm_holds(&mut manifest, "capital", 10);
    workers_asking(&mut manifest, &[60, 75, 90]);
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    let mut model = Model::start(manifest, &modules).unwrap();
    let error = model.step().unwrap_err();
    let claim = model.world().living("loan").next();
    assert!(claim.is_some(), "no claim was open: {error:?}");
    let told = format!("{error:?}");
    assert!(
        matches!(error, econlab_kernel::StepError::Process { tick: 1, .. })
            && told.contains(&format!("{:?}", claim.unwrap())),
        "{told}"
    );
}

/// Gives the first worker (entity 6) one hour of labour each day, so `business` has a price.
fn offer_labour() -> econlab_model::Module {
    common::module("offer_labour", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("offer_labour", "demographics", |tick| {
            let worker = tick.entity_ids().nth(6).unwrap();
            let mut tx = tick.begin("offer_labour", None, &[], &[])?;
            tx.add(worker, "labour", 1)?;
            common::finish(tx)
        }));
        Ok(())
    })
}

#[test]
fn a_liquidation_sale_of_pledged_units_is_refused_by_the_lien() {
    // F (entity 3) borrows 12,000 on day 1 against its 10 units (pledged 10) and then closes in
    // `settlement`, where `liquidation` first sells it 1 unit for the buyer B (entity 5, rich,
    // no good), at 30% of 40 x 60 = 720. F stays active through the sale, so only the lien can
    // refuse it: it would hold 9 of the 10 pledged.
    let mut manifest = common::bank::business_over_the_bank(20_000);
    firm_wants(&mut manifest, 0, 72);
    firm_holds(&mut manifest, "capital", 10);
    let mut buyer = common::holders("firm", 1, 1_000_000);
    buyer
        .values
        .push(("hiring".to_string(), Value::Integer(0).into()));
    buyer.stocks.push(("capital".to_string(), 10));
    manifest.initial.push(buyer);
    workers_asking(&mut manifest, &[60, 75, 90]);
    let business = manifest.modules.iter_mut().find(|m| m.id == "business");
    business.unwrap().parameters.extend([
        ("liquidation".to_string(), Value::Integer(30)),
        ("worker".to_string(), Value::String("worker".to_string())),
        ("wage".to_string(), Value::String("wage".to_string())),
    ]);
    manifest.modules.push(common::uses("offer_labour"));
    let mut modules = catalogue();
    modules.push(common::bank::allocation_stub());
    modules.push(offer_labour());
    let mut model = Model::start(manifest, &modules).unwrap();
    let error = model.step().unwrap_err();
    let claim = model
        .world()
        .living("loan")
        .next()
        .expect("no claim was open");
    let told = format!("{error:?}");
    assert!(
        matches!(&error, econlab_kernel::StepError::Process { tick: 1, process, .. }
            if process == "business/run")
            && told.contains(&format!("{claim:?} pledges")),
        "{told}"
    );
}

/// F holds `units`, asks for 5,000, and one worker asks `wage`; the bank's `labour_per_capital`
/// and `ltv_bp` are as given. Returns the model after a step, and what the step gave.
fn big_world(units: i64, wage: i64, per_capital: i64, ltv_bp: i64) -> Model {
    let mut manifest = one_firm(units, &[wage]);
    firm_wants(&mut manifest, 0, 50);
    for (name, value) in [("labour_per_capital", per_capital), ("ltv_bp", ltv_bp)] {
        common::set_parameter(&mut manifest, "bank", name, Value::Integer(value));
    }
    Model::start(manifest, &catalogue()).unwrap()
}

#[test]
fn a_product_beyond_i64_is_computed_in_i128_and_a_limit_that_fits_is_exact() {
    // v = 40 x 25,000 = 10^6; 10^12 units x 10^6 x 10,000 = 10^22 needs i128, and the limit
    // 10^18 fits i64, so F gets its 5,000 and pledges ceil(5,000 x 10^4 / (10^6 x 10^4)) = 1.
    let mut model = big_world(1_000_000_000_000, 25_000, 40, 10_000);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(claims(&model), vec![(5_000, 1)]);
    assert_eq!(money_of_f(&model), 5_000);
}

#[test]
fn a_limit_beyond_i64_stops_the_run_with_an_error() {
    // v = 40 x 25,000,000 = 10^9; 10^12 x 10^9 x 10,000 / 10,000 = 10^21 does not fit i64.
    let mut model = big_world(1_000_000_000_000, 25_000_000, 40, 10_000);
    let error = model.step();
    assert!(
        matches!(&error, Err(econlab_kernel::StepError::Process { tick: 1, process, .. })
            if process.starts_with("bank")),
        "{error:?}"
    );
    assert_eq!(claims(&model), vec![]);
    assert_eq!(money_of_f(&model), 0);
}

#[test]
fn a_product_beyond_i128_stops_the_run_with_an_error_not_a_panic() {
    // v = i64::MAX and 9 x 10^18 units: 9 x 10^18 x 9.2 x 10^18 x 5,000 is about 4 x 10^41,
    // above i128::MAX (1.7 x 10^38).
    let mut model = big_world(9_000_000_000_000_000_000, i64::MAX, 1, 5_000);
    let error = model.step();
    assert!(
        matches!(&error, Err(econlab_kernel::StepError::Process { tick: 1, process, .. })
            if process.starts_with("bank")),
        "{error:?}"
    );
    assert_eq!(claims(&model), vec![]);
}

/// Four firms (ids 3 to 6) holding 10 units each, driven by `churn` (arrears, catching up,
/// changing `hiring`), and three workers (ids 7 to 9) asking 60, 75 and 90. On day 100 the
/// lowest ask falls to 1, so v drops from 2,400 to 40 and every limit collapses.
fn churning_world(repay_bp: i64) -> (Manifest, Vec<econlab_model::Module>) {
    let mut manifest = collateral_world();
    firm_wants(&mut manifest, 0, 0);
    firm_holds(&mut manifest, "capital", 10);
    let firms = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "firm");
    firms.unwrap().count = 4;
    workers_asking(&mut manifest, &[60, 75, 90]);
    common::set_parameter(&mut manifest, "bank", "repay_bp", Value::Integer(repay_bp));
    PLAN.with(|plan| *plan.borrow_mut() = vec![(100, 7, "wage", 1)]);
    for id in ["churn", "plan"] {
        manifest.modules.push(common::uses(id));
    }
    let mut modules = catalogue();
    modules.push(common::bank::churn());
    modules.push(plan_module());
    (manifest, modules)
}

#[test]
fn the_books_balance_every_tick_of_a_year_with_collateral_and_a_fall_in_wages() {
    use econlab_mechanisms::accounting::{balance_sheet, flows};
    let (manifest, modules) = churning_world(10_000);
    let mut model = Model::start(manifest, &modules).unwrap();
    model.take_events();
    let (mut pledged_before, mut pledged_after) = (false, false);
    for tick in 1..=360 {
        assert_eq!(model.step(), Ok(tick), "the tick-end check passes");
        let events = model.take_events();
        let sheet = balance_sheet(&model).unwrap();
        for name in ["money", "reserves", "claims"] {
            let row = sheet.rows.iter().find(|row| row.name == name).unwrap();
            assert_eq!(row.total, 0, "tick {tick}: {name}");
        }
        for row in &flows(&model, &events).unwrap().rows {
            assert_eq!(row.total, 0, "tick {tick}: flow {}", row.name);
        }
        let open = claims(&model);
        let owed: i64 = open.iter().map(|c| c.0).sum();
        let lender = model.world().entity_ids().nth(2).unwrap();
        let row = sheet.rows.iter().find(|row| row.name == "claims").unwrap();
        let held = row
            .cells
            .iter()
            .find(|(who, _)| *who == lender)
            .map_or(0, |c| c.1);
        assert_eq!(held, owed, "tick {tick}: loans");
        let pledges = open.iter().any(|c| c.1 > 0);
        if tick < 100 {
            pledged_before |= pledges;
        } else {
            pledged_after |= pledges;
        }
    }
    assert!(pledged_before, "firms pledged units before the fall");
    assert!(
        pledged_after,
        "claims pledging units stayed open after the fall"
    );
}

#[test]
fn a_world_with_pledged_claims_saved_mid_run_matches_an_uninterrupted_run() {
    let (manifest, modules) = churning_world(2_500);
    let mut whole = Model::start(manifest.clone(), &modules).unwrap();
    let mut days = vec![];
    for day in 1..=210 {
        assert_eq!(whole.step(), Ok(day));
        days.push((
            common::observe(&whole),
            format!("{:?}", whole.take_events()),
        ));
    }

    let mut model = Model::start(manifest, &modules).unwrap();
    for _ in 1..=155 {
        model.step().unwrap();
        model.take_events();
    }
    assert!(
        claims(&model).iter().any(|c| c.1 > 0),
        "a claim holds pledged units"
    );
    let text = model.save().unwrap();
    let mut loaded = Model::load(&text, &modules).unwrap();
    assert_eq!(loaded.tick(), 155);
    assert_eq!(loaded.save().unwrap(), text);
    for day in 156..=210 {
        assert_eq!(loaded.step(), Ok(day));
        assert_eq!(
            common::observe(&loaded),
            days[day as usize - 1].0,
            "state on day {day}"
        );
        assert_eq!(
            format!("{:?}", loaded.take_events()),
            days[day as usize - 1].1,
            "events on day {day}"
        );
    }
}

#[test]
fn units_used_up_in_a_transformation_are_not_a_transfer_and_are_allowed() {
    let acts = vec![(2, Act::Use(3, 5)), (3, Act::Give(3, 1, 1))];
    let mut model = lien_model(acts, 2500);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(claims(&model), vec![(6_200, 6)]);
    let claim = model.world().living("loan").next().unwrap();
    // 10 held, 6 pledged: using 5 leaves 5, below the lien, and is accepted.
    assert_eq!(model.step(), Ok(2));
    assert_eq!(outcomes()[0].1, Ok(()));
    assert_eq!(units(&model, 3), 5);
    // Giving 1 away is now refused.
    assert_eq!(model.step(), Ok(3));
    assert!(names_the_claim(&outcomes()[1].1, claim), "{:?}", outcomes());
    assert_eq!(units(&model, 3), 5);
}

#[test]
fn pledged_never_falls_while_the_claim_is_open_even_when_units_gain_value() {
    // Day 1: 5,000 at v 2,400 pledges 5. Day 2: the only ask rises to 600, so v = 24,000, and F
    // wants 1,000 more (6,000 against its 5,000). The draw alone would need 1 unit; 5 stay.
    let plan = vec![
        (1, 3, "hiring", 50),
        (2, 4, "wage", 600),
        (2, 3, "hiring", 60),
    ];
    let mut model = start(one_firm(10, &[60]), plan);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(claims(&model), vec![(5_000, 5)]);
    assert_eq!(model.step(), Ok(2));
    assert_eq!(claims(&model), vec![(6_000, 5)]);
}
