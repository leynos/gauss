# Developer's guide

## Validate lint and documentation policy

Install the pinned build tools from the repository root before running the
validation targets:

```sh
bash scripts/install-build-tools.sh
```

The script installs the mold linker, the toolchain declared by
`rust-toolchain.toml` with `rustfmt`, `clippy` and `rust-analyzer`, the stable
verification toolchain, and the nightly formatter pinned by
`tools/rustfmt-nightly/VERSION`. `make check-fmt` runs that nightly formatter
because `.rustfmt.toml` uses unstable options, so `rustup install` alone does
not satisfy the first commit gate. Verify the result with
`bash scripts/check-build-tools.sh`.

`rust-toolchain.toml` remains the stable build toolchain: compilation, Clippy,
and Language Server Protocol (LSP) analysis all use that release. Formatting is
the deliberate exception. `.rustfmt.toml` requires the formatter pinned by
`tools/rustfmt-nightly/VERSION`, so `make fmt` and `make check-fmt` select
`+nightly-2026-08-07` through the fixed `RUSTFMT_TOOLCHAIN` Make variable. The
reachability contract refuses any workflow-level override of that variable, so
a stale or ambient value cannot change the gate. Install the formatter on its
own with:

```sh
rustup toolchain install nightly-2026-08-07 --profile minimal --component rustfmt
```

The formatter nightly is a named exception to the toolchain-pin policy
(DF12-102), which asks that CI hardcode no dated nightly beyond the one in
`rust-toolchain.toml`. Four sites state it: `tools/rustfmt-nightly/VERSION`
(the source the provisioning scripts read), the `RUSTFMT_TOOLCHAIN` Make
variable, the CI formatter-install step in `.github/workflows/ci.yml`, and the
reachability contract's `RUSTFMT_TOOLCHAIN` constant. The contract accepts only
the exact `rustup toolchain install` command for the pinned formatter, so CI
cannot read the version file at run time without loosening that check; a test
fails when the Makefile and `tools/rustfmt-nightly/VERSION` disagree. Change
all four together, and update the pinned expectations in
`tests/build_standard/ci_reachability_make_formatter_tests.rs` and
`tests/build_standard/ci_reachability_make_tools_tests.rs`, which compare the
Makefile's formatter command and the classifier against the pin.

The reachability contract classifies the `uv` commands that a CI step reaches
by their exact arguments. It does not read the Python scripts those commands
run, so it cannot notice a script that is edited, missing, or that starts other
commands. Review script changes as ordinary code.

`make fmt` and `make check-fmt` also run `mdtablefix` through
`scripts/format_markdown.py`. Both targets invoke the `MARKDOWN_FORMATTER` Make
variable, which passes `MDTABLEFIX` and one `--vendor` argument per path in
`UPSTREAM_BDD_GUIDES`. The wrapper asks
`mdtablefix --git --include-untracked --list-files` for the formatter's own
selection, decodes the path escaping it uses, and drops the byte-for-byte
vendored upstream migration guide, `docs/rstest-bdd-v0-6-0-migration-guide.md`.
That guide does not match this repository's paragraph wrapping on two lines,
and the vendored copy must remain byte-for-byte identical to its pinned
upstream source; the vendored users' guide matches the formatter and is not
excluded. `mdtablefix` has no per-file ignore, and `--git` cannot be combined
with explicit paths. Explicit paths also install the formatter's unguarded
conflict policy, so in-place runs format each path through the formatter's
print mode and `scripts/format_markdown_write.py` replaces a drifting file only
after asking the governing Git directory, with repository-redirection variables
removed, whether a merge, rebase, revert, or cherry-pick is paused. That check
runs immediately before the atomic replacement and preserves the formatter's
refusal of conflicted Markdown and its leave-alone rule for a target changed
after it was read. A save made after the final guard check and before
`os.replace` can still be overwritten; portable Python cannot close this
check-to-swap window, so the wrapper repeats the check immediately before
replacement and discards the temporary file when the target changed. Forwarded
rules are limited to the formatter's formatting flags, and Git and formatter
subprocesses have a deadline. The Unix Git directory probe keeps a trailing
carriage return as part of the path, while Windows removes only the CRLF
terminator. `make format-markdown-test` runs the wrapper's regression tests
through the `format-markdown-format`, `format-markdown-lint`, and
`format-markdown-pytest` targets; `mdtablefix` 0.6.1 supports the selection and
escaping, and CI pins 0.6.1.
[ADR 007](adrs/adr-0007-guard-markdown-formatting-through-repository-wrapper.md)
records the wrapper decision.

Run the required commit gates sequentially:

```sh
make check-fmt
make lint
make test
```

`make lint` performs three checks. Rustdoc builds the workspace documentation
with `RUSTDOC_FLAGS` set to `--cfg docsrs -D warnings` by default. Clippy then
checks the workspace with all targets and features, including integration
tests, before Whitaker applies its Dylint rules to the same target set.

The workspace denies undocumented public APIs, unsafe code, direct environment
access, panic-prone operations, lossy numerical conversions, debug output, and
the configured Clippy hygiene rules. Add documentation or repair the underlying
code instead of suppressing a lint.

