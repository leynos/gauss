# Architectural decision record (ADR) 007: Resolve the inherited proc-macro-error2 future incompatibility

## Status

Proposed (2026-11-18) — awaiting the owner's dependency disposition before any
manifest or lockfile change.

## Date

2026-11-18.

## Context and problem statement

Gauss inherits a Rust future-incompatibility warning from an unmaintained
transitive crate. The locked path is:

```plaintext
gauss -> gpui 0.2.2 -> stacksafe 0.1.4 -> stacksafe-macro 0.1.4
      -> proc-macro-error2 2.0.1 -> proc-macro-error-attr2 2.0.0
```

The compiler reports:

```plaintext
warning[E0365]: extern crate `proc_macro` is private and cannot be re-exported
   --> .../proc-macro-error2-2.0.1/src/lib.rs:494:13
    |
494 |     pub use proc_macro;
    |             ^^^^^^^^^^
    |
    = warning: this was previously accepted by the compiler but is being phased
      out; it will become a hard error in a future release!
    = note: for more information, see issue #127909
```

The repository first disclosed the warning during the `rstest-bdd` 0.6.0
migration. It is a warning on the pinned Rust 1.99.1 toolchain, not an observed
hard failure, and the report does not name the first compiler release that will
reject it.[^1] [`GnomedDev/proc-macro-error-2#13`][upstream-issue] tracks the
defect; the proposed fix in [pull request #14][upstream-pr] was never merged,
and the repository was archived on 7 June 2026.

`proc-macro-error2` is also unmaintained. RUSTSEC-2026-0173 records that the
author recommends migration and lists no patched version.[^2] The Rust 1.x
crate has already addressed both points: `stacksafe-macro 1.0.2` removed
`proc-macro-error2` while staying on Syn 2, and `1.0.3` moved to Syn 3 and
added further diagnostics.

`fast/stacksafe` itself is active: its last push was 22 August 2026, and it
publishes `stacksafe` and `stacksafe-macro` 1.0.0 through 1.0.3. It has no 0.1
maintenance branch and no 0.1.5 release, so the 0.1 line stopped at
`stacksafe-macro 0.1.4` (26 June 2025). A request for a 0.1.5 backport is
tracked as [`fast/stacksafe#18`][stacksafe-issue].

The consumer constraint is the reason this was not a lockfile-only update when
this record was written. `gpui 0.2.2`, the version the workspace locks, requires
`stacksafe = "0.1"` (`^0.1`), so the resolver cannot select any 1.x release,
and `gpui-component 0.5.1` requires `gpui = "0.2.2"`. Zed merged the
`stacksafe` bump in its own repository and, on 9 December 2026, published
`gpui 0.3.0` with `stacksafe ^1.0` behind an off-by-default `stacker`
feature.[^3] That release does not resolve the constraint for this workspace,
because `gpui-component 0.5.1` and `rstest-bdd-harness-gpui 0.6.0` both hold it
on the 0.2 line; see Option C.

### Baseline evidence

Recorded on 18 November 2026 before any manifest or lockfile change:

- Revision `740f4145fce689b1b1cf1daa00bba3c067403189`; `Cargo.lock` SHA-256
  `a40d4cc832b309299146fe05648a9d30906738771aaf9015e0ba4ab5e4de3c04`.
- Host `x86_64-unknown-linux-gnu`; `rustc 1.99.1 (58cf8f9c3 2026-10-13)` and
  `cargo 1.99.1 (5f94df478 2026-08-27)`. Builds pass through the shared compile
  admission wrapper (`RUSTC_WRAPPER=build-limits-rustc`,
  `RUSTDOC=build-limits-rustdoc`) with `RUSTFLAGS` unset.
- `bash scripts/check-build-tools.sh` exits 0 with `mold` 2.41.0, a usable
  `clang`, and the 1.92.0, 1.99.1 and `nightly-2026-08-07` toolchains present.
- The locked inverse tree resolves `proc-macro-error2 v2.0.1` through
  `stacksafe-macro v0.1.4` (`proc-macro`), `stacksafe v0.1.4`, and
  `gpui v0.2.2`, which is reached by `gauss`, `gpui-component v0.5.1`, and
  `rstest-bdd-harness-gpui v0.6.0`.
- `proc-macro-error2 2.0.1` requires `proc-macro-error-attr2 2.0.0`,
  `proc-macro2`, `quote`, and `syn 2.0.111`. The unrelated
  `proc-macro-error3 3.1.1` and `proc-macro-error-attr3 3.1.1` pair stays in
  the graph for `rstest-bdd-macros`.
- The baseline
  `cargo check --locked --workspace --all-targets --all-features --future-incompat-report`
  run finishes in 24m27s in a fresh target directory, exits 0, and warns that
  `proc-macro-error2 v2.0.1` contains code the compiler will reject. Cargo
  assigns report id 1, and `cargo report future-incompatibilities --id 1`
  prints E0365 at `proc-macro-error2-2.0.1/src/lib.rs:494:13`, naming
  `rust-lang/rust#127909` as the tracking issue.

## Decision drivers

- Remove a warning that will become a hard error without changing compiler
  versions or suppressing diagnostics.
- Avoid carrying an unmaintained crate with no patched release.
- Keep `gpui 0.2.2` and `gpui-component 0.5.1`, the versions the application is
  built and tested against, for any interim change. A deliberate major upgrade
  is a separate decision with its own scope.
- Keep `#[stacksafe]` output for valid functions unchanged.
- Prefer a lockfile-only consumer change when a supported release exists.
- Keep any interim mechanism reviewed, narrowly scoped, and easy to remove.

## Requirements

### Functional requirements

- A normal workspace build must emit no E0365 warning attributed to
  `proc-macro-error2`.
- Effective stack growth for valid `#[stacksafe]` functions must not change.
- The messages `"#[stacksafe] can only be applied to functions"` (at the macro
  call site) and `"#[stacksafe] does not support async functions"` (at the
  async token span) must be preserved.
- `gpui 0.2.2` must remain the resolved GPUI node.

### Technical requirements

- No lint suppression, `--cap-lints`, `RUSTFLAGS` masking, or toolchain change.
- No unreviewed Git patch.
- The workspace must keep passing `make check-fmt` and `make test` on Linux
  with all targets and features, and `make lint` must not report any finding
  beyond the seven pre-existing `bumpy-road-function` findings in
  `crates/gauss-core/src/model/`. `make lint` cannot pass at the baseline: the
  `CI` workflow at `main` revision `740f414` fails the same Whitaker stage for
  the same reason. Clearing those findings is a prerequisite owned by a
  separate change, so a candidate satisfies this requirement by adding no new
  findings rather than by making the gate exit zero.
- The preserved messages and spans are demonstrated by `trybuild` compile-fail
  fixtures in `crates/test_support`, added with the approved change, that cover
  a non-function item and an `async fn`. That crate already hosts `trybuild`
  fixtures via `scenario_state_macro_ui`, and it is a normal library crate, so
  the fixtures exercise the macro in a consumer-shaped context rather than
  inside a procedural-macro crate.
- Any dependency change requires the owner's explicit approval.

## Options considered

### Option A: upstream `stacksafe` 0.1.5 backport

Ask `fast/stacksafe` to publish 0.1.5 releases of `stacksafe` and
`stacksafe-macro` that backport the `stacksafe-macro 1.0.2` diagnostic change
to the 0.1 line. The change removes `proc-macro-error2`, keeps Syn 2, and
preserves generated code. Because `gpui 0.2.2` already admits `^0.1`, the
dependency update itself is lockfile-only. The approved change is still not
confined to the lockfile: the technical requirements also add the `stacksafe`
fixture dev-dependency to `crates/test_support/Cargo.toml` and the compile-fail
fixtures beside it. No Gauss source change is needed. This is the smallest
supported end state.

The option depends on an upstream release that does not exist today. It also
needs a maintenance branch: upstream publishes only `main`, and the 0.1.4
release predates the 1.0 line. [`fast/stacksafe#18`][stacksafe-issue] requests
the backport and offers to prepare the 0.1 pull request.

### Option B: reviewed vendored `stacksafe-macro` 0.1.4 patch

Add the published `stacksafe-macro 0.1.4` source under
`vendor/stacksafe-macro`, a path-based `[patch.crates-io]` entry, and a root
`workspace.exclude` entry. Limit the source change to the diagnostic path,
mirroring `stacksafe-macro 1.0.2`: replace `#[proc_macro_error]`,
`abort_call_site!`, and `abort!` with `syn::Error` and `to_compile_error()`,
and keep the rest of the macro unchanged.

This removes `proc-macro-error2` immediately and remains compatible with
`gpui 0.2.2`. It is an interim consumer change: the repository owns a copy of
third-party source until upstream publishes 0.1.5. Another consumer carries the
same remedy for this dependency path and has an open issue tracking its
removal.[^4]

### Option C: upgrade `gpui` and `gpui-component`

Upgrade to a GPUI release whose `stacksafe` requirement admits 1.x. Such a
release now exists, but it does not by itself remove the crate.

`gpui 0.3.0` (9 December 2026) changed two things at once. It requires
`stacksafe ^1.0`, so the resolver can finally leave the 0.1 line. It also makes
`stacksafe` optional behind a new `stacker` feature, which is not in `default`.
A scratch project that depends on `gpui 0.3.0` and `gpui-component 1.0.0`
resolves 496 packages with no `stacksafe`, `stacksafe-macro`,
`proc-macro-error2` or `proc-macro-error-attr2` node at all.

That leaves two viable sub-options:

- **C1: `gpui 0.3.0` with `gpui-component 1.0.0`.** `gpui-component 1.0.0`
  (14 December 2026) depends on `gpui =0.3.0`, so the two move together. This
  is a major-version hop across two crates, because `0.5.1 -> 1.0.0` and
  `0.2.2 -> 0.3.0` change every API the application's UI layer touches.
- **C2: `gpui 0.3.0` alone.** `gpui-component` must then be dropped, since no
  `gpui-component` release admits both `0.2.2` and `0.3.0`.

Keeping `gpui-component 0.5.1` is not a third option. It requires
`gpui ^0.2.2`, so the resolver would keep `gpui 0.2.2` alongside any `0.3.0`
tree, `stacksafe 0.1` would survive, and the warning with it. Earlier
`gpui-component` releases do not help either: 0.10.0 through 0.13.0 depend on
`gpui-base` and `gpui-pre` from
[`longbridge/gpui-kit`](https://github.com/longbridge/gpui-kit) rather than on
`gpui`, so adopting one of them replaces the application's GPUI stack instead
of updating a dependency; 1.0.0 is the release that returns to `gpui`.

Two further constraints block every sub-option today:

- `rstest-bdd-harness-gpui 0.6.0`, the published release this workspace uses,
  requires `gpui ^0.2.2`. A scratch project combining `gpui 0.3.0`,
  `gpui-component 1.0.0` and that harness resolves **two** `gpui` nodes,
  `0.2.2` and `0.3.0`, and the 0.2.2 node still pulls `stacksafe` 0.1,
  `stacksafe-macro` 0.1.4 and `proc-macro-error2` 2.0.1. The harness's
  repository has an unpublished `0.7.0` whose workspace pins `gpui 0.2.2` from
  a vendored path, so it does not lift the constraint either.
- The harness type is used by every GPUI behavioural test through
  `harness = rstest_bdd_harness_gpui::GpuiHarness`, so it cannot simply be
  removed without rewriting that test surface.

Option C in its C1/C2 forms therefore becomes available only once a
`rstest-bdd-harness-gpui` release admits `gpui 0.3.0`. None is published. The
request is tracked as
[`leynos/rstest-bdd#1094`](https://github.com/leynos/rstest-bdd/issues/1094),
milestoned `v0.7.0`, which records the API comparison showing that every item
the harness uses survives the bump. A Git dependency on Zed, or on the
harness's repository, would be a large, unreviewed source change outside this
issue's authority.

### Option D: patch `proc-macro-error2` itself

Vendor a fixed `proc-macro-error2` that makes the `extern crate` public. This
retains an unmaintained crate under RUSTSEC-2026-0173, keeps the dependency in
the graph, and patches code that upstream has abandoned. It treats a symptom
rather than removing the dependency.

### Option E: no change

Disclose the warning, leave the issue open, and wait for upstream. This is
truthful but does not meet the issue's acceptance criterion that the warning is
gone.

| Option | Removes the crate | Needs upstream | Source change | Fits `gpui 0.2.2`          |
| ------ | ----------------- | -------------- | ------------- | -------------------------- |
| A      | Yes, at 0.1.5     | Yes            | Fixtures only | Yes                        |
| B      | Yes, immediately  | No             | Vendored      | Yes                        |
| C1     | Yes               | No             | Large         | No, moves to 0.3.0         |
| C2     | Yes               | No             | Large         | No, drops `gpui-component` |
| D      | No                | No             | Vendored      | Yes                        |
| E      | No                | No             | None          | Yes                        |

_Table 1: Dependency disposition options. C1 and C2 both also need an
unpublished `rstest-bdd-harness-gpui` release, so neither is reachable today._

## Decision outcome / proposed direction

The preferred end state is Option A: an upstream 0.1.5 maintenance release,
followed by a lockfile update plus the same fixture dependency and compile-fail
fixtures, with no Gauss source change. Because no such release exists, the
owner is asked to approve Option B as the interim consumer change, with Option
A as the removal trigger. If the owner does not approve B, the recorded
disposition is Option E and the issue remains open with the warning disclosed.

Option C1 is now a real long-term route, but not an interim one. `gpui 0.3.0`
and `gpui-component 1.0.0` remove `proc-macro-error2` completely, and they are
the direction the application will have to move in eventually. They also
require a GPUI API migration across the whole UI layer and an unpublished
`rstest-bdd-harness-gpui`, so adopting them belongs in a separate change with
its own plan rather than in a fix for E0365. This record therefore keeps Option
B as the interim disposition and names C1 as the strategic successor to Option
A, not as a competitor to it.

Option B is limited to the diagnostic path:

- the crate name and version remain `stacksafe-macro 0.1.4`, so the
  `stacksafe 0.1.4` companion pin `=0.1.4` still resolves;
- the `proc-macro-error2` dependency is removed;
- `syn` stays on 2.x with the `full` feature;
- valid-function generated code is unchanged;
- both diagnostics keep their previous messages and spans;
- `crates/test_support` gains `stacksafe = "0.1.4"` as a dev-dependency, so the
  compile-fail fixtures can apply `#[stacksafe]`. No crate in the workspace
  depends on `stacksafe` today, and the macro is not reachable through `gpui`,
  so the fixture host needs the direct declaration. This is a further
  dependency change and falls under the same approval.

Manifest changes for Option B are therefore exactly three: the new
`[patch.crates-io]` entry and the `workspace.exclude` entry in the root
`Cargo.toml`, and the dev-dependency in `crates/test_support/Cargo.toml`.

Removal trigger: delete the vendored crate, the `[patch.crates-io]` entry, and
the `workspace.exclude` entry once `stacksafe` and `stacksafe-macro` 0.1.5 are
published and the lockfile resolves to them without the patch. A 0.1.5 release
is necessary but not sufficient: the release must actually drop
`proc-macro-error2`, so removal also requires `cargo tree` to show no
`proc-macro-error2` node, the compile-fail diagnostics to still match, and a
fresh
`cargo check --locked --workspace --all-targets --all-features
--future-incompat-report`
to stop naming the crate. The fixture dev-dependency stays, because the
compile-fail fixtures outlive the patch, but it moves to the 0.1.5 requirement
in the same change. If removal is instead triggered by a `gpui` release that
admits `stacksafe` 1.x, the fixture dependency must move to that line and its
diagnostic expectations be re-validated: leaving it on `^0.1.4` would pull the
0.1 macro back in and either duplicate `stacksafe` or fail to resolve.

## Consequences

- Option B makes the workspace depend on a reviewed local copy of a
  third-party macro crate until upstream releases.
- Under Option B, `Cargo.lock` changes in exactly four entries:
  `proc-macro-error2` and `proc-macro-error-attr2` disappear, the
  `stacksafe-macro 0.1.4` entry loses its checksum and its `proc-macro-error2`
  dependency because it becomes a path package, and the `test_support` entry
  gains `stacksafe` among its dependencies. No package beyond those four should
  change. Under Option A, `proc-macro-error2` and `proc-macro-error-attr2`
  disappear, the `stacksafe` and `stacksafe-macro` entries move to 0.1.5
  without the path-package rewrite, and the `test_support` entry still gains
  `stacksafe`.
- The `stacksafe` and `stacker` runtime behaviour is untouched.
- GPUI remains pinned at 0.2.2, so the upstream GPUI release constraint
  remains open.

## Known risks and limitations

- Validation is Linux-only. The macro is platform-independent, but macOS and
  Windows builds are not exercised here.
- The repository has no first-party stack-depth stress test. GPUI is the only
  consumer of `#[stacksafe]`, so runtime equivalence rests on unchanged
  generated code and the existing GPUI behavioural tests.
- The change affects only the error path. Valid functions are expanded by the
  same `quote!` block as before.
- `stacker` and `psm` are unchanged.
- Until upstream publishes 0.1.5, the vendored copy must be reviewed whenever
  the dependency graph changes.
- `gpui 0.3.0` now satisfies the removal condition that used to be missing: it
  admits `stacksafe 1.x`, and its `stacker` feature is off by default. It is
  still not a removal route today, because `gpui-component 0.5.1` and
  `rstest-bdd-harness-gpui 0.6.0` hold the workspace on the 0.2 line. The
  removal route opens when both admit `gpui 0.3.0`; see Option C1.
  `gpui-component 1.0.0` already does; the harness does not.[^3]

## References

- Issue: [`leynos/gauss#246`](https://github.com/leynos/gauss/issues/246).
- Backport request: [`fast/stacksafe#18`][stacksafe-issue].
- Harness request:
  [`leynos/rstest-bdd#1094`](https://github.com/leynos/rstest-bdd/issues/1094).
- Upstream report: [`GnomedDev/proc-macro-error-2#13`][upstream-issue].
- Proposed upstream fix: [`GnomedDev/proc-macro-error-2#14`][upstream-pr].
- Advisory:
  [RUSTSEC-2026-0173](https://rustsec.org/advisories/RUSTSEC-2026-0173.html).
- Compiler context:
  [`rust-lang/rust#127909`](https://github.com/rust-lang/rust/issues/127909).
- Prior consumer remedy:
  [`IanTeda/Personal-Ledger#517`](https://github.com/IanTeda/Personal-Ledger/issues/517).
- 0.1.4 source commit:
  `a5c029b7d3a5fe6771ecd79266b6e21313cfa174` in `fast/stacksafe`.

[^1]: The warning was disclosed in
    `docs/execplans/adopt-rstest-bdd-v0-6-0.md` as an out-of-scope transitive
    warning emitted during `make lint`. Issue #246 reports it on Rust 1.92.0
    validation; the repository now pins `1.99.1` in `rust-toolchain.toml`. No
    compiler change is part of this decision.

[^2]: RustSec Advisory Database, "RUSTSEC-2026-0173: proc-macro-error2 is
    unmaintained", <https://rustsec.org/advisories/RUSTSEC-2026-0173.html>.

[^3]: Zed merged the `stacksafe` bump in
    [`zed-industries/zed#62468`](https://github.com/zed-industries/zed/pull/62468)
    and closed
    [`zed-industries/zed#66275`](https://github.com/zed-industries/zed/issues/66275)
    on 30 October 2026. `gpui 0.3.0` was published to crates.io on
    9 December 2026 and requires `stacksafe ^1.0` behind an off-by-default
    `stacker` feature. The earlier recommendation to pin a Git revision applied
    while no release carried the bump; it no longer does. See
    [discussion #55271](https://github.com/zed-industries/zed/discussions/55271)
    for the release follow-up.

[^4]: [`IanTeda/Personal-Ledger#517`](https://github.com/IanTeda/Personal-Ledger/issues/517),
    opened 11 November 2026, tracks removing exactly such a
    `vendor/stacksafe-macro` patch. It was added for the same
    `gpui -> stacksafe 0.1 -> stacksafe-macro` path to clear E0365.

[upstream-issue]: https://github.com/GnomedDev/proc-macro-error-2/issues/13
[upstream-pr]: https://github.com/GnomedDev/proc-macro-error-2/pull/14
[stacksafe-issue]: https://github.com/fast/stacksafe/issues/18

## Addenda

- **2026-11-18:** Decision record created with status Proposed. The baseline
  evidence, owner decision, candidate evidence, and gate results are added
  after review.
- **2026-11-18:** Opened [`fast/stacksafe#18`][stacksafe-issue] requesting the
  Syn 2-compatible 0.1.5 backport. The request offers the 0.1 maintenance pull
  request, records the `gpui 0.2.2` `^0.1` constraint, and links
  [`GnomedDev/proc-macro-error-2#13`][upstream-issue] and RUSTSEC-2026-0173.
- **2026-11-18:** No new Zed issue was opened. `zed-industries/zed#66275`
  already covers the missing `gpui` publication. Its maintainer reply on
  30 October 2026 states that automated GPUI releases are being prepared, that
  a pinned Git revision is required until then, and that follow-up belongs in
  discussion #55271 rather than a new issue. That thread is the recorded
  follow-up trigger for revisiting Option C.
- **2026-11-18:** The baseline evidence was captured and the repository gates
  were run. `make check-fmt` passes after `make fmt`. `make lint` reaches
  Whitaker and reports seven pre-existing `bumpy-road-function` findings in
  `crates/gauss-core/src/model/`, none of which this branch touches.
  `make test` reached 1449 passing tests with no failures before its two-hour
  budget expired, with three trybuild tests unreported and the doctests not
  started. The remainder was then run separately with the gate's own
  `RUSTFLAGS` and `RUSTDOCFLAGS`: all three trybuild tests passed and every
  doctest invocation passed, giving 1452 passed, 1 skipped and 0 failed in
  total. The `make test` command itself was interrupted, so it is recorded as
  interrupted rather than passing, and the two results are reported separately.
  The decision gate is still outstanding, so this branch applies no manifest or
  lockfile change and the status remains Proposed.
- **2026-11-18:** Amended the lint technical requirement while the record is
  still Proposed. It required `make lint` to pass, which no state of this
  repository can satisfy yet, so the requirement now reads as "no finding
  beyond the seven recorded baseline findings". The baseline workspace does not
  meet that clause and cannot until the findings are cleared by a separate
  change; a candidate meets it by adding no findings. The ExecPlan's `V6`
  applies the same criterion.
- **2026-12-08:** Re-checked the upstream state.
  [`fast/stacksafe#18`][stacksafe-issue] is still open with no comments and no
  edits since it was filed on 18 November 2026, and it is the repository's only
  open issue. The repository has not been pushed since 22 August 2026,
  publishes only a `main` branch, and has no 0.1.5 tag. crates.io still
  publishes no 0.1.5: the 0.1 line ends at `stacksafe` and `stacksafe-macro`
  0.1.4 (26 June 2025), and the newest releases remain 1.0.3 (27 July 2026).
  `gpui 0.2.2` still requires `stacksafe ^0.1`, and `gpui-component 0.13.0`
  (7 December 2026) still depends on `gpui-base` and `gpui-pre` rather than
  `gpui`. Neither removal route had opened as of that date, so Option A and the
  GPUI route to Option C were unavailable and the disposition was unchanged.
- **2026-12-15:** Re-checked again. [`fast/stacksafe#18`][stacksafe-issue] is
  still open with no comments and no edits. crates.io still publishes no 0.1.5
  and no `stacksafe` release newer than 1.0.3. The GPUI side has moved:
  `gpui 0.3.0` was published on 9 December 2026 requiring `stacksafe ^1.0`
  behind an off-by-default `stacker` feature, and `gpui-component 1.0.0`
  followed on 14 December 2026 requiring `gpui =0.3.0`. A scratch resolution of
  `gpui 0.3.0` plus `gpui-component 1.0.0` contains no `stacksafe`,
  `stacksafe-macro`, `proc-macro-error2` or `proc-macro-error-attr2` node.
  Adding `rstest-bdd-harness-gpui 0.6.0` reinstates a `gpui 0.2.2` node, and
  with it `stacksafe` 0.1, `stacksafe-macro` 0.1.4 and `proc-macro-error2`
  2.0.1, because that harness requires `gpui ^0.2.2`. Option C is therefore
  restated as C1 (move to `gpui 0.3.0` with `gpui-component 1.0.0`) and C2
  (move to `gpui 0.3.0` and drop `gpui-component`), both blocked on an
  unpublished `rstest-bdd-harness-gpui` release. Option A and Option B are
  unchanged, and the disposition remains blocked on the owner's approval.
- **2026-12-15:** Opened
  [`leynos/rstest-bdd#1094`](https://github.com/leynos/rstest-bdd/issues/1094),
  milestoned `v0.7.0`, asking the harness to adopt `gpui` 0.3.x. The issue
  records the API comparison against the `gpui 0.3.0` source: `run_test`,
  `TestDispatcher`, `TestAppContext`, the `gpui::test` macro and
  `VisualTestContext` all survive with the same names and the same
  `test-support` gating, so the bump is a version change rather than a
  redesign. It also records two items that need decisions rather than a bump:
  `vendor/gpui` and `vendor/gpui-macros` are handwritten shims that implement
  only the test surface, and would have to move to 0.3.0 or be retired in
  favour of upstream, which itself ships that surface; and `gpui 0.3.0`
  declares no `rust-version`, so the effect on the 1.88 workspace MSRV needs
  measuring. This is the recorded follow-up trigger for revisiting Option C1.
