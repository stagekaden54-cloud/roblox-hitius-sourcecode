use std::collections::BTreeMap;
use std::ops::Bound::{Excluded, Unbounded};

use crate::{EntityId, Transform3};

/// An entity identifier paired with its current renderer-facing transform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntityTransform {
    pub entity_id: EntityId,
    pub transform: Transform3,
}

/// A minimal world registry with deterministic, monotonically assigned IDs.
#[derive(Debug)]
pub struct World {
    entities: BTreeMap<EntityId, Transform3>,
    next_id: u64,
    capacity: usize,
}

impl World {
    /// Create an empty world with a fixed entity capacity.
    ///
    /// # Errors
    /// Returns ZeroCapacity when capacity is zero.
    pub fn new(capacity: usize) -> Result<Self, WorldError> {
        if capacity == 0 { return Err(WorldError::ZeroCapacity); }
        Ok(Self { entities: BTreeMap::new(), next_id: 1, capacity })
    }

    /// Allocate and register a new entity with an identity transform.
    ///
    /// # Errors
    /// Returns CapacityReached when full, or IdentifierSpaceExhausted if IDs run out.
    pub fn spawn(&mut self) -> Result<EntityId, WorldError> {
        if self.entities.len() >= self.capacity {
            return Err(WorldError::CapacityReached { capacity: self.capacity });
        }
        let next_id = self.next_id;
        self.next_id = self.next_id.checked_add(1).ok_or(WorldError::IdentifierSpaceExhausted)?;
        let id = EntityId::from_raw(next_id);
        self.entities.insert(id, Transform3::default());
        Ok(id)
    }

    /// Remove an entity and its transform.
    ///
    /// # Errors
    /// Returns EntityNotFound when the ID is not registered in this world.
    pub fn despawn(&mut self, id: EntityId) -> Result<(), WorldError> {
        if self.entities.remove(&id).is_some() { Ok(()) }
        else { Err(WorldError::EntityNotFound { id }) }
    }

    /// Replace an entity's transform.
    ///
    /// # Errors
    /// Returns EntityNotFound when the ID is not registered in this world.
    pub fn set_transform(&mut self, id: EntityId, transform: Transform3) -> Result<(), WorldError> {
        let Some(current) = self.entities.get_mut(&id) else {
            return Err(WorldError::EntityNotFound { id });
        };
        *current = transform;
        Ok(())
    }

    /// Read an entity's transform.
    #[must_use]
    pub fn transform(&self, id: EntityId) -> Option<Transform3> {
        self.entities.get(&id).copied()
    }

    /// Iterate over transforms with IDs greater than after_id, in ascending ID order.
    pub fn transforms_after(&self, after_id: EntityId) -> impl Iterator<Item = EntityTransform> + '_ {
        self.entities.range((Excluded(after_id), Unbounded)).map(|(&entity_id, &transform)| {
            EntityTransform { entity_id, transform }
        })
    }

    /// Copy transforms with IDs greater than after_id into a caller-provided
    /// slice, in ascending entity-ID order. Returns the number copied.
    #[must_use]
    pub fn copy_transforms_after(&self, after_id: EntityId, output: &mut [EntityTransform]) -> usize {
        let mut copied = 0;
        for item in self.transforms_after(after_id) {
            if copied == output.len() { break; }
            output[copied] = item;
            copied += 1;
        }
        copied
    }

    /// Count entities with IDs greater than after_id.
    #[must_use]
    pub fn count_transforms_after(&self, after_id: EntityId) -> usize {
        self.entities.range((Excluded(after_id), Unbounded)).count()
    }

    #[must_use]
    pub fn contains(&self, id: EntityId) -> bool { self.entities.contains_key(&id) }
    #[must_use]
    pub fn len(&self) -> usize { self.entities.len() }
    #[must_use]
    pub fn is_empty(&self) -> bool { self.entities.is_empty() }
    #[must_use]
    pub const fn capacity(&self) -> usize { self.capacity }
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
            Self::CapacityReached { capacity } => write!(formatter, "world entity capacity of {capacity} has been reached"),
            Self::IdentifierSpaceExhausted => formatter.write_str("entity identifier space has been exhausted"),
            Self::EntityNotFound { id } => write!(formatter, "entity {} does not exist in this world", id.get()),
        }
    }
}
impl std::error::Error for WorldError {}

#[cfg(test)]
mod tests {
    use super::{EntityTransform, World, WorldError};
    use crate::{EntityId, Quaternion, Transform3, Vec3};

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
        assert_eq!(world.spawn(), Err(WorldError::CapacityReached { capacity: 1 }));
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

    #[test]
    fn stores_and_copies_transforms_in_entity_order() {
        let mut world = World::new(3).expect("valid capacity");
        let first = world.spawn().expect("first entity");
        let second = world.spawn().expect("second entity");
        let expected = Transform3 {
            position: Vec3::new(10.0, 20.0, 30.0),
            rotation: Quaternion::IDENTITY,
            scale: Vec3::ONE,
        };
        world.set_transform(second, expected).expect("entity exists");
        let mut output = [EntityTransform { entity_id: EntityId::from_raw(0), transform: Transform3::default() }; 2];
        let copied = world.copy_transforms_after(EntityId::from_raw(0), &mut output);
        assert_eq!(copied, 2);
        assert_eq!(output[0].entity_id, first);
        assert_eq!(output[1].entity_id, second);
        assert_eq!(output[1].transform, expected);
        assert_eq!(world.count_transforms_after(first), 1);
    }
}