`make test` first runs `make test-warmup`, then the full nextest suite, falling
back to `cargo test` when nextest is unavailable. It then runs the equivalent
of the following doctest command, so examples compile with all workspace
features:

```sh
RUSTFLAGS="-D warnings" RUSTDOCFLAGS="--cfg docsrs -D warnings" cargo test --workspace --doc --all-features
```

Nextest gives `visibility_form_compiles`, in the `test_support` package's
`scenario_state_macro_ui` binary, a 60-second slow-test warning threshold. This
override has no `terminate-after` limit, so a queued nested compilation is not
terminated by that threshold. The default-profile override also applies to the
CI profile; other tests keep their configured deadlines and execution policy.

The `gauss` package's `localizer_api` binary runs a `trybuild` contract from
`tests/localizer_api.rs`. Its public fixture under
`tests/ui/localizer_api/public_facade.rs` must compile through
`gauss::i18n::Localizer`; the private-path fixture must fail when importing the
catalogue implementation, with the diagnostic checked in
`tests/ui/localizer_api/private_module.stderr`. The matching Nextest override in
`.config/nextest.toml` sets retries to zero and emits a slow-test warning
every 60 seconds without an elapsed termination limit. Nested compiler work can
therefore wait for the shared Cargo lock and compiler admission slots.

`make test-warmup` fetches the locked dependencies, then runs the three
binaries that start a nested Cargo build through `trybuild`
(`fixture_lint_attribute`, `localizer_api` and `scenario_state_macro_ui`), one
at a time and without a nextest deadline. This fills `target/tests/trybuild`,
the target directory they share, so in the timed suite they reuse the compiled
dependencies instead of occupying test slots while they queue for a cold build.
The warm-up uses the suite's compiler flags and features, because a nested
build made with others is a different artefact. It moves the wait; it does not
remove it: on a busy host a cold warm-up still waits for the compiler. A
failure in the warm-up stops `make test` before the suite starts. Add any new
`trybuild` binary to `NESTED_WARM_TESTS` in the `Makefile`. `make test-ci`,
`make test-quick` and the hosted coverage job do not run the warm-up.

A nextest setup script, `fetch-locked`, runs `cargo fetch --locked` once before
any test starts, so a test that starts its own Cargo build does not resolve
dependencies while holding the shared package-cache lock. Run the suite online
once (or through the gate slot, which fetches first) so the fetch has a warm
cache.

`RUST_FLAGS` is a Make-only input and is unexported from child processes.
Recipes that use it compose its value into `RUSTFLAGS`; it is not applied by
every recipe. Command-line values still reach recursive Make through
`MAKEFLAGS`. When supplying coverage configuration, sanitizer options, or other
compiler flags, retain `-D warnings` so doctests keep the suite's warning
policy.

`NEXTEST_FLAGS` is appended only to direct `cargo nextest run` commands in
`make test`, `make test-ci` and `make test-quick`. It does not affect the
Nextest availability probe, the `cargo test` fallback or doctests.

## Lint baseline

The authoritative lint configuration lives in the root `Cargo.toml`, in the
`[workspace.lints.clippy]`, `[workspace.lints.rust]` and
`[workspace.lints.rustdoc]` tables. Every workspace member inherits them with:

```toml
[lints]
workspace = true
```

Cargo rejects a member-local `[lints.*]` table alongside `workspace = true`, so
a member that must be stricter states the extra rule as a crate-level
`#![deny(...)]` attribute in its root module and records the reason there. The
thresholds that Clippy cannot express as lint levels live in `clippy.toml`:
arguments 4, function length 70 and nesting 4. It also records the
environment-injection policy: direct `std::env` access is a disallowed method,
so code takes an injected reader instead. Cognitive complexity is not gated by
Clippy, which scores after macro expansion and so counts branching a macro
generated. Whitaker's experimental `macro_aware_cognitive_complexity` gates it
at `max_complexity = 9`, CodeScene's ceiling; `dylint.toml` opts in with
`[whitaker] experimental = ["macro_aware_cognitive_complexity"]`. Fix a finding
by extracting named helpers, never by raising the threshold.

The baseline is the estate Clippy `pedantic` group plus the restriction,
nursery and error-handling rules listed in `Cargo.toml`. Local extensions are
limited to `unexpected_cfgs` for the coverage `cfg` values and the
`disallowed-methods` list in `clippy.toml`.

`make lint` is two leaves. `lint-clippy` builds the documentation with
`RUSTDOCFLAGS` and runs Clippy with warnings denied; `lint-whitaker` runs the
Whitaker Dylint suite across `WHITAKER_PACKAGES`, which defaults to
`--workspace --all-targets --all-features`. The composite goal runs the leaves'
commands as one fail-fast shell chain,
`LINT_CLIPPY_COMMANDS && LINT_WHITAKER_COMMANDS`, rather than as prerequisites:
`make -j` interleaves an unordered prerequisite list, and `make -k` would still
build the second prerequisite after the first failed. Recursive Make is refused
by the build standard, so the two command sequences are shared definitions
rather than re-entered goals. The chain keeps Clippy first and stops before
Whitaker when Clippy fails under both `make -j` and `make -k`. Either leaf can
also be run on its own. Scope Whitaker with a command-line `WHITAKER_PACKAGES`
override rather than editing the recipe; a workspace member that a plain suite
build cannot check is removed there with the reason recorded beside the removal.

