use std::collections::BTreeSet;

use crate::EntityId;

/// A minimal world registry with deterministic, monotonically assigned IDs.
///
/// This is deliberately not a complete scene graph or replication model. It
/// provides a small, testable foundation for later world and entity systems.
#[derive(Debug)]
pub struct World {
    entities: BTreeSet<EntityId>,
    next_id: u64,
    capacity: usize,
}

impl World {
    /// Create an empty world with a fixed entity capacity.
    ///
    /// # Errors
    /// Returns ZeroCapacity when capacity is zero.
    pub fn new(capacity: usize) -> Result<Self, WorldError> {
        if capacity == 0 {
            return Err(WorldError::ZeroCapacity);
        }

        Ok(Self {
            entities: BTreeSet::new(),
            next_id: 1,
            capacity,
        })
    }

    /// Allocate and register a new entity.
    ///
    /// # Errors
    /// Returns CapacityReached when full, or IdentifierSpaceExhausted if IDs run out.
    pub fn spawn(&mut self) -> Result<EntityId, WorldError> {
        if self.entities.len() >= self.capacity {
            return Err(WorldError::CapacityReached {
                capacity: self.capacity,
            });
        }

        let next_id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or(WorldError::IdentifierSpaceExhausted)?;

        let id = EntityId::from_raw(next_id);
        self.entities.insert(id);
        Ok(id)
    }

    /// Remove an entity. Returns an error if the ID is not present.
    ///
    /// # Errors
    /// Returns EntityNotFound when the ID is not registered in this world.
    pub fn despawn(&mut self, id: EntityId) -> Result<(), WorldError> {
        if self.entities.remove(&id) {
            Ok(())
        } else {
            Err(WorldError::EntityNotFound { id })
        }
    }

    /// Check whether an entity is currently registered in this world.
    #[must_use]
    pub fn contains(&self, id: EntityId) -> bool {
        self.entities.contains(&id)
    }

    /// Number of entities currently registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Whether the world currently contains no entities.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    /// Maximum number of entities this world can contain.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }
}

/// Errors returned by world and entity-registry operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldError {
    ZeroCapacity,
    CapacityReached { capacity: usize },
    IdentifierSpaceExhausted,
    EntityNotFound { id: EntityId },
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("world capacity must be greater than zero"),
            Self::CapacityReached { capacity } => {
                write!(
                    formatter,
                    "world entity capacity of {capacity} has been reached"
                )
            }
            Self::IdentifierSpaceExhausted => {
                formatter.write_str("entity identifier space has been exhausted")
            }
            Self::EntityNotFound { id } => {
                write!(
                    formatter,
                    "entity {} does not exist in this world",
                    id.get()
                )
            }
        }
    }
}

impl std::error::Error for WorldError {}

#[cfg(test)]
mod tests {
    use super::{World, WorldError};

    #[test]
    fn spawns_and_despawns_entities() {
        let mut world = World::new(2).expect("valid capacity");
        let first = world.spawn().expect("first entity");
        let second = world.spawn().expect("second entity");

        assert_ne!(first, second);
        assert_eq!(world.len(), 2);
        assert!(world.contains(first));

        world.despawn(first).expect("entity exists");
        assert!(!world.contains(first));
        assert_eq!(world.len(), 1);
    }

    #[test]
    fn refuses_to_exceed_capacity() {
        let mut world = World::new(1).expect("valid capacity");
        world.spawn().expect("first entity");

        assert_eq!(
            world.spawn(),
            Err(WorldError::CapacityReached { capacity: 1 })
        );
    }

    #[test]
    fn refuses_zero_capacity() {
        assert_eq!(World::new(0).err(), Some(WorldError::ZeroCapacity));
    }

    #[test]
    fn does_not_reuse_removed_identifiers() {
        let mut world = World::new(2).expect("valid capacity");
        let first = world.spawn().expect("first entity");
        world.despawn(first).expect("entity exists");
        let second = world.spawn().expect("second entity");

        assert!(second > first);
    }
}
