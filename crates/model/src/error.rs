//! Why a manifest was refused.

use std::fmt;

use econlab_kernel::{RegistrationError, ScheduleError, TransactionError, ValueError};

#[derive(Debug, Clone, PartialEq)]
pub enum ManifestError {
    UnknownModule(String),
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
    Schedule(ScheduleError),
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
            Self::Initial(reason) => write!(f, "the initial entities cannot be created: {reason}"),
            Self::UnknownModule(id) => write!(f, "module {id} is not in the catalogue"),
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
            Self::Schedule(reason) => {
                write!(f, "the calendar, phases or processes are invalid: {reason}")
            }
        }
    }
}

impl std::error::Error for ManifestError {}
