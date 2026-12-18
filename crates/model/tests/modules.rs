use std::sync::atomic::{AtomicUsize, Ordering};

use econlab_kernel::{
    Change, EntityId, EntityType, Invariant, Property, Random, RegistrationError, Resource,
    ResourceNature, ScheduleError, StepError, Tick, TransactionInfo, Value, ValueType,
};
mod common;
use common::{Installed, bare_manifest, module, process, uses};
use econlab_model::{EntityGroup, Manifest, ManifestError, Model, Module, Setup};

fn optional(name: &str, value_type: ValueType) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    }
}

fn whole() -> ValueType {
    ValueType::Integer {
        min: None,
        max: None,
    }
}

/// Modules plus a world holding `types`, one entity of the first type if `pots`, 1 gold each.
fn manifest(modules: &[&str], types: Vec<EntityType>, pots: u32) -> Manifest {
    let first = types[0].name.clone();
    Manifest {
        modules: modules.iter().map(|id| uses(id)).collect(),
        entity_types: types,
        resources: vec![Resource {
            name: "gold".to_string(),
            unit: "g".to_string(),
            nature: ResourceNature::Consumable,
            storable: true,
            transformable: true,
            transferable: true,
            location_dependent: false,
        }],
        initial: vec![EntityGroup {
            entity_type: first,
            count: pots,
            values: vec![],
            stocks: vec![("gold".to_string(), 1)],
        }],
        ..bare_manifest()
    }
}

fn pot_type() -> EntityType {
    EntityType {
        name: "Pot".to_string(),
        version: 1,
        properties: vec![optional("note", ValueType::String)],
    }
}

fn info(kind: &str, tick: u64) -> TransactionInfo {
    TransactionInfo {
        kind: kind.to_string(),
        tick,
        source: None,
        related: vec![],
        causes: vec![],
    }
}

fn first_entity(setup: &mut Setup<'_>) -> EntityId {
    setup.world().entity_ids().next().unwrap()
}

/// Appends the module id to the first entity's note, in a transaction at tick 0.
fn tag(setup: &mut Setup<'_>, id: &str) -> Installed {
    let pot = first_entity(setup);
    let world = setup.world();
    let old = match world.property(pot, "note")? {
        Value::String(text) => text,
        _ => String::new(),
    };
    let mut tx = world.begin(info("tag", 0))?;
    tx.set_property(pot, "note", Value::String(old + id))?;
    tx.commit()?;
    Ok(())
}

/// Adds as much gold as the first entity holds, so it doubles.
fn double(tick: &mut Tick<'_>) -> Installed {
    let pot = tick.entity_ids().next().unwrap();
    let held = tick.stock(pot, "gold")?;
    let mut tx = tick.begin("work", None, &[], &[])?;
    tx.add(pot, "gold", held)?;
    tx.commit()?;
    Ok(())
}

fn add_one(tick: &mut Tick<'_>) -> Installed {
    let pot = tick.entity_ids().next().unwrap();
    let mut tx = tick.begin("work", None, &[], &[])?;
    tx.add(pot, "gold", 1)?;
    tx.commit()?;
    Ok(())
}

fn install_a(setup: &mut Setup<'_>) -> Installed {
    tag(setup, "a")?;
    setup.add_process(process("work", "first", "day", 0, double));
    Ok(())
}

fn install_b(setup: &mut Setup<'_>) -> Installed {
    tag(setup, "b")?;
    setup.add_process(process("work", "first", "week", 3, add_one));
    Ok(())
}

