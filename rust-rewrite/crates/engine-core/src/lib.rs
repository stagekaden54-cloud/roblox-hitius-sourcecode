#![forbid(unsafe_code)]

//! Foundational, dependency-free types for the experimental engine rewrite.
//!
//! This crate intentionally starts small. Subsystems should be added only after
//! their contracts and invariants are documented and covered by tests.

pub mod config;
pub mod error;
pub mod ids;
pub mod world;

pub use config::{EngineConfig, EngineConfigError};
pub use error::EngineError;
pub use ids::EntityId;
pub use world::{World, WorldError};

#[cfg(test)]
mod tests {
    use super::{EngineConfig, EngineConfigError, EntityId};

    #[test]
    fn default_configuration_is_valid() {
        assert!(EngineConfig::default().validate().is_ok());
    }

    #[test]
    fn rejects_zero_tick_rate() {
        let config = EngineConfig {
            tick_rate_hz: 0,
            ..EngineConfig::default()
        };

        assert_eq!(
            config.validate(),
            Err(EngineConfigError::TickRateOutOfRange { value: 0 })
        );
    }

    #[test]
    fn entity_id_round_trips() {
        let id = EntityId::from_raw(42);
        assert_eq!(id.get(), 42);
    }
}
