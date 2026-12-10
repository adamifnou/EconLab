//! Why a manifest was refused.

use std::fmt;

use econlab_kernel::ScheduleError;

#[derive(Debug, Clone, PartialEq)]
pub enum ManifestError {
    EmptyName,
    WrongEngine { wanted: String, running: String },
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
            Self::Schedule(reason) => {
                write!(f, "the calendar, phases or processes are invalid: {reason}")
            }
        }
    }
}

impl std::error::Error for ManifestError {}