Fix a finding at its source. When a suppression is genuinely required, use
`#[expect(lint, reason = "...")]` scoped to the smallest item that needs it;
`allow_attributes` denies bare `#[allow]`, and an unfulfilled expectation fails
the build. Fixtures and helpers outside a test body do not inherit
`allow-expect-in-tests`, so they return `Result` rather than panicking.

### Fixture expansion lint shim

`fn_single_line = true` compacts an `rstest` fixture whose body is a single
expression. `#[fixture]` then nests that expression in a generated block, so
the compiler reports `unused_braces` at the fixture and suggests a replacement
that does not parse. Handwritten `#[allow]` attributes, `#[rustfmt::skip]`, a
disabled `fn_single_line` and reshaped fixture bodies are all rejected.
Annotate the fixture instead:

```rust
#[allow_fixture_expansion_lints]
#[fixture]
fn world() -> ActionWorld { ActionWorld::default() }
```

The attribute comes from `crates/gauss-test-macros`, a `publish = false`
proc-macro crate that inherits `[lints] workspace = true`. Its implementation
is taken verbatim from `crates/weaver-test-macros/src/lib.rs` in
`leynos/weaver` at revision `85b3a0e4e32deebab9276d9033c298e8c83f83bf`. Apply
it only to fixtures that actually trigger the diagnostic, placed immediately
above `#[fixture]`; the macro supplies the scoped `allow` and the
`expect(clippy::allow_attributes)` that keeps the lint baseline satisfied.

The toolchain components are installed from `rust-toolchain.toml`: `rustfmt`,
`clippy` and `rust-analyzer` for the pinned stable compiler. Formatting
additionally uses the pinned nightly formatter named by `RUSTFMT_TOOLCHAIN` in
the `Makefile`.

### CodeScene string-heavy arguments

