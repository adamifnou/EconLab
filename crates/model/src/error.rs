//! Why a manifest was refused.

use std::fmt;

use econlab_kernel::ScheduleError;

#[derive(Debug, Clone, PartialEq)]
pub enum ManifestError {
    Schedule(ScheduleError),
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Schedule(reason) => {
                write!(f, "the calendar, phases or processes are invalid: {reason}")
            }
        }
    }
}

impl std::error::Error for ManifestError {}
