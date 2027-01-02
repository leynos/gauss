# Architectural decision record (ADR) 006: Adopt the Rust build standard for development builds

## Status

Accepted on 8 October 2026. Development, test, lint and typecheck builds use the
`mold` linker on Linux (the parallel frontend flag is nightly-only, and this
repository pins a stable toolchain), while coverage and release builds stay off
the fast flags.

## Date

2026-10-08.

## Context and problem statement

Edit-compile cycles are dominated by frontend time and by link time. The
estate's build standard (`rust-build-defaults`) addresses both. Cargo applies
exactly one `rustflags` source, and an assigned `RUSTFLAGS` replaces every
configuration source, so a recipe or workflow step that assigns `RUSTFLAGS`
silently loses the flags unless it restates them. Measurements and shipped
artefacts also need a baseline that the fast flags would disturb.

## Decision drivers

- Faster local and CI development builds without changing what the code means.
- Coverage numbers that do not depend on the fast flags.
- A release that ships from the platform linker.
- A flag lost through a recipe or workflow edit must fail a test, not pass
  quietly.

## Options considered

- Configure the flags only in `.cargo/config.toml`. This leaves every recipe
  and CI step that assigns `RUSTFLAGS` without them.
- Restate the flags in each recipe and step, held by a contract test. This is
  the option taken.
- Adopt Cranelift for development builds. The developers' guide records why
  this repository does not.

## Decision outcome

`.cargo/config.toml` carries the flags in every `rustflags` source, and adds the
`mold` linker flag to the Linux table only. The Makefile composes the same
flags into each development recipe, keeping the caller's own `RUSTFLAGS`.
Coverage assigns its own flags and ignores the caller's. The release recipe
keeps the caller's flags and names neither fast flag, so it ships from the
platform linker; a direct `cargo build --release` takes the configuration's
flags unless `RUSTFLAGS` is assigned. Cranelift is not adopted; the developers'
guide records the measurement and the reason.

`tests/build_standard/contract.rs` reads the Cargo configuration sources and
the commands `make -n` prints for each target, and the `setup-rust` steps of
the workflows, so a flag lost through a recipe or workflow edit fails there.

The Make-only `RUST_FLAGS` input is unexported from child processes. Recipes
that need its value compose it into `RUSTFLAGS`, while command-line values
continue to reach recursive Make through `MAKEFLAGS`. `NEXTEST_FLAGS` is
limited to direct Nextest suite runs in `test`, `test-ci` and `test-quick`; it
does not change the availability probe, Cargo fallback or doctests. This keeps
Make configuration distinct from the environment read by Cargo and from
Nextest-only options.

## Consequences

- Linux builds require `mold`. For `x86_64-unknown-linux-gnu`,
  `.cargo/config.toml` selects `clang` explicitly, so `clang` is required there.
- A change to a recipe or workflow step that assigns `RUSTFLAGS` must restate
  the flags, and the contract says which clause fails when it does not.
- Revisit Cranelift when the toolchain or the failing tests change.

## Addenda

- **2026-11-11:** The published serial remains `006`; its canonical filename
  is `docs/adrs/adr-0006-rust-build-standard.md`. The accepted decision is
  unchanged.
- **2027-01-01:** The tests under `tests/build_standard/` are removed, because
  they asserted the text of the Makefile, the workflows and the Cargo
  configuration. Where this record says a contract test holds the flags, read
  that Concordat's `rust-build-defaults` and `ci-gate-integrity` rules audit
  parts of the standard. Nothing in this repository now fails when a recipe or
  workflow step drops a flag.