CodeScene's `String Heavy Function Arguments` factor flags a module when too
many of its parameters are strings. The `tests/build_standard`
workflow-contract modules are covered by
[issue #257](https://github.com/leynos/gauss/issues/257). Two genuine parse
boundaries now carry newtypes:

- `MakeGoal` and `ModeSelector` in `ci_reachability_make.rs` are constructed
  only by their parsers, so `MakeRequest` cannot carry an unreviewed goal or an
  unresolved `MODE` value.
- `RunnerLabel` in `ci_reachability_runner.rs` is constructed only from a
  literal label, so host classification never re-validates a raw scalar.

The remaining helpers take the text they parse: Makefile lines, argv tokens,
YAML keys and rstest fixtures. The string is the domain there, and a wrapper
around a slice or a line would add indirection without an invariant. Those
modules are exempted per file in `.codescene/code-health-rules.json`, with
`String Heavy Function Arguments` set to weight `0.0`. Each rule set names one
path and records why, so a new module still reports the factor and a rename
fails closed rather than widening the exemption silently. Reassess an exemption
when its module gains a type that models the text it handles.

## Colour API migration

The paint type and action variants use British spelling in Rust. Update crate
callers to these names:

| Previous Rust name       | Current Rust name         |
| ------------------------ | ------------------------- |
| `Color`                  | `Colour`                  |
| `Action::SetStrokeColor` | `Action::SetStrokeColour` |
| `Action::SetFillColor`   | `Action::SetFillColour`   |

There are no compatibility aliases, so source callers must update these names.
`Action::identifier()` intentionally retains the recorded strings
`SetStrokeColor` and `SetFillColor`; persisted identifiers are unchanged.

## Spelling gate

`make spelling` enforces en-GB-oxendict spelling with the shared
`typos-config-builder gate`, which regenerates `typos.toml` from the shared
dictionary and `typos.local.toml`, then checks spelling and the shared phrase
corrections. `TYPOS_CONFIG_BUILDER_VERSION` in the `Makefile` pins the release
the gate runs (currently `v0.1.3`); raise it together with the regenerated
`typos.toml`, never on its own. The builder requires Python 3.14 or newer, so
the target passes `--python 3.14` and `uv` fetches that interpreter when the
host lacks one. Keep repository-specific exceptions in `typos.local.toml`, as
narrow patterns rather than bare accepted words.

`make spelling-exceptions-test` is the regression test for that rule. It is a
prerequisite of `make test`, and runs
`scripts/tests/test_spelling_exceptions.py` and
`scripts/tests/test_localization_spelling_exceptions.py` with
`uv run --no-project --python 3.13 --with pytest==9.0.2 --with
hypothesis==6.151.9`.
The `--with` options provision both test dependencies ephemerally, without a
project environment. The target sets
`HYPOTHESIS_STORAGE_DIRECTORY=/tmp/gauss-hypothesis` so Hypothesis stores its
example database in temporary storage outside the repository. The
`test_spelling_exceptions` module lists the four exempted terms (the linker
name, the level-of-detail abbreviation and the Spanish example word). It fails
if one of them is accepted as a bare word, if a current use in tracked Markdown
lies outside an exact ignore pattern, or if a pattern hides an unrelated use.
Add a pattern for each new legitimate use rather than accepting the word.

Some quoted material belongs only in documentation: a foreign-language
catalogue value, a deliberate counterexample, or an externally fixed API name.
List those exact expressions under `[patterns] markdown_only` in
`typos.local.toml`. The builder withholds them from the global ignore set and
renders them under `[type.markdown]`, so the same token in Rust source or in
English prose is still checked. The localization regression module proves each
quoted literal passes while an unrelated prose use and an adjacent typo still
fail.

Property tests vary whitespace in the four approved migration contexts and
generate near misses, including mismatched pairs, altered identifiers,
malformed backtick boundaries, line breaks and unrelated prose or source
references. They check that approved contexts remain covered and unrelated
tokens remain visible. The test also runs the pinned
`typos-config-builder gate` over a scratch repository with a copy of the
overlay, so it needs network access to fetch the shared dictionary and the
builder, as `make spelling` does.

## Coverage ownership

The trunk owns both persistent coverage outputs. On a push to `main`,
`.github/workflows/coverage-main.yml` measures coverage, writes the ratchet
baseline, and uploads the report to CodeScene. Pull-request CI measures the
same selection only to compare it with that baseline: it archives no report,
never calls CodeScene, and never receives `CS_ACCESS_TOKEN`. The call is what
moves to the trunk, not the archive: the uploader pins the `cs-coverage`
archive by digest, but the client refuses to run whenever CodeScene's API
changes shape, and on the trunk such a change no longer fails every pull
request.

The publisher never binds the token in an `env` block, because the uploader is
a composite action that would pass a step's environment on to its nested steps.
A check step writes whether the secret is set, the upload runs only when it is
and only for `refs/heads/main`, and the token reaches the uploader solely as its
`access-token` input. Runs share one concurrency group per ref and are never
cancelled, so triggered runs (a push or a dispatch) upload in commit order. A
manual re-run of an older run is an operator action: it republishes that
commit's coverage and baseline until the next push supersedes it.

Two gaps are known and accepted. Merges made by the Dependabot automerge
workflow with `GITHUB_TOKEN` fire no push, so they reach the publisher only
through a dispatch or the next ordinary push. A dispatch that replaces a
pending push uploads the same or a newer commit, but the shared action writes
the baseline only on a push, so the baseline stays one push behind until the
next one.

`make workflow-contracts`, which pull-request CI runs, holds this shape by
running `cv005-contracts check`, the shared contract library in
`leynos/shared-actions` (`packages/cv005-contracts`), from a full commit named
by `CV005_CONTRACTS_REF` in the Makefile. A fix to the rules is therefore a pin
bump. The target needs `uv`, which fetches the Python 3.13 the library runs
under. The repository's parameters are in `.github/cv005.toml`: its
`repository` name and the `[selection]` inputs the baseline measures, which the
publisher's generator must carry and every pull-request lane must match. The
library's own suite proves each rule refuses the shape it exists to refuse, so
this repository keeps no copy of the readers or the refusal cases. It reads
every workflow strictly (a repeated key is an error) and follows local
reusable-workflow calls transitively, so a called workflow cannot reach
CodeScene on a pull request's behalf.

## Coverage publisher runner

Gauss's main-branch coverage publisher runs on `ubicloud-standard-2`. The
estate left Namespace on 2026-09-03, so the former `namespace-profile-default`
label would leave the publisher queued forever. The job is single-process
coverage, so the smallest Ubicloud size serves it; it runs only on a push to
`main` or a dispatch, so no fork needs a hosted fallback.
`tests/runner_contract.rs` asserts the label by name, and
`.github/actionlint.yaml` registers it. Pull-request CI remains on
GitHub-hosted Linux.

### Inject environment readers

Clippy rejects direct calls to `std::env::var`, `var_os`, `vars`, and `vars_os`
in production code. Define a narrow environment-reader port and inject its
implementation at the application boundary instead. Inject a stub reader in
tests, so cases remain deterministic.

Clippy also rejects `std::env::set_var` and `remove_var`. Do not mutate the
process environment in tests; configure the stub reader with the values needed
by each case.

## GPUI harness behavioural tests

The root package owns the GPUI integration tests under `tests/`. The GPUI
behavioural test pattern uses `rstest-bdd` scenarios with the first-party
`rstest_bdd_harness_gpui::GpuiHarness` to inject a `gpui::TestAppContext`.

The root `Cargo.toml` declares the supporting development dependencies:

```toml
[dev-dependencies]
proptest = "1.11.0"
rstest-bdd-harness-gpui = "0.6.1"
serial_test = "4"
```

The root package also depends on itself, with the facade's `test-support`
feature enabled:

```toml
[dev-dependencies]
gauss = { version = "0.1.0", path = ".", features = ["test-support"] }
```

`src/lib.rs` gates `pub use gauss_core::test_helpers` behind
`any(test, feature = "test-support")`. Integration tests compile against the
library without `cfg(test)`, so the self dev-dependency is what enables the
facade for them. It follows the same pattern as `crates/gauss-core/Cargo.toml`
and means a plain `cargo nextest run -p gauss` resolves `gauss::test_helpers`
without a command-line `--features` flag.

Tests owned by `gauss-core` and `gauss-svg` keep importing
`gauss_core::test_helpers` directly, so neither crate gains a dependency on the
GPUI application. That boundary is recorded in the
[build-time crate move execplan](execplans/build-time-move-model-and-svg-tests.md).

The coverage workflows (`.github/workflows/ci.yml` and
`.github/workflows/coverage-main.yml`) still pass `features: test-support` to
their coverage step. That setting is independent of the self dev-dependency: it
enables the facade for coverage builds, while the self dev-dependency enables
it for ordinary root test runs.

Use `proptest` for property-based tests where helper contracts must hold across
generated inputs, such as non-finite vector values and repeated temporary-file
cleanup. Keep those properties focused on the invariant under test, with
example-based tests covering representative scenario behaviour.

The fallible `temp_guard` helper is exposed as `pub(super)` from
`tests/common/temp_file.rs`; ordinary cleanup tests share it through a `rstest`
fixture. The helper opens the process temporary directory as a
`cap_std::fs_utf8::Dir` capability and uses a UUID-suffixed relative filename.
The property tests call the helper directly for each generated case; setup
errors remain fallible in both routes.

Use the harness only for integration tests that need a GPUI test context. A
scenario selects it through the canonical path, so the macro supplies the GPUI
test attribute:

```rust,no_run
use rstest_bdd_macros::scenario;
use serial_test::serial;

#[scenario(
    path = "tests/features/draw_undo.feature",
    name = "Draw clicks add anchors and undo removes them",
    harness = rstest_bdd_harness_gpui::GpuiHarness,
)]
#[serial]
fn draw_undo_scenario() {}
```

The baseline tree marks stateful GPUI scenarios with `#[serial]` and declares
`serial_test = "4"`; PR #337 removes that serialization cleanup independently.
This migration neither adds `serial_test` nor introduces a process-wide lock.
The durable handles and the two-sided reset protocol remain the isolation
mechanism. Keep the scenario binding small; place the fixture-backed step
definitions and any durable `Entity` or window-handle state in the same test
module. See `tests/gpui_draw_undo_bdd.rs` for the complete working pattern.

Selection scenarios share their durable window lifecycle through
`tests/selection_bdd/support.rs`. That module stores only handles and screen
points needed by every selection test binary. Each binary defines its own typed
scenario payload and installs it with `set_scenario_data`; this keeps unused
fields out of binaries that do not need them. Framework-independent shape and
selection queries live in `test_support::selection`, where other integration
suites can reuse them without depending on GPUI. Include
`tests/common/selection_coordinates.rs` only in binaries that convert selection
coordinates, and keep pointer interaction helpers in `tests/common`.

Test support is organized around per-harness, capability-sized facades. This
replaces the deleted `tests/common/shared_helpers.rs`: each integration-test
binary owns a `tests/common/<harness>.rs` facade that declares only the focused
capability modules it needs and re-exports the narrow surface it consumes.
Shared implementations remain in focused modules under `tests/common/`; the
facade owns their composition for its harness.

For a new harness, add `tests/common/<harness>.rs` and include it with
`#[path = "common/<harness>.rs"] mod common;`. Declare only the capabilities
used by that harness and re-export only its helpers; do not recreate a global
helper module.

### Shell BDD support and test classification

Shell tests describe a user-visible action or observable state transition as a
Gherkin scenario under `tests/features/`. Keep render-tree presence, geometry,
and test-plumbing assertions as raw `#[gpui::test]` tests: Given/When/Then
language would hide that these checks depend on implementation structure rather
than behaviour. The retained structural inventory and rationale are recorded in
the [integration-test inventory](../tests/CONSOLIDATION_MAP.md) and the
[v0.6.0 beta adoption plan](execplans/adopt-rstest-bdd-v0-6-0-beta3.md).

The focused modules under `tests/shell_bdd/` provide shared support for the
behavioural shell scenarios:

- `support.rs` keeps shell-specific scenario state and rebuilds a
  `VisualTestContext` for each step. It uses `DurableShell` from
  `tests/common/durable_shell.rs` and the `scenario_state!` macro from
  `tests/common/scenario_state.rs`.
- `lifecycle.rs` re-exports the canonical, focused common helpers for
  application initialization and the initial draw.
- `click.rs` performs fallible selector-based clicks and drains pending GPUI
  work.
- `expect_equal.rs` and `expect_true.rs` return `TestSupportError` values from
  step assertions instead of panicking.

Include only the support modules that a test binary uses. Use a path attribute
such as `#[path = "shell_bdd/support.rs"]`. Selective inclusion keeps
unused-helper checks effective and avoids adding the complete shell support
surface to every GPUI integration test. Each stateful scenario must accept the
cleanup fixture; in the baseline tree it also carries `#[serial]` until PR #337
removes that attribute.

### Integration-test inventory validation

The authoritative integration-test inventory comes from the root `gauss`
package in Cargo metadata. The checker reads the target source markers,
classifies each target, and verifies the documented inventory markers in the
four inventory documents. Run it through the Make target:

```sh
make check-integration-test-inventory
```

This target invokes the repository script with `uv` using the following
equivalent command:

```sh
UV_CACHE_DIR=.uv-cache UV_TOOL_DIR=.uv-tools uv run \
  scripts/check_integration_test_inventory.py
```

`markdownlint` depends on this target, so documentation validation also fails
when the documented inventory differs from the current Cargo metadata.

### Stateful history scenarios

The `gpui_history_bdd` binaries combine rstest-bdd 0.6.1's injected
`&mut TestAppContext` with state that must survive BDD step boundaries. This
combination requires a thread-local, resettable state workaround. Do not use
`ScenarioState` or `Slot` fixture injection for these scenarios: the borrowed
GPUI context cannot cross steps through those fixture values.

Store a `DurableShell` in the thread-local state instead of a
`VisualTestContext`. `DurableShell` keeps the `Entity<Phase0Shell>` and
`AnyWindowHandle` that remain valid across steps. Use `DurableShell::open` for
normal interaction scenarios and `DurableShell::open_for_tests` when a history
step needs the test-only shell seams. Each step receives a fresh context and
rebuilds its short-lived visual context with
`shell.with_visual(cx, |visual_cx, entity| { ... })`. Use `shell.entity()` only
for reads that do not need a visual context.

The baseline tree marks every history scenario with `#[serial]`; PR #337
removes that attribute as separate cleanup. The GPUI harness runs each scenario
with its own context, and the thread-local state is covered by a two-sided
reset. Reset the state before a scenario through an rstest fixture, and reset
it again when that fixture's cleanup guard is dropped. Setup steps may also call
`reset_state()` before replacing the state, but they must never hold the
state-cell borrow while using the injected `TestAppContext`.

The essential shape is:

```rust,ignore
thread_local! {
    static STATE: RefCell<HistoryState> = RefCell::new(HistoryState::default());
}

fn reset_state() {
    STATE.with(|state| *state.borrow_mut() = HistoryState::default());
}

#[fixture]
fn state_cleanup() -> StateCleanup {
    reset_state();
    StateCleanup
}

#[scenario(
    path = "tests/features/history_drag_anchor_undo.feature",
    name = "Dragging an anchor creates one undo entry and undo restores it",
    harness = rstest_bdd_harness_gpui::GpuiHarness,
)]
#[serial]
fn drag_anchor_history(#[from(state_cleanup)] _cleanup: StateCleanup) {}
```

The step that creates the shell stores the returned `DurableShell`; later steps
accept `#[from(rstest_bdd_harness_context)] cx: &mut TestAppContext` and call
`with_visual` for the duration of each interaction or assertion.

Read-only steps may instead take a shared `&TestAppContext` through
`#[from(rstest_bdd_harness_context)]`; the harness injects the same context
instance for both forms. `tests/gpui_i18n_module.rs` proves this with pointer
identity between a mutable Given step and a shared Then step, and the
history-reset and file-dialog scenarios exercise shared `&TestAppContext`
assertions directly. The same target includes
`failed_gpui_scenario_cleans_up_and_next_is_isolated`, a `GpuiHarness` runtime
control that panics inside a scenario, observes the cleanup guard's Drop, and
then proves the next scenario starts with reset state and no GPUI windows.

### Stateful file I/O scenarios

The `gpui_file_io_*` scenario binaries cover Save and export dialog behaviour,
where a `Given` step opens a window that a later `When` or `Then` step must go
on to drive. A `gpui::VisualTestContext` borrows from the `TestAppContext` it
was built against, and the harness hands each step a fresh
`&mut TestAppContext`, so a context saved from one step would be tied to a
stale borrow by the time the next step runs: it cannot cross a step boundary.
These binaries store a `DurableShell` in scenario state instead: a
`gpui::Entity<Phase0Shell>` paired with the window's `AnyWindowHandle`, both of
which are cheap to copy and remain valid across steps.
`DurableShell::with_visual_cx` rebuilds a `VisualTestContext` from that handle
for the lifetime of a closure, giving a subsequent step a live context to act
on.

The `scenario_state!` macro lives in `tests/common/scenario_state.rs`, which
each binary that needs it includes via
`#[path = "common/scenario_state.rs"] mod scenario_state;`, the same pattern
used for the file I/O helper modules described below. Because step functions
cannot thread state through their arguments, each scenario binary keeps a
thread-local state cell instead. Invoke `crate::scenario_state!(StateType)`
once at the binary's crate root with any `Default`-implementing state type; the
macro generates the `STATE` cell, `with_state` and `reset_state` helpers, the
`ScenarioStateCleanup` drop guard, and the `scenario_state_cleanup` rstest
fixture. Every `#[scenario]` function must accept
`#[from(scenario_state_cleanup)] _cleanup: ScenarioStateCleanup` so the state
is reset both before and after the scenario runs. The simplest case stores a
bare `Option<DurableShell>`:

```rust,no_run
crate::scenario_state!(Option<DurableShell>);

fn shell() -> Result<DurableShell, TestSupportError> {
    with_state(|state| state.clone())
        .ok_or_else(|| TestSupportError::missing("shell handles", "set by the Given step"))
}

#[scenario(
    path = "tests/features/file_io_click_save_button.feature",
    name = "Clicking Save opens the save prompt",
    harness = rstest_bdd_harness_gpui::GpuiHarness,
)]
#[serial]
fn clicking_save_opens_prompt(#[from(scenario_state_cleanup)] _cleanup: ScenarioStateCleanup) {}
```

Scenarios that also exercise the filesystem hold a `TempSvgFile`: a
UUID-suffixed temporary SVG reached through a cap-std `Dir` capability rather
than an ambient path. Its owned `TempFileGuard` removes the file on drop, so
the scenario state owns the file's lifetime alongside the shell handle.
Scenario cleanup calls `TempSvgFile::cleanup` so removal failures propagate,
while `Drop` remains an idempotent best-effort fallback. File I/O must not run
while the `with_state` borrow is held; the save-dialog binary therefore stores
an `Option<Rc<TempSvgFile>>` and clones the `Rc` out of the cell before reading
the file, releasing the `RefCell` borrow first.

The file I/O helpers are deliberately not submodules of `common`. They live in
six focused modules under `tests/common/`, each pulled in only by the binaries
that use it, via `#[path = "common/<name>.rs"] mod <name>;`:

- `durable_shell.rs` — `DurableShell`, included by all four
  `gpui_file_io_*` binaries.
- `path_prompt.rs` — `assert_no_path_prompt` and `assert_path_prompt`,
  included by the click-save-button, open-dialog and save-dialog binaries.
- `temp_svg.rs` — `TempSvgFile`, included by the open-dialog,
  metadata-round-trip and save-dialog binaries.
- `temp_svg_write.rs`, `temp_svg_read.rs` and `temp_svg_exists.rs` — the
  `write`, `read_to_string` and `exists` operations on `TempSvgFile`, each
  included only by the binaries that perform that operation.

Splitting the helpers this finely means every module is fully used by every
binary that includes it, so the compiler still catches a genuinely unused
helper instead of a blanket `dead_code` expectation hiding it. It also keeps
these helpers out of the shared surface that every GPUI integration test
otherwise compiles. `assert_no_path_prompt(cx, context)` and
`assert_path_prompt(cx, context)` share the underlying
`did_prompt_for_new_path` check, while each step binding supplies its own
failure message via `context`.

See `tests/gpui_file_io_save_dialog.rs` for the fullest worked example,
combining a `DurableShell`, a shared `TempSvgFile`, and multiple export
scenarios, and `tests/features/file_io_*.feature` for the corresponding
specifications.

### rstest-bdd 0.6.1 maintenance notes

The workspace resolves all six members of the `rstest-bdd` family together at
`0.6.1`: `rstest-bdd`, `rstest-bdd-macros`, `rstest-bdd-harness`,
`rstest-bdd-harness-gpui`, `rstest-bdd-patterns`, and `rstest-bdd-policy`. Code
generated by `rstest-bdd-macros` 0.6.1 needs the asynchronous runner in
`rstest-bdd-harness` 0.6.1, so update the family in one step rather than mixing
0.6.0 and 0.6.1. The published GPUI adapter still targets GPUI `0.2.2`, and the
`GpuiHarness` context contract and `#[from(rstest_bdd_harness_context)]` step
pattern are unchanged. Keep GPUI `0.2.2` and the `rstest` `0.29.0` surface.

Gauss does not currently use the other 0.6.1 surface areas: its feature files
have no `Scenario Outline`, `Examples:` table, DocString, data table, or
Gherkin tag filters, and its steps have no `async fn` handlers or direct Tokio
dependency in any workspace manifest (Tokio is only a transitive dependency of
`rstest-bdd` and GPUI). Accordingly, the literal undeclared placeholder rule,
single-pass substitution, DocString media-type stripping before dedent, outline
data-table and empty-row fixes, tag-filter punctuation, and async runner await
fix require no local test edits. If a future feature adds them, remember that
undeclared `<name>` tokens stay literal and substitutions are not rescanned,
annotated DocString media types are stripped before dedenting, and all-empty
Examples rows are skipped before case numbering.

Do not adopt `TokioHarness` for Gauss merely because 0.6.1 fixes its runner. Do
not adopt GPUI 0.3, rstest-bdd 0.7, or guard-based `StepContext` borrowing; the
interim thread-local state pattern remains the supported v0.6 form. The local
`gauss_test_macros::allow_fixture_expansion_lints` workaround remains separate
from upstream's removal of the private example lint macro.

## Internationalization module boundary

The public localization API is re-exported from `gauss::i18n`: `Catalog`,
`Localizer`, `Locale`, `MessageId`, and `I18nError`. The private catalogue
module stores messages for one locale; its private `localizer` child owns the
locale-to-catalogue map, default locale, and lookup fallback. The parent
re-exports `Localizer`, and the public i18n facade re-exports it alongside the
other public types.

`Catalog` owns message storage and the default en-GB translations. `Localizer`
owns lookup: it checks the requested locale, then the default locale.
Construction from a locale-to-catalogue map asserts that the default locale's
catalogue is present. Adding a catalogue only inserts or replaces the catalogue
for its locale. If neither catalogue contains the requested message, lookup
returns `I18nError::MessageNotFound` with the effective locale. The
construction invariant keeps the fallback catalogue available.

Keep storage and translation population separate from lookup and fallback. The
focused modules keep the implementation within the 400-line source-file budget
while making each responsibility easier to maintain. The boundary is
implemented in `src/i18n/mod.rs`, `src/i18n/catalog/mod.rs`, and
`src/i18n/catalog/localizer.rs`.

Shipped translations are compile-time tables in `src/i18n/catalog/locales/`,
one module per tag. The private `SHIPPED` registry in `locales/mod.rs` is the
single source of locale tags; `Catalog::shipped_tags` exposes it, and
`Localizer::with_shipped_catalogs` builds a localizer from it.
`locales/tests.rs` checks tag order against an independent oracle, source key
parity, duplicate keys, placeholder parity, and lookup. When adding a locale,
update the module, the registry, the test oracle, and the localization glossary
together. The translator-facing workflow is in `docs/translators-guide.md`.

## The build standard

Development, test, lint, and typecheck builds use the `mold` linker on Linux;
the parallel frontend flag is nightly-only, and the pinned `1.99.1` is stable,
so it is not used. These are defaults in `.cargo/config.toml`, which Cargo
discovers on its own, so a bare `cargo build` gets them. `mold` ships for Linux
only, so the linker flag lives in a Linux-only table and macOS and Windows keep
their platform linker. Cargo selects one `rustflags` source rather than merging
them, so every source repeats the same flags apart from the linker.

An assigned `RUSTFLAGS` replaces the configuration's flags, so the Makefile
recipes that set it compose the standard's flags onto any inherited value (CI's
`setup-rust` exports one). Two builds are deliberately excluded: coverage
assigns `RUSTFLAGS` without the fast flags, because a measurement should not
depend on them, and the release recipe and workflow keep the platform linker,
because they assign `RUSTFLAGS` (even an empty value displaces the
configuration). Cargo has no per-profile `rustflags`, so a direct
`cargo build --release` takes the configuration's flags unless `RUSTFLAGS` is
assigned too.

