//! A world with `population` as its only module, for the population tests.
//!
//! Entities are created in this order, so ids run 0, 1, 2...: the households, the age rows, the
//! recipient (type "state"), then the people.

use econlab_kernel::{EntityId, EntityType, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Manifest, Model, ModuleUse};

/// One row of the age table.
#[derive(Clone)]
pub struct Row {
    pub from: i64,
    pub births: i64,
    pub deaths: i64,
    pub need: i64,
    pub hours: i64,
}

pub fn row(from: i64, births: i64, deaths: i64, need: i64, hours: i64) -> Row {
    Row {
        from,
        births,
        deaths,
        need,
        hours,
    }
}

/// The table of the ticket: children, adults, the old.
pub fn rows() -> Vec<Row> {
    vec![
        row(0, 0, 200, 2, 0),
        row(20, 5000, 300, 3, 8),
        row(65, 0, 6000, 2, 0),
    ]
}

/// A household's starting money and bread, with `need` and `hours` left for the module to set.
#[derive(Clone)]
pub struct Home {
    pub money: i64,
    pub bread: i64,
}

pub fn home(money: i64, bread: i64) -> Home {
    Home { money, bread }
}

/// A person born at `born` (0 or below if alive at the start), living in household number
/// `home` (counted from 0), or placed by the module if `None`.
#[derive(Clone)]
pub struct Person {
    pub born: i64,
    pub home: Option<usize>,
    /// The number of an earlier person, who is this one's parent.
    pub parent: Option<usize>,
}

pub fn person(born: i64, home: Option<usize>) -> Person {
    Person {
        born,
        home,
        parent: None,
    }
}

/// A person whose parent is the earlier person number `parent`.
pub fn child(born: i64, home: Option<usize>, parent: usize) -> Person {
    Person {
        parent: Some(parent),
        ..person(born, home)
    }
}

#[derive(Clone)]
pub struct Spec {
    pub rows: Vec<Row>,
    pub homes: Vec<Home>,
    pub people: Vec<Person>,
    /// Starting money and bread of the recipient.
    pub state: Home,
    /// Whether the `money` parameter is given.
    pub money: bool,
    pub every: String,
    pub year: String,
    pub adult_age: i64,
    pub seed: u64,
}

/// No households or people yet; the ticket's table; money off; every month; adults from 20.
pub fn spec() -> Spec {
    Spec {
        rows: rows(),
        homes: vec![],
        people: vec![],
        state: home(0, 0),
        money: false,
        every: "month".to_string(),
        year: "year".to_string(),
        adult_age: 20,
        seed: 1,
    }
}

/// The entity with this identifier, if the world has issued it.
pub fn id(number: u64) -> EntityId {
    serde_json::from_value(serde_json::json!(number)).unwrap()
}

impl Spec {
    pub fn household_id(&self, number: usize) -> EntityId {
        id(number as u64)
    }

    pub fn row_id(&self, number: usize) -> EntityId {
        id((self.homes.len() + number) as u64)
    }

    pub fn state_id(&self) -> EntityId {
        id((self.homes.len() + self.rows.len()) as u64)
    }

    pub fn person_id(&self, number: usize) -> EntityId {
        id(self.person_number(number))
    }

    /// The identifier of the person, as a number.
    pub fn person_number(&self, number: usize) -> u64 {
        (self.homes.len() + self.rows.len() + 1 + number) as u64
    }

