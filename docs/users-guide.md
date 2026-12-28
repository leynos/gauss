# Gauss User Guide

Gauss is a Scalable Vector Graphics (SVG) illustration tool built on GPUI (the
GPU-accelerated UI framework from Zed). This guide covers keyboard shortcuts
and interaction patterns.

## Keyboard Shortcuts

Gauss uses a context-aware keyboard shortcut system. Shortcuts are organized
into contexts based on the current editor mode.

### Global Shortcuts

These shortcuts work in any editor mode:

Table: Keyboard shortcuts (macOS vs Linux/Windows)

| Action         | macOS       | Linux/Windows |
| -------------- | ----------- | ------------- |
| Undo           | Cmd+Z       | Ctrl+Z        |
| Redo           | Cmd+Y       | Ctrl+Y        |
| Selection Undo | Cmd+Shift+Z | Ctrl+Shift+Z  |
| Selection Redo | Cmd+Shift+Y | Ctrl+Shift+Y  |
| Select All     | Cmd+A       | Ctrl+A        |
| Deselect All   | Cmd+Shift+A | Ctrl+Shift+A  |
| Pen Tool       | P           | P             |
| Select Tool    | V           | V             |

**Note:** Gauss uses Cmd+Shift+Z / Ctrl+Shift+Z for Selection Undo rather than
the standard macOS Redo shortcut. This supports the dual history stack design
where document and selection changes can be undone independently.

### Mode-Specific Shortcuts

Some shortcuts only work in specific modes:

#### Manipulate Mode (Select Tool Active)

