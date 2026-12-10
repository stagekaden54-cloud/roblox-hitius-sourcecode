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
8. Never allow C++ exceptions or Rust panics to cross the ABI boundary.

## Current API

- ABI version query
- engine creation and destruction
- entity spawn and despawn
- entity count query

The API deliberately does not expose Rust references, String, Vec, trait objects,
enums without a fixed representation, or Rust-owned collections.

## Threading and performance

A handle must currently be used from one thread at a time. Higher-level
subsystems should batch work across this boundary rather than making thousands
of tiny calls per frame. A future thread-safe API should use explicit ownership
and synchronization rules instead of silently sharing this handle.

## Safety boundary

All raw-pointer operations are confined to this crate and documented with
caller obligations. engine-core continues to forbid unsafe Rust. C/C++ callers
must pass valid pointers exactly as described in the header and this document.
