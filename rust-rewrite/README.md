# Rust Rewrite

This directory contains a new, clean-room implementation of selected engine concepts.
It is an experimental modernization effort, not yet the Studworks engine.

## Ground rules

- Treat the legacy repository as historical architectural reference only.
- Do not copy, port, or translate legacy source code into this workspace.
- Implement behavior from independently written specifications and tests.
- Keep the legacy C++ tree unchanged while the replacement is evaluated.
- Do not describe this workspace as production-ready until it has been built,
  tested, reviewed, and benchmarked on its target platforms.

## Initial workspace

- crates/engine-core: dependency-free foundational types and configuration.
- crates/engine-ffi: narrow, versioned C ABI for native C/C++ integrations.

The engine-core crate forbids unsafe Rust. The engine-ffi crate isolates the
minimal raw-pointer operations required at the native ABI boundary; it does not
inherit the workspace unsafe_code = forbid lint and documents each unsafe
operation. Keep new unsafe functionality out of engine-core.

## Local checks

From this directory, with a current stable Rust toolchain:

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

## Legal and provenance note

The surrounding historical source repository does not declare a license in its
repository metadata. This new workspace does not grant, change, or resolve rights
to the legacy files. Obtain appropriate legal clearance before redistributing,
combining, or commercially using any legacy material.