/// Starts modules a and b, listed in `order`, from a catalogue that lists b first.
fn run_ab(order: &[&str]) -> (Model, Vec<String>) {
    let catalogue = [module("b", install_b), module("a", install_a)];
    let mut model = Model::start(manifest(order, vec![pot_type()], 1), &catalogue).unwrap();
    let kinds = model
        .world()
        .events()
        .iter()
        .map(|event| event.info.kind.clone())
        .collect();
    let pot = model.world().entity_ids().next().unwrap();
    let mut stocks = vec![];
    for _ in 0..4 {
        model.step().unwrap();
        stocks.push(model.world().stock(pot, "gold").unwrap().to_string());
    }
    let note = format!("{:?}", model.world().property(pot, "note").unwrap());
    stocks.push(note);
    (model, [kinds, stocks].concat())
}

#[test]
fn modules_install_in_manifest_order_and_their_same_named_processes_run_in_that_order() {
    // Gold starts at 1. Tick 3 runs a's doubling and b's +1 (b's week offset is 3).
    let (_, ab) = run_ab(&["a", "b"]);
    assert_eq!(
        ab,
        ["setup", "tag", "tag", "2", "4", "9", "18", "String(\"ab\")"]
    );
    let (_, ba) = run_ab(&["b", "a"]);
    assert_eq!(
        ba,
        [
            "setup",
            "tag",
            "tag",
            "2",
            "4",
            "10",
            "20",
            "String(\"ba\")"
        ]
    );
}

fn install_boom(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(process(
        "boom",
        "second",
        "day",
        0,
        |_| Err("kaboom".into()),
    ));
    Ok(())
}

#[test]
fn the_kernel_sees_processes_as_module_id_slash_process_name() {
    let catalogue = [module("m", install_boom)];
    let mut model = Model::start(manifest(&["m"], vec![pot_type()], 0), &catalogue).unwrap();
    assert_eq!(
        model.step(),
        Err(StepError::Process {
            tick: 1,
            phase: "second".to_string(),
            process: "m/boom".to_string(),
            reason: "kaboom".to_string(),
        })
    );
}

static LATE_INSTALLS: AtomicUsize = AtomicUsize::new(0);

fn install_fails(_: &mut Setup<'_>) -> Installed {
    Err("boom".into())
}

