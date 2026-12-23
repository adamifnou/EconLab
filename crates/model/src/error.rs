//! Why a manifest was refused.

use std::fmt;

use crate::manifest::Category;
use crate::module::Interface;
use econlab_kernel::{
    RegistrationError, RestoreError, ScheduleError, TransactionError, ValueError,
};

#[derive(Debug, Clone, PartialEq)]
pub enum ManifestError {
    UnknownModule(String),
    Conflict {
        module: String,
        with: String,
    },
    UndeclaredCategory(Category),
    UsedCategory {
        category: Category,
        module: String,
    },
    WrongModuleVersion {
        module: String,
        wanted: u32,
        available: u32,
    },
    DuplicateModule(String),
    MissingInterface {
        module: String,
        interface: Interface,
    },
    UnknownParameter {
        module: String,
        parameter: String,
    },
    DuplicateParameter {
        module: String,
        parameter: String,
    },
    MissingParameter {
        module: String,
        parameter: String,
    },
    InvalidParameter {
        module: String,
        parameter: String,
        reason: ValueError,
    },
    Install {
        module: String,
        reason: String,
    },
    EmptyName,
    WrongEngine {
        wanted: String,
        running: String,
    },
    Registration(RegistrationError),
    Initial(TransactionError),
    /// A spread in a starting group (1-based) cannot be followed.
    BadSpread {
        group: usize,
        entity_type: String,
        reason: &'static str,
    },
    /// A `Between` in a starting group (1-based) cannot be drawn from.
    BadRange {
        group: usize,
        entity_type: String,
        reason: &'static str,
    },
    /// A rule that cannot work; `reason` says why and names the culprit.
    Rule {
        rule: String,
        reason: String,
    },
    Schedule(ScheduleError),
    /// A phase name that is empty or contains `/`, which could clash with a module process name.
    BadPhase(String),
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "the model needs a name"),
            Self::WrongEngine { wanted, running } => write!(
                f,
                "the model wants engine version {wanted} but this is version {running}"
            ),
            Self::Registration(reason) => {
                write!(
                    f,
                    "an entity type or resource cannot be registered: {reason}"
                )
            }
            Self::BadSpread {
                group,
                entity_type,
                reason,
            } => write!(
                f,
                "starting group {group} ({entity_type}) has a spread that {reason}"
            ),
            Self::BadRange {
                group,
                entity_type,
                reason,
            } => write!(
                f,
                "starting group {group} ({entity_type}) has a range that {reason}"
            ),
            Self::Rule { rule, reason } => write!(f, "rule {rule} {reason}"),
            Self::Initial(reason) => write!(f, "the initial entities cannot be created: {reason}"),
            Self::UnknownModule(id) => write!(f, "module {id} is not in the catalogue"),
            Self::WrongModuleVersion {
                module,
                wanted,
                available,
            } => write!(
                f,
                "module {module} is asked for at version {wanted} but the catalogue has version {available}"
            ),
            Self::DuplicateModule(id) => write!(f, "module {id} is listed more than once"),
            Self::MissingInterface { module, interface } => write!(
                f,
                "module {module} requires interface {} version {}, which no earlier module provides",
                interface.name, interface.version
            ),
            Self::Conflict { module, with } => {
                write!(
                    f,
                    "modules {module} and {with} conflict and cannot both be listed"
                )
            }
            Self::UndeclaredCategory(category) => write!(
                f,
                "category {category:?} is neither used by a listed module nor declared absent"
            ),
            Self::UsedCategory { category, module } => write!(
                f,
                "category {category:?} is declared absent but module {module} belongs to it"
            ),
            Self::UnknownParameter { module, parameter } => {
                write!(f, "module {module} has no parameter {parameter}")
            }
            Self::DuplicateParameter { module, parameter } => {
                write!(f, "parameter {parameter} of module {module} is given twice")
            }
            Self::MissingParameter { module, parameter } => {
                write!(
                    f,
                    "parameter {parameter} of module {module} has no default and is not set"
                )
            }
            Self::InvalidParameter {
                module,
                parameter,
                reason,
            } => {
                write!(
                    f,
                    "parameter {parameter} of module {module} is invalid: {reason}"
                )
            }
            Self::Install { module, reason } => {
                write!(f, "module {module} failed to install: {reason}")
            }
            Self::BadPhase(phase) => {
                write!(
                    f,
                    "phase {phase:?} is invalid: it must be non-empty and have no /"
                )
            }
            Self::Schedule(reason) => {
                write!(f, "the calendar, phases or processes are invalid: {reason}")
            }
        }
    }
}

impl std::error::Error for ManifestError {}

/// Why a saved checkpoint could not be loaded.
#[derive(Debug, Clone, PartialEq)]
pub enum LoadError {
    /// The first line is not `econlab-checkpoint <version> <checksum>`.
    NotACheckpoint,
    UnsupportedVersion(String),
    /// The checksum does not match the text after the first line.
    Damaged,
    /// The JSON could not be read.
    Unreadable(String),
    Manifest(ManifestError),
    Restore(RestoreError),
    /// A changed manifest differs from the checkpoint's in more than module parameter values.
    NotAParameterChange,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotACheckpoint => write!(f, "this is not a saved checkpoint"),
            Self::UnsupportedVersion(version) => {
                write!(f, "checkpoint format version {version} is not supported")
            }
            Self::Damaged => write!(f, "the checkpoint is damaged: its checksum does not match"),
            Self::Unreadable(reason) => write!(f, "the checkpoint cannot be read: {reason}"),
            Self::Manifest(error) => write!(f, "the saved manifest is refused: {error}"),
            Self::Restore(error) => write!(f, "the saved state is refused: {error}"),
            Self::NotAParameterChange => write!(
                f,
                "the changed manifest differs from the checkpoint's in more than module parameter values"
            ),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Manifest(error) => Some(error),
            Self::Restore(error) => Some(error),
            _ => None,
        }
    }
}
