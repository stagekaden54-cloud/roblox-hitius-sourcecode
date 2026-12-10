# Engine FFI

This crate is the narrow C ABI boundary between native C/C++ modules and the
safe Rust engine core. It is not a general-purpose message bus.

## Build outputs

The crate produces a shared library (cdylib), a static library (staticlib),
and a Rust library (rlib). The matching C header is in include/engine_ffi.h.

## ABI rules

1. Call engine_abi_version() before using the API. This implementation reports version 1.
2. Pass only fixed-width integer fields and C-compatible structs.
3. Keep EngineHandle opaque. Never inspect, copy, or free it from C/C++.
4. Call engine_destroy exactly once for every successfully created handle.
5. Do not use one handle concurrently. The initial API is single-thread-affine.
6. Treat every non-zero EngineStatus as a failed operation.
7. The optional configuration pointer may be null to select defaults. Otherwise,
   struct_size must equal sizeof(EngineConfigV1), and reserved must be zero.
8. Transform values must be finite. Rotation uses quaternion x, y, z, w order.
9. Never allow C++ exceptions or Rust panics to cross the ABI boundary.

## Renderer-facing data API

- engine_entity_set_transform updates an entity's position, quaternion rotation,
  and scale.
- engine_world_copy_transforms copies a page of transform records into a buffer
  owned by the caller. Records are sorted by ascending entity ID.
- Pass after_entity_id = 0 to start at the beginning. For the next page, pass
  the last entity_id returned by the previous page.
- out_written reports the number of records copied. out_remaining reports the
  number of records still available after this page.
- A zero-capacity request is valid; out_entities may be null in that case.
- The caller owns the output buffer. No Rust allocation or Rust-owned memory
  crosses the ABI boundary for batch reads.

## Performance and threading

The batch API reduces FFI crossings compared with fetching each entity one at
a time. The first version is single-thread-affine: do not read or mutate a
handle concurrently. The renderer should request bounded batches and reuse its
own output buffer across frames. This API transfers transforms only; it does
not yet include meshes, materials, visibility, animation, or GPU resources.

## Safety boundary

All raw-pointer operations are confined to this crate and documented with
caller obligations. engine-core continues to forbid unsafe Rust. C/C++ callers
must pass valid pointers exactly as described in the header and this document.
