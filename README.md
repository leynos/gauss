# Gauss

[![Ask DeepWiki](https://deepwiki.com/badge.svg)](
https://deepwiki.com/leynos/gauss)

Gauss is a Rust vector editor built with GPUI. The current application supports
drawing and manipulating vector shapes, SVG import and export, document editing
with undo and redo, keyboard shortcuts, accessibility integration, and
localized interface text. The project is still under active development. Its
[roadmap](docs/roadmap.md) distinguishes available behaviour from planned work.
SVG support covers a subset of the format. See the
[user’s guide](docs/users-guide.md#svg-resource-definitions) for resource
handling and validation limits.

## Documentation

Start with the [documentation contents](docs/contents.md) for a maintained
index. The [user's guide](docs/users-guide.md) covers the application and its
editing tools. The [architecture design](docs/gauss-architecture-design.md) and
[developer's guide](docs/developers-guide.md)
describe the codebase and contributor workflow.

Other useful references include the
[feature parity plan](docs/gauss-feature-plan.md), [keyboard shortcuts](docs/gauss-keyboard-shortcuts.md),
and the
[accessibility proposal](docs/accesskit-based-accessibility-in-gpui.md).
Architectural decisions are indexed in
[the documentation contents](docs/contents.md#architecture-and-decisions).

## Requirements

- Rust toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml).
- The [packaging workflow](.github/workflows/build-and-package.yml) targets
  Linux, macOS, and Windows. Local builds require the native libraries used by
  GPUI. The [CI workflow](.github/workflows/ci.yml) lists Linux packages.
- On Linux, install Clang and the `mold` linker.

## Build and run

Run the editor from the repository root.

```sh
cargo run
```

The development profile disables debug information and incremental builds. For
debugging, use `CARGO_PROFILE_DEV_DEBUG=true CARGO_INCREMENTAL=1 cargo run`.
Dependencies retain their separate debug settings.

Run the combined checks with the following command.

```sh
make all
```

## Development quality gates

To format changes and run individual checks, use the following sequence.

```sh
make fmt
make check-fmt
make lint
make test
```

Markdown and documentation checks are available through `make markdownlint` and
`make nixie`. The [developer's guide](docs/developers-guide.md) explains the
gates, build configuration, test harnesses, and spelling policy.