| Action              | Shortcut            |
| ------------------- | ------------------- |
| Delete Selection    | Backspace or Delete |
| Insert Anchor       | I                   |
| Raise Selection     | Cmd/Ctrl+]          |
| Lower Selection     | Cmd/Ctrl+[          |
| Toggle Segment Kind | Tab                 |

### Window Controls

Gauss provides keyboard-accessible window controls following platform
conventions:

| Action            | macOS      | Linux/Windows |
| ----------------- | ---------- | ------------- |
| Close Window      | Cmd+Q      | Alt+F4        |
| Minimize          | Cmd+M      | Alt+F9        |
| Toggle Maximize   | -          | Alt+F10       |
| Toggle Fullscreen | Ctrl+Cmd+F | Alt+F11       |
| Window Menu       | -          | Alt+Space     |
| Move Window       | -          | Alt+F7        |
| Resize Window     | -          | Alt+F8        |

## Accessibility status

Gauss now publishes an accessibility tree that covers:

- window chrome controls (window menu, minimize, maximize/restore, fullscreen,
  close)
- drawing canvas
- mode/status summary
- document shape list

Accessibility updates are incremental. Unchanged renders do not emit new
updates; document or UI state changes emit targeted node updates.

Window chrome accessibility semantics are explicit and stable: the titlebar
uses a titlebar role, and each chrome control publishes a button role with a
descriptive label plus keyboard shortcut hint.

When a selected shape is still present in the document, that shape becomes the
accessibility focus target. If the selection is stale or missing, focus falls
back to the canvas node.

Assistive-technology click requests for the window chrome controls now route
through the same shell/window action handlers used by keyboard shortcuts and UI
controls. Unsupported accessibility requests are ignored without changing
editor state.

## Tool Modes

Gauss has two primary tool modes:

### Draw Mode (Pen Tool)

In draw mode, new shapes are created by clicking to place anchor points:

1. Click to place the first anchor
2. Continue clicking to add more anchors
3. Press Tab to toggle between Line and Bezier edge modes
4. Click near the first anchor to close the path (after at least three anchors
   have been placed)
5. Press Escape to finish an open path and switch to Manipulate mode

### Manipulate Mode (Select Tool)

In manipulate mode, existing shapes can be selected and edited:

1. Click on a shape to select it
2. Shift+click to add or remove from selection
3. Drag a selected shape (or selected shapes) to move them
4. Click on anchors or handles to select them for editing
5. Press Delete or Backspace to delete selected anchors
6. Press Escape to switch to Draw mode

Tool transitions (toolbar clicks, `P`, `V`, and `Escape`) are routed through
one deterministic mode-state machine. This keeps mode switching behaviour
consistent across keyboard and UI controls.

Manipulate pointer interactions are also routed through the SelectTool state
machine. In this phase, marquee and transform gestures are reserved and behave
as no-op placeholders until later roadmap milestones activate them.

Pointer target resolution in Manipulate mode is deterministic. When multiple
targets overlap within hit tolerance, Gauss resolves in this order: handle,
anchor, segment, then shape body (bounding-box fallback). The same ordering is
used for click-selection hit resolution and internal hover-target resolution.

Tab routing is context-dependent: in Draw mode it toggles edge mode through the
tool state machine, while in Manipulate mode it routes to segment-kind toggling
for the current selection.

## Selection

- **Click**: Select a single item (deselects others)
- **Shift+Click**: Toggle item in selection
- **Cmd+A / Ctrl+A**: Select all shapes
- **Cmd+Shift+A / Ctrl+Shift+A**: Deselect all

Selection can be undone and redone independently of document changes.

## Edge Modes

When drawing, the Tab key toggles between:

- **Line**: Creates straight line segments
- **Bezier (auto)**: Creates smooth curves with automatically calculated
  control handles using Catmull-Rom interpolation

## Viewport Navigation

- **Scroll**: Pan the canvas
- **Cmd+Scroll / Ctrl+Scroll**: Zoom around the cursor position

## Undo/Redo

Gauss maintains separate history stacks for:

- **Document changes** (Cmd+Z / Ctrl+Z, Cmd+Y / Ctrl+Y): Shape creation,
  movement, deletion, style changes
- **Selection changes** (Cmd+Shift+Z / Ctrl+Shift+Z, Cmd+Shift+Y /
  Ctrl+Shift+Y): What is currently selected

Tool mode switches and edge-mode toggles are editor-state changes and do not
create document undo entries. Manipulate-mode segment-kind toggles are document
edits and therefore produce document undo entries.

This allows selection changes to be undone without affecting the document, and
vice versa. For example, after selecting several shapes and then undoing the
selection, the shapes themselves remain unchanged.

Document history is now owned internally by the engine state. Shortcuts and
visible undo/redo behaviour are unchanged.

**Single undo step per gesture:** Each user gesture — whether a drag, a click
in draw mode, a style change, or a keyboard command — produces exactly one undo
step. For example, dragging a shape (even if multiple shapes are selected)
creates a single entry; pressing Undo once restores all shapes to their
pre-drag positions. During drag, preview movement does not create history
entries; history is updated only when the gesture commits.

**Grouped compound operations:** Some operations execute multiple internal
commands. Gauss groups these commands into one document-history entry, so one
Undo reverts the whole operation rather than partially reverting it. Grouped
entries are only committed when the operation closes successfully. Invalid
grouped-history boundaries are rejected atomically, so failed grouped undo/redo
interactions do not partially commit document changes or history entries.

**Historical undo behaviour:** Document undo uses historical undo — all
commands remain navigable even after branching. For example, if actions A, B
are performed, then B is undone, and C is performed, undoing C will redo B in
the historical sequence rather than discarding it. This means work is never
lost through undo/redo branching.

## SVG path import

Gauss reads one contour per path. Use an absolute `M` followed by explicit `L`,
`C` or `Z` commands. A sign can separate coordinates, as in `L10+5`. Commas and
ASCII whitespace may repeat. Empty path data remains valid. Relative commands,
omitted command letters and exponents remain unsupported.

Older imports could accept several moves or a leading line or close command and
produce inconsistent geometry. Split repeated moves into separate `<path>`
elements and supply a starting move before drawing or closing. Gauss exports a
single starting move for each non-empty path, so existing native path syntax
needs no conversion. Closing uses the latest segment kind, defaulting to a
line. Repeated closes remain valid.

## SVG file size

Open, native Save and web-ready export accept up to 8 mebibytes (8,388,608
bytes) of UTF-8 SVG, including markup, resources, whitespace, and metadata. A
larger file leaves the current drawing and its history intact. An oversized
native save leaves the destination untouched. Reduce the file size before
opening it, or simplify the drawing before saving again. Web-ready export omits
editor metadata and does not guarantee that the result will reopen in Gauss.

Open and native Save also check drawing complexity. The inclusive limits per
file are 524,288 XML nodes (including the document node), 131,072 drawable
paths, 4,096 shared definitions, 65,536 gradient stops, 1,048,576 anchors and
segments combined, and 4 mebibytes of opaque content. Opaque content includes
the metadata block, pattern and symbol bodies, and extra attributes. Nested
content counts for each retained copy.

An older drawing can exceed these limits even when its file size fits. The
error names the exhausted unit. Simplify the affected paths, reduce definitions
or metadata, or split the source drawing before opening it. The existing
drawing, selection, history and file path survive a failed open.

Save checks whether the complete native SVG can be imported before touching the
destination. This includes generated markup, escaping and any newline added to
the metadata block. A limit failure leaves the destination and last successful
save path unchanged. Cancelling the dialogue also preserves the previous save
status. Web-ready export applies the byte limit after stripping editor metadata
and skips the native import checks.

## SVG Resource Definitions

SVG import accepts negative coordinates and zero lengths. Negative stroke
widths and gradient radii, non-finite numbers, and gradient offsets outside 0
to 1 (0% to 100%) now fail import. Older versions could retain these values.
Correct the source values before opening such files. Gauss rejects values
outside these ranges without clipping. Missing stroke width defaults to one
document unit, radius to 0.5, offset to zero, and opacity to fully opaque.

Gauss now preserves shared SVG resource definitions in `<defs>` when opening
and saving files.

- **Supported resources**: linear gradients, radial gradients, patterns, and
  symbols.
- **Paint references**: paths that use `stroke="url(#...)"` or
  `fill="url(#...)"` are loaded and saved with those references intact.
- **Resource attribute fidelity**: pattern and symbol attributes (for example,
  `patternUnits`, `patternTransform`, and `preserveAspectRatio`) are preserved
  when opening and saving.
- **Paint-server opacity fidelity**: `stroke-opacity` and `fill-opacity` are
  preserved for `url(#...)` paints.
- **Validation**: if an SVG path references a missing resource ID, Gauss
  reports an open error and keeps the currently loaded document unchanged.
- **Save invariants**: if the current document contains dangling gradient or
  pattern references, save fails with an explicit error instead of silently
  exporting `none`.

In this phase, Gauss supports resource round-tripping and rendering, but does
not yet provide dedicated editing controls for gradients, patterns, or symbols.

## SVG Metadata Namespace

Gauss now writes a canonical metadata namespace declaration on saved SVG files:

- `xmlns:gauss="https://gauss.dev/ns/metadata/1"`

This prepares metadata round-tripping work while keeping rendered artwork
standard SVG.

- Gauss accepts SVG files that use this canonical `gauss` namespace.
- If an SVG binds `gauss` to a different Uniform Resource Identifier (URI),
  open fails with an explicit error.
- If Gauss metadata namespace content is present without canonical
  `xmlns:gauss` declaration, open fails with an explicit error.

## Metadata Round-Trip

Gauss preserves editor-only metadata through save and open cycles:

- **Shape identity**: each shape is assigned a stable `gauss:id` that survives
  round-tripping. This ensures that external tools referencing shapes by ID
  continue to work after editing in Gauss.
- **Shape names**: user-assigned names (`gauss:name`) are preserved.
- **Locked and hidden states**: `gauss:locked` and `gauss:hidden` flags are
  persisted on the SVG element and restored on open.
- **Forward compatibility**: unknown `gauss:*` attributes written by future
  versions of Gauss are preserved by the current version during round-trip.
- **`<metadata>` block preservation**: any content inside the SVG `<metadata>`
  element (including third-party metadata such as Dublin Core or RDF) is
  retained through save/open cycles. Save adds a trailing newline if absent.

This metadata does not affect how the SVG renders in other viewers — it is
stored in XML-namespaced attributes that conforming SVG renderers ignore.

## Web-ready SVG export

Gauss now supports a web-ready export mode that strips editor metadata for
publishing workflows.

- **Metadata stripping**: web-ready export removes `xmlns:gauss`, all
  `gauss:*` attributes, and preserved `<metadata>` payload content.
- **Rendering fidelity**: geometry (`d`), paint, opacity, and SVG resource
  references remain intact so that rendered output matches the authored artwork.
- **Plain-SVG import behaviour**: importing web-ready output restores shapes
  with default metadata (`name = None`, `locked = false`, `hidden = false`, and
  no opaque `gauss:*` attributes).

### Command surface

- **Save SVG** remains metadata-preserving for edit round-trips.
- **Export web-ready SVG** is the dedicated metadata-stripping command surface.
  The same behaviour is available programmatically via
  `gauss::svg::export::export_svg_with_resources_web_ready()` and
  `gauss::svg::export::export_svg_with_resources_web_ready_checked()`.

## Platform Differences

Gauss adapts to platform conventions:

- **macOS**: Uses Cmd as the primary modifier key
- **Linux/Windows**: Uses Ctrl as the primary modifier key

All shortcuts using the "secondary" modifier (shown as Cmd on macOS) will
automatically use Ctrl on other platforms.

### Build standard

To build Gauss from source, install the pinned Rust toolchain and the platform
prerequisites described in the
[developer's guide](developers-guide.md#the-build-standard). That guide
explains the development build defaults, Make inputs and the coverage and
release routes. See [ADR 0006](adrs/adr-0006-rust-build-standard.md) for the
decision rationale.

`RUST_FLAGS` is a Make-only input: recipes that use it compose its value into
`RUSTFLAGS`, and it is not exported to child processes. Command-line values
still reach recursive Make through `MAKEFLAGS`.

`NEXTEST_FLAGS` applies only to direct Nextest runs in `make test`,
`make test-ci` and `make test-quick`. It does not affect the availability
probe, the `cargo test` fallback or doctests.

## Rust library consumers

Rust library consumers should follow the
[Colour API migration guidance](developers-guide.md#colour-api-migration) when
updating source references. Recorded action identifiers remain unchanged.

### Localization

`Localizer::new()` loads only the `en-GB` source catalogue.
`Localizer::with_shipped_catalogs()` loads `en-GB` and every catalogue in the
shipped registry, and `Localizer::default()` is now equivalent to it. Call
`Localizer::new()` explicitly when source-only lookup is required.

Locale matching is exact after lowercasing: `fr-CA` has no catalogue of its own
and falls back to `en-GB` rather than borrowing `fr`. Use
`Catalog::shipped_tags()` to list the translated tags, and
`Catalog::for_locale()` to fetch a catalogue directly. The shipped tags and
their terminology are documented in the
[translator guide](translators-guide.md).