fn install_late(_: &mut Setup<'_>) -> Installed {
    LATE_INSTALLS.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

fn install_bad_phase(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(process("x", "nowhere", "day", 0, |_| Ok(())));
    Ok(())
}

fn install_after_tick_one(setup: &mut Setup<'_>) -> Installed {
    let mut tx = setup.world().begin(info("late", 1))?;
    tx.create_entity("Pot", &[])?;
    tx.commit()?;
    Ok(())
}

#[test]
fn bad_modules_are_refused_with_messages_that_name_them() {
    let start = |modules: &[&str], types: Vec<EntityType>, catalogue: &[Module]| {
        Model::start(manifest(modules, types, 0), catalogue)
            .err()
            .unwrap()
    };
    let catalogue = [
        module("bad", install_fails),
        module("late", install_late),
        module("p", install_bad_phase),
        module("t", install_after_tick_one),
    ];

    let unknown = start(&["ghost"], vec![pot_type()], &catalogue);
    assert_eq!(unknown, ManifestError::UnknownModule("ghost".to_string()));
    assert!(unknown.to_string().contains("ghost"), "{unknown}");

    // Modules are checked (step 2) before the registrations (step 5).
    let both = start(&["ghost"], vec![pot_type(), pot_type()], &catalogue);
    assert_eq!(both, unknown);

    let failed = start(&["bad", "late"], vec![pot_type()], &catalogue);
    assert_eq!(
        failed,
        ManifestError::Install {
            module: "bad".to_string(),
            reason: "boom".to_string(),
        }
    );
    assert!(failed.to_string().contains("bad"), "{failed}");
    assert!(failed.to_string().contains("boom"), "{failed}");
    assert_eq!(LATE_INSTALLS.load(Ordering::SeqCst), 0);

    let phase = start(&["p"], vec![pot_type()], &catalogue);
    assert_eq!(
        phase,
        ManifestError::Schedule(ScheduleError::UnknownPhase {
            process: "p/x".to_string(),
            phase: "nowhere".to_string(),
        })
    );
    assert!(phase.to_string().contains("p/x"), "{phase}");
    assert!(phase.to_string().contains("nowhere"), "{phase}");

    let ran = start(&["t"], vec![pot_type()], &catalogue);
    assert_eq!(
        ran,
        ManifestError::Schedule(ScheduleError::AlreadyRan { last: 1 })
    );
    assert!(ran.to_string().contains('1'), "{ran}");

    let messages = [&unknown, &failed, &phase, &ran].map(|e| e.to_string());
    for (i, a) in messages.iter().enumerate() {
        for b in &messages[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

/// Draws from the setup stream "s" and keeps the number in the first entity's `property`.
fn draw(setup: &mut Setup<'_>, property: &str) -> Installed {
    let drawn = setup.random("s").next_u64() as i64;
    let slot = first_entity(setup);
    let mut tx = setup.world().begin(info("draw", 0))?;
    tx.set_property(slot, property, Value::Integer(drawn))?;
    tx.commit()?;
    Ok(())
}

fn install_draw_a(setup: &mut Setup<'_>) -> Installed {
    draw(setup, "a_draw")
}

fn install_draw_b(setup: &mut Setup<'_>) -> Installed {
    draw(setup, "b_draw")
}

#[test]
fn same_named_setup_streams_of_two_modules_draw_different_numbers() {
    let slot = EntityType {
        name: "Slot".to_string(),
        version: 1,
        properties: vec![optional("a_draw", whole()), optional("b_draw", whole())],
    };
    let catalogue = [module("a", install_draw_a), module("b", install_draw_b)];
    let model = Model::start(manifest(&["a", "b"], vec![slot], 1), &catalogue).unwrap();
    let world = model.world();
    let id = world.entity_ids().next().unwrap();

    let a = world.property(id, "a_draw");
    let b = world.property(id, "b_draw");
    assert_eq!(
        a,
        Ok(Value::Integer(Random::new(42, "a/s").next_u64() as i64))
    );
    assert_eq!(
        b,
        Ok(Value::Integer(Random::new(42, "b/s").next_u64() as i64))
    );
    assert_ne!(a, b);
}

fn install_unnamed(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(process("", "first", "day", 0, |_| Ok(())));
    Ok(())
}

#[test]
fn a_process_without_a_name_is_refused_as_the_kernel_refuses_it() {
    let catalogue = [module("m", install_unnamed)];
    let error = Model::start(manifest(&["m"], vec![pot_type()], 0), &catalogue)
        .err()
        .unwrap();
    assert_eq!(
        error,
        ManifestError::Schedule(ScheduleError::EmptyProcessName)
    );
    assert!(!error.to_string().is_empty());
}

/// An invariant that refuses any change that sets the note to `bad`, saying `reason`.
fn refuses_note(name: &str, bad: &'static str, reason: &'static str) -> Invariant {
    Invariant {
        name: name.to_string(),
        check: Box::new(move |_, changes| {
            let refused = changes.iter().any(|change| {
                matches!(change, Change::Property { name, after: Value::String(text), .. }
                    if name == "note" && text == bad)
            });
            if refused { Err(reason.into()) } else { Ok(()) }
        }),
    }
}

fn install_limit_a(setup: &mut Setup<'_>) -> Installed {
    setup.add_invariant(refuses_note("limit", "x", "a refuses x"))?;
    Ok(())
}

fn install_limit_b(setup: &mut Setup<'_>) -> Installed {
    setup.add_invariant(refuses_note("limit", "y", "b refuses y"))?;
    Ok(())
}

/// Adds a process that sets the first entity's note to `text` at tick 1.
fn add_poke(setup: &mut Setup<'_>, text: &'static str) {
    setup.add_process(process(
        "poke",
        "first",
        "day",
        0,
        move |tick: &mut Tick<'_>| {
            if tick.number() == 1 {
                let pot = tick.entity_ids().next().unwrap();
                let mut tx = tick.begin("poke", None, &[], &[])?;
                tx.set_property(pot, "note", Value::String(text.to_string()))?;
                tx.commit()?;
            }
            Ok(())
        },
    ));
}

fn install_poke_x(setup: &mut Setup<'_>) -> Installed {
    add_poke(setup, "x");
    Ok(())
}

fn install_poke_y(setup: &mut Setup<'_>) -> Installed {
    add_poke(setup, "y");
    Ok(())
}

fn install_poke_z(setup: &mut Setup<'_>) -> Installed {
    add_poke(setup, "z");
    Ok(())
}

/// Steps a model of `modules` once and returns the failure text, if any.
fn first_step(modules: &[&str], catalogue: &[Module]) -> Result<u64, String> {
    let mut model = Model::start(manifest(modules, vec![pot_type()], 1), catalogue).unwrap();
    model.step().map_err(|error| match error {
        StepError::Process {
            tick: 1, reason, ..
        } => reason,
        other => panic!("unexpected {other:?}"),
    })
}

#[test]
fn two_modules_can_use_the_same_invariant_name_and_both_checks_are_active() {
    let catalogue = [
        module("a", install_limit_a),
        module("b", install_limit_b),
        module("px", install_poke_x),
        module("py", install_poke_y),
        module("pz", install_poke_z),
    ];
    let refused_x = first_step(&["a", "b", "px"], &catalogue).unwrap_err();
    assert!(refused_x.contains("a/limit"), "{refused_x}");
    assert!(refused_x.contains("a refuses x"), "{refused_x}");

    let refused_y = first_step(&["a", "b", "py"], &catalogue).unwrap_err();
    assert!(refused_y.contains("b/limit"), "{refused_y}");
    assert!(refused_y.contains("b refuses y"), "{refused_y}");

    assert_eq!(first_step(&["a", "b", "pz"], &catalogue), Ok(1));
}

fn install_repeats_and_blanks(setup: &mut Setup<'_>) -> Installed {
    setup.add_invariant(refuses_note("limit", "x", "d refuses x"))?;
    let refuse_all = |name: &str| Invariant {
        name: name.to_string(),
        check: Box::new(|_, _| Err("the repeat refuses everything".into())),
    };
    assert_eq!(
        setup.add_invariant(refuse_all("limit")),
        Err(RegistrationError::DuplicateInvariant("d/limit".to_string()))
    );
    // An empty name stays empty, as for processes.
    assert_eq!(
        setup.add_invariant(refuse_all("")),
        Err(RegistrationError::EmptyInvariantName)
    );
    Ok(())
}

#[test]
fn a_module_repeating_or_blanking_an_invariant_name_is_refused_and_the_first_still_works() {
    let catalogue = [
        module("d", install_repeats_and_blanks),
        module("px", install_poke_x),
        module("pz", install_poke_z),
    ];
    // The refused checks are not active; the first one is.
    assert_eq!(first_step(&["d", "pz"], &catalogue), Ok(1));
    let refused = first_step(&["d", "px"], &catalogue).unwrap_err();
    assert!(
        refused.contains("d/limit") && refused.contains("d refuses x"),
        "{refused}"
    );
}

fn install_reads_calendar(setup: &mut Setup<'_>) -> Installed {
    assert_eq!(setup.ticks("day"), Some(1));
    assert_eq!(setup.ticks("week"), Some(7));
    assert_eq!(setup.ticks("month"), None);
    assert_eq!(setup.ticks(""), None);
    Ok(())
}

#[test]
fn a_module_can_read_the_length_of_the_unit_and_of_each_period_in_ticks() {
    let catalogue = [module("m", install_reads_calendar)];
    Model::start(manifest(&["m"], vec![pot_type()], 0), &catalogue).unwrap();
}
