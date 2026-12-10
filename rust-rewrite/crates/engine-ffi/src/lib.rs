//! Versioned C ABI for calling the clean-room Rust engine core from C/C++.
//!
//! Unsafe code is limited to validating and dereferencing pointers supplied
//! through this documented ABI. The engine-core crate remains entirely safe.

#![deny(unsafe_op_in_unsafe_fn)]

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use engine_core::{EngineConfig, EntityId, Quaternion, Transform3, Vec3, World};

pub const ENGINE_ABI_VERSION: u32 = 1;

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineStatus {
    Ok = 0,
    InvalidArgument = 1,
    UnsupportedAbiVersion = 2,
    InvalidConfig = 3,
    CapacityReached = 4,
    EntityNotFound = 5,
    InternalPanic = 255,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EngineConfigV1 {
    pub struct_size: u32,
    pub tick_rate_hz: u16,
    pub reserved: u16,
    pub max_entities: u32,
}

/// C-compatible transform. Quaternion fields use x, y, z, w order.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EngineTransformV1 {
    pub position: [f32; 3],
    pub rotation_xyzw: [f32; 4],
    pub scale: [f32; 3],
}

/// One renderer-facing entity record returned by the batch API.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EngineEntityTransformV1 {
    pub entity_id: u64,
    pub transform: EngineTransformV1,
}

impl From<EngineTransformV1> for Transform3 {
    fn from(value: EngineTransformV1) -> Self {
        Self {
            position: Vec3::new(value.position[0], value.position[1], value.position[2]),
            rotation: Quaternion::new(
                value.rotation_xyzw[0],
                value.rotation_xyzw[1],
                value.rotation_xyzw[2],
                value.rotation_xyzw[3],
            ),
            scale: Vec3::new(value.scale[0], value.scale[1], value.scale[2]),
        }
    }
}

impl From<Transform3> for EngineTransformV1 {
    fn from(value: Transform3) -> Self {
        Self {
            position: [value.position.x, value.position.y, value.position.z],
            rotation_xyzw: [
                value.rotation.x,
                value.rotation.y,
                value.rotation.z,
                value.rotation.w,
            ],
            scale: [value.scale.x, value.scale.y, value.scale.z],
        }
    }
}

/// Opaque engine instance. C and C++ code must not inspect its contents.
pub struct EngineHandle {
    world: World,
    _tick_rate_hz: u16,
}

fn guarded(operation: impl FnOnce() -> EngineStatus) -> EngineStatus {
    catch_unwind(AssertUnwindSafe(operation)).unwrap_or(EngineStatus::InternalPanic)
}

fn map_world_error(error: engine_core::WorldError) -> EngineStatus {
    match error {
        engine_core::WorldError::ZeroCapacity => EngineStatus::InvalidConfig,
        engine_core::WorldError::CapacityReached { .. } => EngineStatus::CapacityReached,
        engine_core::WorldError::IdentifierSpaceExhausted => EngineStatus::InternalPanic,
        engine_core::WorldError::EntityNotFound { .. } => EngineStatus::EntityNotFound,
    }
}

/// Return the ABI version implemented by this library.
#[unsafe(no_mangle)]
pub extern "C" fn engine_abi_version() -> u32 {
    ENGINE_ABI_VERSION
}

