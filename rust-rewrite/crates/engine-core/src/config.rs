/// Startup configuration shared by engine subsystems.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineConfig {
    /// Fixed simulation update frequency in ticks per second.
    pub tick_rate_hz: u16,
    /// Maximum number of entities the initial runtime may track.
    pub max_entities: u32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            tick_rate_hz: 60,
            max_entities: 100_000,
        }
    }
}

impl EngineConfig {
    /// Validate configuration before any subsystem is initialized.
    ///
    /// # Errors
    /// Returns an error if the tick rate is outside 1..=240 or entity capacity is zero.
    pub fn validate(&self) -> Result<(), EngineConfigError> {
        if !(1..=240).contains(&self.tick_rate_hz) {
            return Err(EngineConfigError::TickRateOutOfRange {
                value: self.tick_rate_hz,
            });
        }

        if self.max_entities == 0 {
            return Err(EngineConfigError::EntityCapacityMustBePositive);
        }

        Ok(())
    }
}

/// Reasons an `EngineConfig` is not usable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineConfigError {
    TickRateOutOfRange { value: u16 },
    EntityCapacityMustBePositive,
}

impl std::fmt::Display for EngineConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TickRateOutOfRange { value } => {
                write!(
                    formatter,
                    "tick rate {value} is outside the supported range 1..=240"
                )
            }
            Self::EntityCapacityMustBePositive => {
                formatter.write_str("maximum entity capacity must be greater than zero")
            }
        }
    }
}

impl std::error::Error for EngineConfigError {}