    /// The manifest: `village()`'s resources, phases and calendar (plus month = 30 and
    /// year = 360), with only `population` listed and every other category absent.
    pub fn manifest(&self) -> Manifest {
        let base = village();
        let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
        let mut parameters = vec![
            text("person", "person"),
            text("household", "household"),
            text("ages", "ages"),
            text("recipient", "state"),
            text("good", "bread"),
            text("year", &self.year),
            text("every", &self.every),
            ("adult_age".to_string(), Value::Integer(self.adult_age)),
        ];
        if self.money {
            parameters.push(text("money", "money"));
        }

        let mut calendar = base.calendar;
        for (name, ticks) in [("month", 30), ("year", 360)] {
            calendar.periods.push(econlab_kernel::Period {
                name: name.to_string(),
                ticks,
            });
        }

        let whole = |name: &str, mutable: bool, max: Option<i64>| Property {
            name: name.to_string(),
            value_type: ValueType::Integer { min: Some(0), max },
            optional: false,
            default: Value::Integer(0),
            unit: None,
            mutable,
        };
        let reference = |name: &str| Property {
            name: name.to_string(),
            value_type: ValueType::Reference,
            optional: true,
            default: Value::Null,
            unit: None,
            mutable: true,
        };
        let kind = |name: &str, properties| EntityType {
            name: name.to_string(),
            version: 1,
            properties,
        };
        let mut household = vec![whole("need", true, None), whole("hours", true, None)];
        let mut state = vec![];
        if self.money {
            household.push(whole("money", true, None));
            state.push(whole("money", true, None));
        }
        let born = Property {
            name: "born".to_string(),
            value_type: ValueType::Integer {
                min: None,
                max: None,
            },
            optional: false,
            default: Value::Integer(0),
            unit: None,
            mutable: false,
        };
        let entity_types = vec![
            kind("household", household),
            kind(
                "ages",
                vec![
                    whole("from", false, None),
                    whole("births", false, Some(100_000)),
                    whole("deaths", false, Some(100_000)),
                    whole("need", false, None),
                    whole("hours", false, None),
                ],
            ),
            kind("state", state),
            kind("person", vec![born, reference("home"), reference("parent")]),
        ];

        let whole_value = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
        let group = |entity_type: &str, values: Vec<(String, Value)>, bread: i64| EntityGroup {
            entity_type: entity_type.to_string(),
            count: 1,
            values,
            stocks: if bread > 0 {
                vec![("bread".to_string(), bread)]
            } else {
                vec![]
            },
        };
        let held = |start: &Home| {
            let mut values = vec![];
            if self.money {
                values.push(whole_value("money", start.money));
            }
            values
        };
        let mut initial = vec![];
        for start in &self.homes {
            let mut values = vec![whole_value("need", 0), whole_value("hours", 0)];
            values.extend(held(start));
            initial.push(group("household", values, start.bread));
        }
        for row in &self.rows {
            let values = [
                ("from", row.from),
                ("births", row.births),
                ("deaths", row.deaths),
                ("need", row.need),
                ("hours", row.hours),
            ]
            .map(|(name, value)| whole_value(name, value))
            .to_vec();
            initial.push(group("ages", values, 0));
        }
        initial.push(group("state", held(&self.state), self.state.bread));
        for who in &self.people {
            let mut values = vec![whole_value("born", who.born)];
            if let Some(number) = who.home {
                values.push((
                    "home".to_string(),
                    Value::Reference(self.household_id(number)),
                ));
            }
            if let Some(number) = who.parent {
                values.push((
                    "parent".to_string(),
                    Value::Reference(self.person_id(number)),
                ));
            }
            initial.push(group("person", values, 0));
        }

        Manifest {
            name: "population".to_string(),
            modules: vec![ModuleUse {
                id: "population".to_string(),
                version: 1,
                parameters,
            }],
            absent: [
                Category::Behavior,
                Category::Information,
                Category::Production,
                Category::Allocation,
                Category::Finance,
                Category::Ownership,
                Category::Institutions,
                Category::ExternalSector,
            ]
            .to_vec(),
            entity_types,
            initial,
            calendar,
            seed: self.seed,
            ..base
        }
    }

    /// `base` (a village, whose first entities are its households, one per `home` number used by
    /// the people) with `population` added: the people, the table and the recipient of this spec.
    pub fn added_to(&self, mut base: Manifest) -> Manifest {
        let added = self.manifest();
        base.absent
            .retain(|category| *category != Category::Demographics);
        base.calendar.periods = added.calendar.periods;
        for kind in &mut base.entity_types {
            if kind.name == "household" {
                for property in &mut kind.properties {
                    if property.name == "need" || property.name == "hours" {
                        property.mutable = true;
                    }
                }
            }
        }
        base.entity_types.extend(
            added
                .entity_types
                .into_iter()
                .filter(|k| k.name != "household"),
        );
        base.initial.extend(added.initial);
        base.modules.extend(added.modules);
        base
    }

    /// Starts the model, with the real catalogue.
    pub fn start(&self) -> Result<Model, econlab_model::ManifestError> {
        Model::start(self.manifest(), &catalogue())
    }
}
