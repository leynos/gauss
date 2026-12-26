# Paralegal editor trial

## Decision and scope

Defer all three policies in [issue 357][trial] until the analyser can run under
compiler admission. Keep the [inward dependency check][graph] mandatory and
independent. This investigation adds no production annotations or continuous
integration (CI) gate. It does not block Phase 1.

On 26 December 2026, searches for `paralegal` in ViewKomment issues, pull
requests and commits returned no matches. No matching path appeared in the
[ViewKomment tree][vk]. Unpublished results and differently named experiments
remain possible. There was no measured baseline or fixture to reuse.

## Reproduction

The Gauss revision was `a070fa1f2820a794cb95910163ad2ef2479bbfac`. The selected
[Paralegal revision][pin] specifies `nightly-2026-04-20` with `rustc-dev`,
`rust-src`, `rustfmt` and `clippy`. Keep that environment separate from the
supported Gauss compiler and nightly formatter under
[ADR 0006](adrs/adr-0006-rust-build-standard.md).

The trial provisioned the pinned nightly in a separate Rustup home and started
a locked source build with the managed compiler wrapper. Provisioning succeeded
with `1.97.0-nightly (e22c616e4 2026-04-19)`. The blocker arises when the
analyser launches its own Cargo process, independently of whether the analyser
itself builds.

The [command builder][builder] unconditionally replaces `RUSTC_WRAPPER` in that
child with the Paralegal launcher. The [launcher][launcher] sends compilation
directly to `paralegal-flow-impl`. It does not forward the invocation through
the inherited wrapper. On the trial host, that would skip the required
`build-limits-rustc` admission step. The trial stopped before running that
command. A supported way to preserve admission or a separate approved runner is
a prerequisite for the paired tests.

Reproduce the conflict without starting a compiler. Run these commands from the
root of the pinned Paralegal source on a managed build host. The first command
should show the admission wrapper. The remaining commands show the replacement
and the executable that receives real compilations.

```sh
printf '%s\n' "$RUSTC_WRAPPER"
sed -n '129,137p' crates/cli/src/main.rs
sed -n '345,377p' crates/cli/src/main.rs
```

The trial used the following setup with an empty experiment directory `$E` and
the pinned source as the current directory. The installation commands describe
the build sequence and do not launch graph extraction.

```sh
export RUSTUP_HOME="$E/rustup" CARGO_TARGET_DIR="$E/target"
export RUSTUP_TOOLCHAIN=nightly-2026-04-20
rustup toolchain install nightly-2026-04-20 --no-self-update --profile minimal -c rustc-dev,rust-src,rustfmt,clippy
for crate in cli plugin compiler; do
    cargo install --locked --root "$E/prefix" --path "crates/$crate" || break
done
```

No entry point, marker or callback was analysed. Cold and warm analysis time,
peak memory, annotation effort, false alarms and missed violations remain
unknown for every policy. The wrapper conflict gives no evidence about the
accuracy of the analyser.

## Policy decisions

- **Dispatch.** Defer until [core dispatch][dispatch] exists. At this
  revision, `Phase0Shell::execute_model_action` routes deletion through
  `execute_delete_selection` in GPUI. A headless driver should mark the intent,
  dispatch boundary and removal sink. It should accept deletion through
  dispatch and reject a direct `Document::remove_shape_by_id` call on the same
  initial shape. This would test a bypass within one crate that an edge check
  cannot distinguish.
- **Document commands.** Defer until control dependence can be demonstrated.
  Mark the driver action, `EngineState::apply_document_command` and the
  document write. Accept an internal write by a command under
  [ADR 0001](adrs/adr-0001-command-docop-relationship.md). Reject a direct
  constant write conditional on the action, including through a helper and a
  closure. The constant carries no action data. Executing a command earlier in
  the driver does not authorize a later independent write. Initialization,
  document replacement, `undo_document` and `redo_document` need separate
  passing controls.
- **External effects.** Defer until [the port boundary][ports] exists.
  Mark the request, port invocation and effect sink in a single test crate.
  Accept the injected fake and reject a direct effect with the same input.
  Record whether graph extraction reaches the trait implementation and callback
  body before interpreting a pass. Adapter visibility across crates remains
  unverified.

For each pair, remove the sink marker and require the harness to report missing
coverage. A passing policy on an empty set of writers gives no assurance.
Compare the marked writer count with an independent fixture inventory. Record
cold and warm runs with identical inputs and report elapsed time, peak resident
memory and marker count separately.

The paired driver structure, coverage control and isolated advisory CI setup
could transfer to another df12 project. The editor's command, selection and
replay exceptions belong to Gauss. No second consumer has demonstrated reuse,
so a shared package is premature.

[trial]: https://github.com/leynos/gauss/issues/357
[graph]: https://github.com/leynos/gauss/issues/355
[vk]: https://github.com/leynos/vk/tree/ccd66d2b2c10473c0006e7db99337e1ecf0c34b1
[pin]: https://github.com/brownsys/paralegal/blob/4f8e7587eef0a22e20fc669bc5a182d10c7e38fc/rust-toolchain.toml
[dispatch]: https://github.com/leynos/gauss/issues/349
[ports]: https://github.com/leynos/gauss/issues/353
[builder]: https://github.com/brownsys/paralegal/blob/4f8e7587eef0a22e20fc669bc5a182d10c7e38fc/crates/cli/src/main.rs#L129-L137
[launcher]: https://github.com/brownsys/paralegal/blob/4f8e7587eef0a22e20fc669bc5a182d10c7e38fc/crates/cli/src/main.rs#L345-L377