/// Create an engine instance. A null config selects defaults.
///
/// # Safety
/// out_handle must point to writable storage for one EngineHandle pointer.
/// If config is non-null, it must point to a readable EngineConfigV1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_create(
    config: *const EngineConfigV1,
    out_handle: *mut *mut EngineHandle,
) -> EngineStatus {
    guarded(|| {
        if out_handle.is_null() {
            return EngineStatus::InvalidArgument;
        }
        // SAFETY: Caller guarantees writable output storage.
        unsafe { ptr::write(out_handle, ptr::null_mut()) };

        let selected = if config.is_null() {
            EngineConfig::default()
        } else {
            // SAFETY: Caller guarantees a readable EngineConfigV1.
            let raw = unsafe { ptr::read(config) };
            if usize::try_from(raw.struct_size).ok() != Some(std::mem::size_of::<EngineConfigV1>()) {
                return EngineStatus::UnsupportedAbiVersion;
            }
            if raw.reserved != 0 {
                return EngineStatus::InvalidArgument;
            }
            EngineConfig { tick_rate_hz: raw.tick_rate_hz, max_entities: raw.max_entities }
        };

        if selected.validate().is_err() {
            return EngineStatus::InvalidConfig;
        }
        let world = match World::new(selected.max_entities as usize) {
            Ok(world) => world,
            Err(error) => return map_world_error(error),
        };
        let handle = Box::new(EngineHandle { world, _tick_rate_hz: selected.tick_rate_hz });
        // SAFETY: Caller supplied valid output storage; ownership transfers to caller.
        unsafe { ptr::write(out_handle, Box::into_raw(handle)) };
        EngineStatus::Ok
    })
}

/// Destroy a handle created by engine_create.
///
/// # Safety
/// handle must be null or a live handle returned by engine_create, not previously
/// destroyed. No other thread may access it during destruction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_destroy(handle: *mut EngineHandle) {
    if !handle.is_null() {
        // SAFETY: Caller guarantees unique ownership of a live Box allocation.
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(handle)) }));
    }
}

/// Spawn an entity and write its ID to out_entity_id.
///
/// # Safety
/// handle must be live and exclusively accessed. out_entity_id must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_entity_spawn(
    handle: *mut EngineHandle,
    out_entity_id: *mut u64,
) -> EngineStatus {
    guarded(|| {
        if handle.is_null() || out_entity_id.is_null() {
            return EngineStatus::InvalidArgument;
        }
        // SAFETY: Caller guarantees a live, exclusively accessed handle.
        let engine = unsafe { &mut *handle };
        match engine.world.spawn() {
            Ok(id) => {
                // SAFETY: Caller guarantees writable output storage.
                unsafe { ptr::write(out_entity_id, id.get()) };
                EngineStatus::Ok
            }
            Err(error) => map_world_error(error),
        }
    })
}

/// Remove an entity by its numeric identifier.
///
/// # Safety
/// handle must be live and exclusively accessed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_entity_despawn(
    handle: *mut EngineHandle,
    entity_id: u64,
) -> EngineStatus {
    guarded(|| {
        if handle.is_null() || entity_id == 0 {
            return EngineStatus::InvalidArgument;
        }
        // SAFETY: Caller guarantees a live, exclusively accessed handle.
        let engine = unsafe { &mut *handle };
        match engine.world.despawn(EntityId::from_raw(entity_id)) {
            Ok(()) => EngineStatus::Ok,
            Err(error) => map_world_error(error),
        }
    })
}

/// Set an entity's position, quaternion rotation, and scale.
///
/// # Safety
/// handle must be live and exclusively accessed. transform must point to a
/// readable EngineTransformV1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_entity_set_transform(
    handle: *mut EngineHandle,
    entity_id: u64,
    transform: *const EngineTransformV1,
) -> EngineStatus {
    guarded(|| {
        if handle.is_null() || transform.is_null() || entity_id == 0 {
            return EngineStatus::InvalidArgument;
        }
        // SAFETY: Caller guarantees valid pointers and exclusive handle access.
        let raw = unsafe { ptr::read(transform) };
        let converted = Transform3::from(raw);
        if !converted.is_finite() {
            return EngineStatus::InvalidArgument;
        }
        // SAFETY: Caller guarantees a live, exclusively accessed handle.
        let engine = unsafe { &mut *handle };
        match engine.world.set_transform(EntityId::from_raw(entity_id), converted) {
            Ok(()) => EngineStatus::Ok,
            Err(error) => map_world_error(error),
        }
    })
}

