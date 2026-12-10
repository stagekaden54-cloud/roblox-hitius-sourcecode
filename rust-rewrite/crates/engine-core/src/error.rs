use crate::EngineConfigError;

/// Top-level errors returned by engine initialization and runtime services.
#[derive(Debug)]
pub enum EngineError {
    InvalidConfiguration(EngineConfigError),
    SubsystemUnavailable {
        subsystem: &'static str,
        reason: String,
    },
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfiguration(error) => {
                write!(formatter, "invalid engine configuration: {error}")
            }
            Self::SubsystemUnavailable { subsystem, reason } => {
                write!(formatter, "subsystem '{subsystem}' unavailable: {reason}")
            }
        }
    }
}

impl std::error::Error for EngineError {}

impl From<EngineConfigError> for EngineError {
    fn from(error: EngineConfigError) -> Self {
        Self::InvalidConfiguration(error)
    }
}
