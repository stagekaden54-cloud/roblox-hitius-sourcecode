/// Stable numeric identifier for an entity within an engine world.
///
/// This type does not generate IDs or guarantee global uniqueness. The world
/// allocator that is introduced later will own those responsibilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(u64);

impl EntityId {
    /// Construct an identifier from a value assigned by an ID allocator.
    #[must_use]
    pub const fn from_raw(value: u64) -> Self {
        Self(value)
    }

    /// Return the underlying numeric value for serialization and diagnostics.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}