/// Copy a page of world transforms into caller-owned memory.
///
/// Records are ordered by ascending entity ID. Only IDs greater than
/// after_entity_id are returned. Pass zero to begin at the first entity. Use
/// the last returned ID as after_entity_id for the next page. out_remaining
/// reports how many records remain after this page.
///
/// A zero capacity is valid and may use a null out_entities pointer.
///
/// # Safety
/// handle must be live and not concurrently mutated. out_written and
/// out_remaining must point to writable u32 values. If capacity is nonzero,
/// out_entities must point to writable storage for capacity records.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_world_copy_transforms(
    handle: *const EngineHandle,
    after_entity_id: u64,
    out_entities: *mut EngineEntityTransformV1,
    capacity: u32,
    out_written: *mut u32,
    out_remaining: *mut u32,
) -> EngineStatus {
    guarded(|| {
        if handle.is_null() || out_written.is_null() || out_remaining.is_null() {
            return EngineStatus::InvalidArgument;
        }
        if capacity > 0 && out_entities.is_null() {
            return EngineStatus::InvalidArgument;
        }

        // SAFETY: Caller guarantees a live handle with no concurrent mutation.
        let engine = unsafe { &*handle };
        let after = EntityId::from_raw(after_entity_id);
        let total = engine.world.count_transforms_after(after);
        let limit = capacity as usize;
        let mut written = 0_usize;

        if limit > 0 {
            // SAFETY: Caller guarantees output points to capacity writable records.
            let output = unsafe { std::slice::from_raw_parts_mut(out_entities, limit) };
            for (slot, item) in output.iter_mut().zip(engine.world.transforms_after(after)) {
                *slot = EngineEntityTransformV1 {
                    entity_id: item.entity_id.get(),
                    transform: EngineTransformV1::from(item.transform),
                };
                written += 1;
            }
        }

        let remaining = total.saturating_sub(written);
        if written > u32::MAX as usize || remaining > u32::MAX as usize {
            return EngineStatus::InternalPanic;
        }
        // SAFETY: Caller guarantees both output pointers are writable.
        unsafe {
            ptr::write(out_written, written as u32);
            ptr::write(out_remaining, remaining as u32);
        }
        EngineStatus::Ok
    })
}

/// Return the current number of entities in the world.
///
/// # Safety
/// handle must be live and not concurrently mutated. out_count must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_entity_count(
    handle: *const EngineHandle,
    out_count: *mut u64,
) -> EngineStatus {
    guarded(|| {
        if handle.is_null() || out_count.is_null() {
            return EngineStatus::InvalidArgument;
        }
        // SAFETY: Caller guarantees a live handle with no concurrent mutation.
        let engine = unsafe { &*handle };
        // SAFETY: Caller guarantees writable output storage.
        unsafe { ptr::write(out_count, engine.world.len() as u64) };
        EngineStatus::Ok
    })
}

#[cfg(test)]
mod tests {
    use super::{
        EngineConfigV1, EngineEntityTransformV1, EngineStatus, EngineTransformV1,
        engine_abi_version, engine_create, engine_destroy, engine_entity_count,
        engine_entity_despawn, engine_entity_set_transform, engine_entity_spawn,
        engine_world_copy_transforms,
    };
    use std::ptr;

