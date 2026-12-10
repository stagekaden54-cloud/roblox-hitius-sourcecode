//! Versioned C ABI for calling the clean-room Rust engine core from C/C++.
//!
//! Unsafe code is limited to validating and dereferencing pointers supplied
//! through this documented ABI. The engine-core crate remains entirely safe.

#![deny(unsafe_op_in_unsafe_fn)]

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use engine_core::{EngineConfig, EntityId, World};

/// Current version of the public C ABI.
pub const ENGINE_ABI_VERSION: u32 = 1;

/// Result codes returned by every fallible ABI operation.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineStatus {
    /// The operation completed successfully.
    Ok = 0,
    /// A required pointer or argument was null or invalid.
    InvalidArgument = 1,
    /// The caller supplied an unsupported structure size or ABI version.
    UnsupportedAbiVersion = 2,
    /// The supplied engine configuration failed validation.
    InvalidConfig = 3,
    /// The world has reached its configured entity capacity.
    CapacityReached = 4,
    /// The requested entity does not exist.
    EntityNotFound = 5,
    /// A Rust panic was caught before it could cross the C ABI.
    InternalPanic = 255,
}

/// Versioned configuration structure passed from C/C++.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EngineConfigV1 {
    /// Size of this structure in bytes; set to sizeof(EngineConfigV1).
    pub struct_size: u32,
    /// Fixed simulation tick rate, in the range 1 through 240.
    pub tick_rate_hz: u16,
    /// Reserved for future use; must be zero.
    pub reserved: u16,
    /// Maximum number of entities in the initial world.
    pub max_entities: u32,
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
/// On success, ownership of the returned handle belongs to the caller and it
/// must be destroyed exactly once with engine_destroy.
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

        // SAFETY: The caller promises out_handle points to writable pointer storage.
        unsafe { ptr::write(out_handle, ptr::null_mut()) };

        let selected = if config.is_null() {
            EngineConfig::default()
        } else {
            // SAFETY: The caller promises config points to a readable EngineConfigV1.
            let raw = unsafe { ptr::read(config) };
            if usize::try_from(raw.struct_size).ok() != Some(std::mem::size_of::<EngineConfigV1>()) {
                return EngineStatus::UnsupportedAbiVersion;
            }
            if raw.reserved != 0 {
                return EngineStatus::InvalidArgument;
            }
            EngineConfig {
                tick_rate_hz: raw.tick_rate_hz,
                max_entities: raw.max_entities,
            }
        };

        if selected.validate().is_err() {
            return EngineStatus::InvalidConfig;
        }

        let world = match World::new(selected.max_entities as usize) {
            Ok(world) => world,
            Err(error) => return map_world_error(error),
        };

        let handle = Box::new(EngineHandle {
            world,
            _tick_rate_hz: selected.tick_rate_hz,
        });

        // SAFETY: out_handle was validated and Box ownership transfers to the caller.
        unsafe { ptr::write(out_handle, Box::into_raw(handle)) };
        EngineStatus::Ok
    })
}

/// Destroy an engine instance created by engine_create.
///
/// # Safety
/// handle must be null or a live handle returned by engine_create that has
/// not already been destroyed. No other thread may access it during destruction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_destroy(handle: *mut EngineHandle) {
    if !handle.is_null() {
        // SAFETY: The caller guarantees this is a live, uniquely-owned handle.
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
            drop(Box::from_raw(handle));
        }));
    }
}

/// Spawn an entity and write its identifier to out_entity_id.
///
/// # Safety
/// handle must be a live engine handle. out_entity_id must point to writable
/// storage for one u64. The handle must not be accessed concurrently.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_entity_spawn(
    handle: *mut EngineHandle,
    out_entity_id: *mut u64,
) -> EngineStatus {
    guarded(|| {
        if handle.is_null() || out_entity_id.is_null() {
            return EngineStatus::InvalidArgument;
        }

        // SAFETY: The caller promises handle is live and exclusively accessed.
        let engine = unsafe { &mut *handle };
        match engine.world.spawn() {
            Ok(id) => {
                // SAFETY: The caller promises out_entity_id is writable.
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
/// handle must be a live engine handle and must not be accessed concurrently.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_entity_despawn(
    handle: *mut EngineHandle,
    entity_id: u64,
) -> EngineStatus {
    guarded(|| {
        if handle.is_null() || entity_id == 0 {
            return EngineStatus::InvalidArgument;
        }

        // SAFETY: The caller promises handle is live and exclusively accessed.
        let engine = unsafe { &mut *handle };
        match engine.world.despawn(EntityId::from_raw(entity_id)) {
            Ok(()) => EngineStatus::Ok,
            Err(error) => map_world_error(error),
        }
    })
}

/// Return the current number of entities in the world.
///
/// # Safety
/// handle must be a live engine handle. out_count must point to writable
/// storage for one u64. The handle must not be accessed concurrently.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_entity_count(
    handle: *const EngineHandle,
    out_count: *mut u64,
) -> EngineStatus {
    guarded(|| {
        if handle.is_null() || out_count.is_null() {
            return EngineStatus::InvalidArgument;
        }

        // SAFETY: The caller promises handle is live and not concurrently mutated.
        let engine = unsafe { &*handle };
        // SAFETY: The caller promises out_count points to writable u64 storage.
        unsafe { ptr::write(out_count, engine.world.len() as u64) };
        EngineStatus::Ok
    })
}

#[cfg(test)]
mod tests {
    use super::{
        EngineConfigV1, EngineStatus, engine_abi_version, engine_create, engine_destroy,
        engine_entity_count, engine_entity_despawn, engine_entity_spawn,
    };
    use std::ptr;

    #[test]
    fn exposes_versioned_c_abi_and_entity_lifecycle() {
        assert_eq!(engine_abi_version(), 1);

        let config = EngineConfigV1 {
            struct_size: std::mem::size_of::<EngineConfigV1>() as u32,
            tick_rate_hz: 60,
            reserved: 0,
            max_entities: 2,
        };
        let mut handle = ptr::null_mut();

        // SAFETY: Both pointers refer to valid local storage for the duration of the call.
        assert_eq!(
            unsafe { engine_create(&config, &mut handle) },
            EngineStatus::Ok
        );
        assert!(!handle.is_null());

        let mut entity_id = 0;
        // SAFETY: handle is live and the output pointer is writable local storage.
        assert_eq!(
            unsafe { engine_entity_spawn(handle, &mut entity_id) },
            EngineStatus::Ok
        );
        assert_ne!(entity_id, 0);

        let mut count = 0;
        // SAFETY: handle is live and the output pointer is writable local storage.
        assert_eq!(
            unsafe { engine_entity_count(handle, &mut count) },
            EngineStatus::Ok
        );
        assert_eq!(count, 1);

        // SAFETY: handle is live and exclusively accessed.
        assert_eq!(
            unsafe { engine_entity_despawn(handle, entity_id) },
            EngineStatus::Ok
        );
        // SAFETY: handle is live and is destroyed exactly once.
        unsafe { engine_destroy(handle) };
    }

    #[test]
    fn rejects_invalid_configuration() {
        let config = EngineConfigV1 {
            struct_size: 1,
            tick_rate_hz: 60,
            reserved: 0,
            max_entities: 10,
        };
        let mut handle = ptr::null_mut();

        // SAFETY: Both pointers refer to valid local storage.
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