On Linux, install `mold` before building: the configuration names it, so a
build without it fails at link time. For `x86_64-unknown-linux-gnu` and
`aarch64-unknown-linux-gnu`, install `clang` too; `.cargo/config.toml` selects
it as the linker. CI installs `mold` through `setup-rust`'s `install-mold`
input. `tests/build_standard/contract.rs` holds the standard. It reads the
configuration sources, the `make -n` output for development targets on Linux
and macOS (each keeping the caller's own `RUSTFLAGS`) and for the release
target on Linux. A workflow check covers the coverage exclusion. It also reads
the `setup-rust` steps of CI workflows (each must pass `install-mold`), so a
flag lost through a recipe or workflow edit fails there.
`tests/build_standard/rust_flags.rs` checks that a `RUST_FLAGS` override on the
`make` command line reaches every recipe that composes it. The decision is
recorded in [ADR 0006](adrs/adr-0006-rust-build-standard.md). The contract runs
`make -n`, so a direct `cargo test` needs GNU make on the `PATH`. It fails when
`make` is missing instead of skipping, so a missing tool cannot read as a pass.

### Workspace packaging

No crate in this workspace is published. `gauss`, `gauss-core`, `gauss-svg` and
`gauss-test-macros` set `publish = false` in their manifests, and
`test_support` is built only for tests, because Gauss ships as a desktop
application rather than as a library. The crate boundaries therefore describe
internal composition, not a public API with external consumers. The decision,
and the dependency rules it leaves in force, are recorded in
[Repository / crate structure](gauss-architecture-design.md) section 17.

### Development build footprint

The `dev` profile sets `incremental = false` and `debug = 0` in the root
`Cargo.toml`, and no named `dev` package override pins debug information for
`gauss`, `gauss-core` or `gauss-svg` (a package table outranks the profile and
the environment, so one would defeat `CARGO_PROFILE_DEV_DEBUG`), so a dev build
keeps no incremental state or debug information. To debug the workspace crates,
set `CARGO_PROFILE_DEV_DEBUG=true`; to rebuild incrementally, set
`CARGO_INCREMENTAL=1` (unset any `sccache` wrapper first, which refuses
incremental builds). The `test` profile keeps first-party debug information.
The pin is stable, so the native Cargo metadata key
(`[unstable] embed-metadata`) does not apply and the configuration must not
carry it. `tests/build_footprint_contract.rs` holds the settings by parsing the
repository's own configuration. It starts no Cargo process.

### Cranelift

Exception: Cranelift is not the development-profile backend, because Cranelift
requires a nightly toolchain and this repository pins the stable `1.99.1`
(recorded 2026-09-29 on `1.92.0`; the reason, a stable pin, has not changed,
and no measurement was taken on `1.99.1`). Revisit if the repository moves to a
nightly pin; leynos/gauss#186 is investigating the toolchain.