    #[test]
    fn exposes_versioned_c_abi_and_entity_lifecycle() {
        assert_eq!(engine_abi_version(), 1);
        let config = EngineConfigV1 {
            struct_size: std::mem::size_of::<EngineConfigV1>() as u32,
            tick_rate_hz: 60, reserved: 0, max_entities: 2,
        };
        let mut handle = ptr::null_mut();
        // SAFETY: Pointers refer to valid local storage.
        assert_eq!(unsafe { engine_create(&config, &mut handle) }, EngineStatus::Ok);
        assert!(!handle.is_null());

        let mut entity_id = 0;
        // SAFETY: Handle is live and output storage is writable.
        assert_eq!(unsafe { engine_entity_spawn(handle, &mut entity_id) }, EngineStatus::Ok);
        assert_ne!(entity_id, 0);

        let mut count = 0;
        // SAFETY: Handle is live and output storage is writable.
        assert_eq!(unsafe { engine_entity_count(handle, &mut count) }, EngineStatus::Ok);
        assert_eq!(count, 1);

        // SAFETY: Handle is live and exclusively accessed.
        assert_eq!(unsafe { engine_entity_despawn(handle, entity_id) }, EngineStatus::Ok);
        // SAFETY: Handle is live and destroyed exactly once.
        unsafe { engine_destroy(handle) };
    }

    #[test]
    fn sets_and_batches_renderer_transforms_with_pagination() {
        let config = EngineConfigV1 {
            struct_size: std::mem::size_of::<EngineConfigV1>() as u32,
            tick_rate_hz: 60, reserved: 0, max_entities: 4,
        };
        let mut handle = ptr::null_mut();
        // SAFETY: Pointers refer to valid local storage.
        assert_eq!(unsafe { engine_create(&config, &mut handle) }, EngineStatus::Ok);

        let mut ids = [0_u64; 3];
        for id in &mut ids {
            // SAFETY: Handle is live; each output slot is writable.
            assert_eq!(unsafe { engine_entity_spawn(handle, id) }, EngineStatus::Ok);
        }

        let transform = EngineTransformV1 {
            position: [12.0, 4.0, -8.0],
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            scale: [2.0, 2.0, 2.0],
        };
        // SAFETY: Handle is live and transform points to a valid structure.
        assert_eq!(
            unsafe { engine_entity_set_transform(handle, ids[1], &transform) },
            EngineStatus::Ok
        );

        let mut page = [EngineEntityTransformV1 {
            entity_id: 0,
            transform: EngineTransformV1 {
                position: [0.0; 3], rotation_xyzw: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3],
            },
        }; 2];
        let mut written = 0;
        let mut remaining = 0;
        // SAFETY: Handle is live and all output buffers have the declared capacity.
        assert_eq!(
            unsafe {
                engine_world_copy_transforms(handle, 0, page.as_mut_ptr(), 2, &mut written, &mut remaining)
            },
            EngineStatus::Ok
        );
        assert_eq!(written, 2);
        assert_eq!(remaining, 1);
        assert_eq!(page[0].entity_id, ids[0]);
        assert_eq!(page[1].entity_id, ids[1]);
        assert_eq!(page[1].transform.position, [12.0, 4.0, -8.0]);

        // SAFETY: Handle is live; page and counters are writable.
        assert_eq!(
            unsafe {
                engine_world_copy_transforms(handle, page[1].entity_id, page.as_mut_ptr(), 2, &mut written, &mut remaining)
            },
            EngineStatus::Ok
        );
        assert_eq!(written, 1);
        assert_eq!(remaining, 0);
        assert_eq!(page[0].entity_id, ids[2]);

        // SAFETY: Handle is live and destroyed exactly once.
        unsafe { engine_destroy(handle) };
    }

    #[test]
    fn rejects_invalid_configuration() {
        let config = EngineConfigV1 {
            struct_size: 1, tick_rate_hz: 60, reserved: 0, max_entities: 10,
        };
        let mut handle = ptr::null_mut();
        // SAFETY: Pointers refer to valid local storage.
        assert_eq!(
            unsafe { engine_create(&config, &mut handle) },
            EngineStatus::UnsupportedAbiVersion
        );
        assert!(handle.is_null());
    }

    #[test]
    fn rejects_null_output_pointer() {
        // SAFETY: A null output pointer is explicitly handled as invalid input.
        assert_eq!(
            unsafe { engine_create(ptr::null(), ptr::null_mut()) },
            EngineStatus::InvalidArgument
        );
    }
}
