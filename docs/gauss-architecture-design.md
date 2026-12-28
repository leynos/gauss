# Gauss: Foundational Architecture & Guiding Principles

(Draft v0.1 — December 2025)

This document defines an architectural “spine” for **Gauss**, a Rust/GPUI SVG
illustration tool, designed to scale from the current proof-of-concept to
long‑term **Illustrator 10–era feature breadth**, while prioritizing:

- **Accessibility-first** (mobility & vision impaired)
- **Localizability**
- **Performance**
- **Pervasive scriptability** (RustPython + LLM control)
- **SVG feature completeness** + **web‑ready export**
- Cross‑platform targets: **Linux (Fedora/Ubuntu), FreeBSD, Windows, macOS**

It also codifies patterns already validated in the Phase 0 PoC: the GPUI mental
model (entities/views/elements), canvas drawing with `Canvas` + `PathBuilder`,
the model/controller/view split, and test strategy.
【111†using-gpui-and-gpui-component.md】

______________________________________________________________________

## 1. Scope, Audience, and Non‑Goals

### Scope

This is a *foundational* architecture document. It defines:

- Core subsystems and boundaries
- Data flow and invariants
- Extension points (tools, commands, exporters, UI panels)
- Cross‑cutting requirements (a11y, i18n, scripting, performance)
- Repository structure suggestions

### Audience

Engineers working on Gauss (core engine, rendering, UI, scripting), plus
product/UX for shared vocabulary.

### Non‑Goals (for this document)

- Precise delivery timelines
- Final UI design system / visual language
- Comprehensive feature roadmap (this architecture enables the roadmap)

______________________________________________________________________

## 2. Guiding Principles (Non‑Negotiable Invariants)

These principles are “architecture laws”. If a feature violates them, we
redesign the feature.

### 2.1 Everything is an Action (and therefore scriptable)

All user‑visible behaviour must be representable as an **Action → Command**
pipeline:

- **UI** invokes actions (buttons, menus, keyboard shortcuts, gestures)
- **Scripting** invokes the *same* actions (RustPython API)
- **LLM control** invokes the same actions (via the scripting surface)
- Actions produce **Commands** that mutate state and are undoable

> If there is no command, the feature doesn’t exist.

This is required for:

- automation/macros
- repeatability/testing
- accessibility parity (keyboard-only operation)
- long-term maintainability

### 2.2 Single Source of Truth: Document State in the Engine

The document (and editor state such as selection, tool mode, viewport) must
live in **engine state**, not in the view layer.

The view layer is a projection of state + a dispatcher of actions. This aligns
with the PoC’s model/controller/view split.
【111†using-gpui-and-gpui-component.md】

### 2.3 Deterministic Geometry and Rendering

Given the same document and viewport, Gauss must produce the same scene every
time, across platforms and runs.

- Stable ordering of nodes
- Stable IDs for document objects and a11y nodes
- Deterministic floating point strategy (see §8)

### 2.4 Accessibility is a first‑class API surface, not an afterthought

Accessibility is designed in from day one:

- Keyboard-only operation is always supported
- UI controls expose roles, labels, states, actions
- Canvas interactions have keyboard equivalents where feasible
- Accessibility tree uses **stable node IDs** (critical for immediate-mode
  toolkits) 【110†accesskit-based-accessibility-in-gpui.md】

Implementation note (2026-03): Phase 0 routes supported AccessKit action
requests for chrome button nodes through the same `Phase0Shell` window-action
handlers used by GPUI keyboard shortcuts and UI controls. Unsupported
node/action pairs fail closed with typed routing errors instead of mutating
state through a parallel accessibility-only path.

### 2.5 “SVG First” with reversible transforms

Gauss’s native format is currently SVG, and **SVG export is the only v1
deliverable**.

Architecture must ensure:

- Round-tripping (load → edit → save) keeps SVG semantics intact
- Non-SVG editor metadata is stored in a safe, namespaced way (see §10)
- Export pipeline can optionally strip editor metadata to produce web‑ready SVG

#### SVG source admission

`gauss_svg::svg::source` owns the inclusive 8 MiB (8,388,608 byte) limit. Both
`import_svg` and `import_svg_with_resources` check the encoded length before
XML validation through the latter entry point. The GPUI open adapter passes its
capability-relative file to `read_source`, which reads at most one extra byte
to distinguish an exact fit from a truncated prefix. Size precedes UTF-8
decoding. Read failures and invalid encodings remain distinct. Cancellation
never opens a file. Only a successful import replaces the editing session.

The source and output ceilings count encoded bytes independently of the memory
used by the XML tree, geometry, resources, or buffer capacity.

The largest repository icon measured 870 bytes. Synthetic drawings with a
metadata block, one gradient, and 1, 1,000, or 100,000 short paths measured
173, 42,131, and 4,200,131 bytes respectively. The default allows almost twice
the largest sample for longer coordinates and metadata. These samples measure
encoded size only.

Run `kani crates/gauss-svg/proofs/source.rs` to check the production scalar
decision over all target-sized lengths and limits. The proof assumes a reader
reports the shorter of the source length and the cap. Reader tests exercise
short reads, interruption, and error propagation separately.

#### SVG structure and retained content

Both import entry points use one `import::budget::Budget` for the validated
tree. `roxmltree` 0.21.2 checks `ParsingOptions::nodes_limit` on each append,
including the synthetic root in the count. The parser scans the source to
estimate initial node and attribute capacity before that check. Tokenization,
attribute decoding, XML storage and namespace checks precede model admission.
The limits bound retained units independently of allocation capacity.

The six golden SVG fixtures contain at most two paths, eight path items and 112
opaque bytes per file. The resource round-trip example in
`import_tests/resources.rs` adds a gradient with two stops and a pattern. These
are compatibility samples. The 100,000-path source workload motivates 131,072
shapes, four XML nodes per shape on average (524,288 total) and eight path
items per shape on average (1,048,576 total). A separate pool of 4,096
definitions allows a gradient and pattern pair for 2,048 styles. The
65,536-stop allowance permits sixteen stops per definition on average. These
are global, inclusive limits. The opaque allowance is half the source ceiling
(4 MiB), leaving room for markup in typical exports.

`resource_tags` charges gradients, patterns and symbols before insertion. The
paint reader charges each retained stop. `gauss_attrs` charges drawable shapes
with their unknown Gauss attributes and reserves the metadata body before
copying it. Pattern and symbol bodies and extra attributes are charged together
with their definition. Raw inner XML uses the original UTF-8 bytes. Extra
attributes use decoded local names and values. Recognized fields such as IDs,
shape names and symbol view boxes are covered by source admission, outside the
opaque count. Nested bodies count once per retained copy.

`Counts::reserve` stages checked sums for all five counters before assigning
any. Rejected reservations preserve the ledger. A failed import discards the
whole candidate. Both public import functions report
`SvgImportError::LimitExceeded(ImportUnit)`. Namespace validation exposes
`NamespacePolicyError::NodeLimitExceeded` for the native parser limit. Callers
with exhaustive matches must handle these new variants.

Run `kani crates/gauss-svg/proofs/budget.rs` to compare production reservations
with five independent wider-integer sums and check staged UTF-8 lengths. Run
`verus --crate-type lib crates/gauss-svg/proofs/budget_sequence.rs` to prove
prefix safety and preservation on rejection for every finite sequence of
five-component natural-number requests starting within bounds. The field
ordering in the Kani oracle corresponds to the Verus sequence by inspection.
Neither proof covers XML allocation, callback placement or file publication.
Importer properties and the failed-open scenario cover those integration
boundaries where observable.

#### Checked SVG publication

The geometry, definitions and metadata writers share `export_svg_inner`. All
checked export entry points validate paint references and pass one private
`fmt::Write` buffer to this renderer. Each append checks addition and calls the
source admission predicate before copying the UTF-8 chunk. A rejected append
aborts formatting and discards the private prefix. Unchecked string helpers
still use this renderer without admission.

Native Save passes the final bytes through `import_svg_with_resources` before
returning them to the file adapter. This extra parse allocates a temporary
model but keeps structural and numeric rules with the importer. Web-ready
export applies the same byte ceiling to the stripped document and skips
reimport. The adapter writes only a successful result and records the path only
on write success. File-system failures during the write can still leave a
partial file.

The checked functions retain their signatures. Callers must handle
`SvgExportError::OutputTooLarge` and `SvgExportError::Reopen`. The latter owns
the import diagnostic, so borrow or clone the error where older code relied on
`Copy`.

The Kani source harness compares one production append decision with a wider
sum for all machine-word inputs. An empty buffer starts at zero. If the buffer
contains exactly the preceding chunks, a successful append adds the full UTF-8
length of the next chunk. The checked sum is therefore the concatenated length
and remains within the limit. A refusal copies nothing and the renderer
abandons the prefix. This induction relies on the string append and error
propagation contracts. Generated chunk tests exercise both. The machine check
covers only the scalar step. Sequence verification remains open under
[issue #358](https://github.com/leynos/gauss/issues/358). File-system
publication is outside the arithmetic argument.

### 2.6 Platform abstraction at the edges

All platform-specific behaviour (dialogs, clipboard, filesystem integration,
accessibility adapters, printing later) must be isolated behind a small
“platform boundary”, so Gauss can expand to Windows and FreeBSD even if
GPUI/platform support evolves. 【111†using-gpui-and-gpui-component.md】

______________________________________________________________________

## 3. System Overview

At a high level, Gauss is a **document editor** with:

- A *core engine* that owns document state and editing semantics
- A *renderer* that turns document state into a GPU scene (GPUI Canvas)
- A *tool system* that maps input events to commands
- A *command system* for undo/redo + scripting + tests
- A *persistence layer* (SVG read/write + export options)
- A *scripting host* (RustPython) and a uniform automation API
- *Accessibility* (AccessKit) and *localization* as cross-cutting concerns

### 3.1 Component diagram (conceptual)

```text
+---------------------------+
|        Gauss UI           |
|  GPUI Views + Components  |
|  (toolbars/panels/canvas) |
+-------------+-------------+
              |
              | Actions (keyboard/mouse/menu)
              v
+-------------+-------------+
|     Action / Command Bus  |  <- single “control plane”
| (validation, routing, log)|
+------+------+------+------+
       |      |      |
       |      |      +---------------------+
       |      |                            |
       v      v                            v
+------+--+ +--+------+              +------+--------+
| Tools  | | History  |              | Scripting     |
| (FSMs) | | Undo/Redo|              | (RustPython)  |
+---+----+ +----+-----+              +------+--------+
    |           |                           |
    v           v                           |
+---+-----------+---------------------------+---+
|              Engine State (Core)              |
| Document + Selection + Viewport + Resources   |
+---+-------------------+-----------------------+
    |                   |
    v                   v
+---+---------+   +-----+-----------------+
| Renderer    |   | Persistence / Export  |
| (scene/cache|   | SVG load/save/export  |
|  GPUI draw) |   +-----------------------+
+---+---------+
    |
    v
+---+------------------+
| Accessibility (A11y) |
| AccessKit tree +     |
| action requests      |
+----------------------+
```

______________________________________________________________________

## 4. State, Data Flow, and the GPUI Model

The PoC identifies GPUI’s “three registers”: **Entities, Views, Elements**.
【111†using-gpui-and-gpui-component.md】

### 4.1 Recommended mapping

- **Entities**: editor state and shared services
  - `AppState` (open document(s), selection, viewport, active tool, preferences)
  - `CommandBus` / `History`
  - `KeymapService`, `LocalizationService`, `A11yService`, `ScriptingService`
- **Views**: declarative UI that renders toolbars/panels and wires actions
  - `ShellView` (successor to `Phase0Shell`)
  - panel views (Layers, Properties, Swatches, etc.)
- **Elements**: imperative/low-level rendering surfaces
  - `CanvasElement` for the artboard and overlays
  - specialized controls if GPUI Component widgets are insufficient

### 4.2 Context safety

GPUI uses `AsyncApp` / `AsyncWindowContext` for async work and becomes fallible
across `.await` points. This drives an architectural rule:

> Long-running tasks live outside the view and communicate results back via the
> command bus (or entity updates), never by holding window contexts.
> 【111†using-gpui-and-gpui-component.md】

______________________________________________________________________

## 5. Engine Core: Document Model & Editor State

### 5.1 Document identity and stable IDs

Everything interactive must have stable IDs:

- `DocumentId`
- `NodeId` (for objects in the document tree)
- `StyleId` / `PaintId` (gradients, patterns)
- `ResourceId` (symbols, images, defs)
- `A11yNodeId` (mapped deterministically from document + UI state)

Stable IDs are especially important for AccessKit updates in an immediate-mode
UI. 【110†accesskit-based-accessibility-in-gpui.md】

**Implementation suggestion:** use a generational ID map (`slotmap`,
`generational-arena`, or an internal generational index type). Store IDs as
opaque newtypes to prevent mixing.

**Implementation note (2026-01):** `ShapeId` now uses `slotmap` keys. The
document allocates IDs via a `SlotMap` registry and keeps them stable across
reorder and undo. AccessKit node IDs are derived using the key's `as_ffi`
representation and reconstructed via `from_ffi`, providing stable, reversible
mapping between document objects and a11y nodes. See ADR 0003
(`docs/adrs/adr-0003-slotmap-shapeid-accesskit-id-mapping.md`) for the decision
record.

### 5.2 Two kinds of state

#### Document state (saved)

This is what gets serialized (SVG + metadata). It includes:

- object tree (groups/layers/shapes/text)
- geometry (paths, rects, etc.)
- styles (fill/stroke/opacity)
- defs/resources (gradients, patterns, symbols, markers, filters)
- document metadata (viewBox, width/height units, etc.)

#### Editor state (not saved by default)

This drives interaction and UI:

- selection set(s), hover target
- active tool + tool-local state machine
- viewport transform (pan/zoom/rotate)
- snapping settings, guides visibility
- UI layout (dock state), if you choose to persist it (optional)

### 5.3 Structural model: “SVG semantics first, editor semantics layered on top”

Gauss should represent SVG-native concepts explicitly (so export is faithful),
but permit editor-only annotations.

Recommended internal structure:

- `Document`
  - `root: NodeId`
  - `nodes: NodeStore`
  - `resources: ResourceStore` (defs)
  - `styles: StyleStore`
  - `metadata: DocumentMetadata`

- `Node`
  - `kind: NodeKind` (Group, Path, Rect, Ellipse, Text, Image, SymbolInstance,
    etc.)
  - `transform: Affine2`
  - `style: StyleRef`
  - `children: Vec<NodeId>` for groups/layers
  - `name: Option<String>` (for layers/a11y/scripting)

This naturally maps to SVG: groups, shapes, and defs.

### 5.4 EngineState (implemented 2025-12)

The `EngineState` struct unifies all editor state into a single source of
truth, per guiding principle §2.2. It lives in
`crates/gauss-core/src/model/engine_state/mod.rs` and is GPUI-independent for
testability and scripting.

**Design decision:** EngineState consolidates document, selection, viewport,
tool mode, and resources into a single struct, rather than scattering them
across the view layer. This enables:

- **Testability**: Tests can construct EngineState without GPUI.
- **Scripting**: Scripts operate on a single state object.
- **Consistency**: All state queries go through one structure.

The struct contains:

```rust
pub struct EngineState {
    pub document: Document,
    pub selection: Selection,
    pub viewport: Viewport,
    pub tool_mode: ToolMode,
    pub edge_mode: EdgeMode,
    pub active_path: Option<ShapeId>,
    pub current_style: PaintStyle,
    pub resize_anchor: ResizeAnchor,
    pub resources: ResourceStore,
    pub styles: StyleStore,
    document_history: DocumentUndoHistory, // private; mutate via EngineState APIs
}
```

**Note on history stacks:** Document undo/redo history uses
`DocumentUndoHistory` in the model layer, backed by `undo_2`, and is now owned
by `EngineState`. This keeps document state and document history in one engine
boundary while preserving GPUI-independence. History depth is bounded by
`keep_last()` with a configurable limit (default 500). Selection history
remains in the view layer using `gpui_component::History` because it has
different ownership and lifecycle requirements. This split was driven by
[ADR-0002](adrs/adr-0002-undo-history-crate-selection.md) and the `undo_2`
spike. `document_history` stays private and is mutated via explicit
`EngineState` methods to keep the engine/view ownership boundary clear.

**Relationship to prepare_command():** The command system's `prepare_command()`
function takes `&EngineState` rather than individual state pieces, providing a
unified entry point for action dispatch.

### 5.5 Resource and style stores (implemented 2026-02)

Roadmap item 0.2.3 is implemented by introducing concrete `ResourceStore` and
`StyleStore` types, plus paint references in `PaintStyle`.

Reference: [`ADR-0004`](adrs/adr-0004-resource-style-store-and-paint-model.md)
records the architectural rationale and consequences for this change.

**Design decision:** model stroke and fill as `Paint` (none, solid colour,
gradient reference, pattern reference) rather than `Option<Rgba>`. This keeps
solid colour workflows simple while introducing a typed bridge to shared
resources.

- `ResourceStore` now owns gradients, patterns, and symbols using typed
  identifiers (`GradientId`, `PatternId`, `SymbolId`) and keeps SVG `id`
  indexes for deterministic `url(#...)` lookups and round-trip export.
- `StyleStore` now owns named styles with stable `StyleId` keys, unique naming
  behaviour, and optional default style tracking.
- `EngineState` now persists these stores in `resources` and `styles`, keeping
  document geometry and shared style data colocated for command preparation and
  future effect pipelines.

**SVG policy for resource references:** SVG import/export now round-trips
`<defs>` resources and `url(#...)` paint references.

- Export writes known gradients, patterns, and symbols into `<defs>`.
- Import resolves resource references into typed paint IDs.
- Pattern and symbol extra attributes are preserved for Phase 0.4 round-trip
  goals.
- Paint server opacity (`stroke-opacity` / `fill-opacity`) is preserved for
  `url(#...)` paints.
- Import fails fast when a path references a missing resource, preventing
  silent data corruption and preserving existing in-memory state when open
  fails.
- Save/export validates gradient and pattern references before writing files
  and reports an explicit error for dangling resource IDs.

This prepares the architecture for Phase 4 colour/effects features without
requiring a UI gradient editor in Phase 0.

#### 5.5.1 Resource, style, and SVG I/O class diagram

The following class diagram captures the implemented model and SVG I/O
relationships for `Document`, `ResourceStore`, `StyleStore`, and typed paint
references introduced by roadmap item 0.2.3.

<!-- markdownlint-disable-next-line MD013 -->
For screen readers: `Document` shapes use typed paint references,
`ResourceStore` and `StyleStore` hold typed IDs, and SVG import/export maps
those relationships.

```mermaid
classDiagram
    class Document {
        +iter_in_draw_order() Iterator~&Shape~
    }

    class ResourceStore {
        -SlotMap~GradientId, Gradient~ gradients
        -SlotMap~PatternId, PatternResource~ patterns
        -SlotMap~SymbolId, SymbolResource~ symbols
        -HashMap~String, GradientId~ gradient_svg_ids
        -HashMap~String, PatternId~ pattern_svg_ids
        -HashMap~String, SymbolId~ symbol_svg_ids
        +new() ResourceStore
        +is_empty() bool
        +gradient_count() usize
        +pattern_count() usize
        +symbol_count() usize
        +insert_gradient(gradient Gradient) GradientId
        +gradient(id GradientId) &Gradient
        +gradient_id_for_svg_id(svg_id &str) Option~GradientId~
        +remove_gradient(id GradientId) Option~Gradient~
        +gradients() Iterator~(GradientId, &Gradient)~
        +insert_pattern(pattern PatternResource) PatternId
        +pattern(id PatternId) &PatternResource
        +pattern_id_for_svg_id(svg_id &str) Option~PatternId~
        +remove_pattern(id PatternId) Option~PatternResource~
        +patterns() Iterator~(PatternId, &PatternResource)~
        +insert_symbol(symbol SymbolResource) SymbolId
        +symbol(id SymbolId) &SymbolResource
        +symbol_id_for_svg_id(svg_id &str) Option~SymbolId~
        +remove_symbol(id SymbolId) Option~SymbolResource~
        +symbols() Iterator~(SymbolId, &SymbolResource)~
    }

    class GradientId
    class PatternId
    class SymbolId

    class GradientStop {
        +f32 offset
        +Rgba colour
        +new(offset f32, colour Rgba) GradientStop
    }

    class LinearGradient {
        +Vec2 start
        +Vec2 end
        +Vec~GradientStop~ stops
        +new(start Vec2, end Vec2, stops Vec~GradientStop~) LinearGradient
    }

    class RadialGradient {
        +Vec2 centre
        +f32 radius
        +Option~Vec2~ focal
        +Vec~GradientStop~ stops
        +new(centre Vec2, radius f32, focal Option~Vec2~, stops Vec~GradientStop~) RadialGradient
    }

    class GradientKind {
        <<enum>>
        +Linear(LinearGradient)
        +Radial(RadialGradient)
    }

    class Gradient {
        +String svg_id
        +GradientKind kind
        +new(svg_id String, kind GradientKind) Gradient
    }

    class PatternResource {
        +String svg_id
        +Vec~(String, String)~ extra_attributes
        +String body
        +new(svg_id String, body String) PatternResource
        +new_with_attributes(svg_id String, body String, extra_attributes Vec~(String, String)~) PatternResource
    }

    class SymbolResource {
        +String svg_id
        +Option~String~ view_box
        +Vec~(String, String)~ extra_attributes
        +String body
        +new(svg_id String, view_box Option~String~, body String) SymbolResource
        +new_with_attributes(svg_id String, view_box Option~String~, body String, attrs Vec~(String, String)~) SymbolResource
    }

    class StyleStore {
        -SlotMap~StyleId, NamedStyle~ styles
        -HashMap~String, StyleId~ names
        -Option~StyleId~ default_style
        +new() StyleStore
        +is_empty() bool
        +style_count() usize
        +default_style() Option~StyleId~
        +set_default_style(id StyleId) bool
        +insert(style NamedStyle) StyleId
        +style(id StyleId) &NamedStyle
        +style_mut(id StyleId) &mut NamedStyle
        +style_id_for_name(name &str) Option~StyleId~
        +rename(id StyleId, requested_name &str) bool
        +remove(id StyleId) Option~NamedStyle~
        +iter() Iterator~(StyleId, &NamedStyle)~
    }

    class StyleId

    class NamedStyle {
        +String name
        +PaintStyle style
        +new(name String, style PaintStyle) NamedStyle
    }

    class Paint {
        <<enum>>
        +None
        +Solid(Rgba)
        +Gradient(id GradientId, opacity u8)
        +Pattern(id PatternId, opacity u8)
        +from_solid(colour Option~Rgba~) Paint
        +gradient(id GradientId) Paint
        +pattern(id PatternId) Paint
        +as_solid() Option~Rgba~
        +is_none() bool
        +opacity() u8
        +with_opacity(opacity u8) Paint
    }

    class PaintStyle {
        +Paint stroke
        +f32 stroke_width
        +Paint fill
        +new(stroke Option~Rgba~, stroke_width f32, fill Option~Rgba~) PaintStyle
        +new_with_paint(stroke Paint, stroke_width f32, fill Paint) PaintStyle
    }

    class Shape {
        +ShapeId id
        +i64 z
        +PaintStyle style
        +PathGeom path
    }

    class ImportedSvg {
        +Document document
        +ResourceStore resources
    }

    class SvgExportError {
        <<enum>>
        +OutputTooLarge
        +Reopen(SvgImportError)
        +MissingGradientReference(GradientId)
        +MissingPatternReference(PatternId)
    }

    class SvgImportError {
        <<enum>>
        +SourceTooLarge
        +LimitExceeded(ImportUnit)
        +MalformedSvg
        +MissingPathData
        +UnsupportedPathCommand(char)
        +InvalidPathData
        +InvalidColour
        +InvalidNumber
        +InvalidOpacity
        +ShapeIndexOverflow
        +MissingReferencedResource(String)
    }

    class svg_export_mod {
        +export_svg(doc &Document, canvas_size CanvasSize) String
        +export_svg_with_resources(doc &Document, resources &ResourceStore, canvas_size CanvasSize) String
        +export_svg_with_resources_checked(&Document, &ResourceStore, CanvasSize) Result~String, SvgExportError~
        +export_svg_with_resources_web_ready(doc &Document, resources &ResourceStore, canvas_size CanvasSize) String
        +export_svg_with_resources_web_ready_checked(&Document, &ResourceStore, CanvasSize) Result~String, SvgExportError~
    }

    class svg_import_mod {
        +import_svg(svg &str) Result~Document, SvgImportError~
        +import_svg_with_resources(svg &str) Result~ImportedSvg, SvgImportError~
    }

    Document --> Shape : contains
    Shape --> PaintStyle : uses
    PaintStyle --> Paint : uses
    Paint --> GradientId : may reference
    Paint --> PatternId : may reference

    ResourceStore o--> Gradient : manages
    ResourceStore o--> PatternResource : manages
    ResourceStore o--> SymbolResource : manages
    ResourceStore --> GradientId : keys
    ResourceStore --> PatternId : keys
    ResourceStore --> SymbolId : keys

    Gradient --> GradientKind : has
    GradientKind --> LinearGradient : Linear
    GradientKind --> RadialGradient : Radial
    LinearGradient --> GradientStop : uses
    RadialGradient --> GradientStop : uses

    StyleStore o--> NamedStyle : manages
    StyleStore --> StyleId : keys
    NamedStyle --> PaintStyle : owns

    ImportedSvg --> Document : contains
    ImportedSvg --> ResourceStore : contains

    svg_export_mod --> Document : reads
    svg_export_mod --> ResourceStore : reads
    svg_export_mod --> SvgExportError : returns

    svg_import_mod --> Document : builds
    svg_import_mod --> ImportedSvg : returns
    svg_import_mod --> SvgImportError : returns
```

*Figure 5.1: Class diagram for the Phase 0.2.3 resource and style store model,
including SVG import/export contracts and typed paint-resource relationships.*

______________________________________________________________________

## 6. Tool System (Controller Layer)

The PoC recommends **explicit enum-based state machines** for tools and keeping
controller logic independent from GPUI where possible.
【111†using-gpui-and-gpui-component.md】

### 6.1 Tools as state machines

Each tool is a deterministic FSM driven by input events:

- `SelectTool` (idle, dragging, marquee, transforming)
- `PenTool` (placing anchor, dragging handles, closing path)
- `ShapeTool` (drag-to-create, constrain modifier)
- `Pan/Zoom` (spacebar, trackpad, etc.)

Tool logic should operate on:

- model-space coordinates
- document + editor state
- a stable set of “tool modifiers” (shift/alt/ctrl, snap toggles)

### 6.2 Hit testing and snapping (shared services)

Hit testing must be deterministic and shared by:

- selection logic
- hover feedback
- accessibility “object navigation” (later)

Implement as a reusable service:

- `HitTestIndex` built from node bounding boxes (R-tree, BVH, or coarse grid)
- `SnapService` with strategies (grid, guides, anchors, object bounds)

Implementation status (roadmap `0.5.4`):

- shared deterministic hit testing now lives in
  `crates/gauss-core/src/model/hit_test/` via `HitTestIndex` with a
  `LinearScan` backend;
- `Phase0Shell` manipulate adapters now resolve both pointer-down selection and
  hover hit targets through the shared index service; and
- the index boundary remains explicit so `LinearScan` can be replaced by
  `R-tree`/`BVH` without changing adapter call sites.

### 6.3 Tool ↔ Command boundary

Tools do not directly mutate state. Instead, they emit `ToolCommand` outputs:

- “begin drag” may be tool-local and not a command
- “commit move/transform” emits a document command via
  `ToolCommand::ApplyDocumentCommand`
- multi-step tools can emit “preview” overlays (not persisted) and commit at end
- editor-state transitions (for example, mode changes) emit explicit
  `ToolCommand::Set*` variants

Implementation status (roadmap 0.5.1 to 0.5.3):

- `crates/gauss-core/src/model/tool.rs` now defines the Tool FSM contract via
  `Tool`, `ToolInputEvent`, `ToolCommand`, and `ToolTransition`.
- `ToolModeFsm` provides deterministic Draw/Manipulate transition behaviour and
  emits command outputs.
- `Phase0Shell` applies emitted `ToolCommand` values in one place via
  `handle_tool_input_event` and `apply_tool_commands`, keeping UI handlers free
  of direct tool-state mutation.
- `PenTool` draw-click transitions now live in
  `crates/gauss-core/src/model/tool.rs` as a dedicated FSM that implements
  `Tool`.
- Pen geometry operations used by draw-click transitions are extracted to
  `crates/gauss-core/src/model/pen_geometry.rs` so the behaviour is
  GPUI-independent and directly unit-testable.
- `Phase0Shell` remains an adapter: it snapshots click context into
  `PenToolClickInput`, executes `PenTool::transition`, and applies emitted
  `ToolCommand` outputs through `apply_tool_commands`.
- `SelectTool` now owns manipulate pointer transitions in
  `crates/gauss-core/src/model/select_tool/mod.rs` and emits `ToolCommand`
  values for selection updates, drag preview/restore, and drag commit.
- `Phase0Shell` manipulate pointer handlers now build `SelectTool` input
  snapshots and apply emitted commands centrally via `apply_tool_commands`.
- `SelectToolState` currently ships `Idle` and `Dragging` runtime paths, with
  `Marquee` and `Transforming` reserved as explicit no-op placeholders until
  later milestones activate those interactions.
- `0.5.4` completed shared hit testing via `HitTestIndex`; future optimization
  work is now implementation strategy replacement (`LinearScan` -> spatial
  index), not adapter/API extraction.

Design decisions:

- **Decision**: model Pen draw-click input as an immutable snapshot
  (`PenToolClickInput`) passed through `ToolInputEvent::PenCanvasClicked`.
- **Rationale**: this preserves deterministic command emission, keeps tool
  logic free of UI/runtime dependencies, and avoids direct state mutation by
  delegating all effects to explicit `ToolCommand` outputs.

- **Decision (2026-03-01)**: keep drag-preview changes reversible and defer
  document application until pointer-up by emitting `PreviewSelectDrag` and
  `RestoreSelectDragPreview` around an optional
  `ToolCommand::ApplyDocumentCommand`.
- **Rationale**: this keeps one-entry-per-gesture undo semantics while
  preserving immediate drag feedback and deterministic replay behaviour.

- **Decision (2026-03-05)**: implement shared hit testing behind
  `crates/gauss-core/src/model/hit_test/` with `HitTestIndex` and an explicit
  `LinearScan` backend, and route both selection pointer-down and hover queries
  through this shared index API.
- **Rationale**: this closes roadmap item `0.5.4` while preserving deterministic
  hit ordering and preparing a low-friction swap to `R-tree`/`BVH` indexing in
  later performance-focused milestones.

#### 6.5.1 SelectTool pointer gesture command sequence

Accessibility caption: this sequence shows manipulate pointer-down, move, and
up handling, including selection updates, drag preview application and restore,
optional drag commit command emission, and the final transition back to idle.

```mermaid
sequenceDiagram
  participant UI as Phase0Shell
  participant Tool as SelectTool FSM
  participant Cmd as ToolCommand Queue
  participant Doc as Document

  UI->>Tool: SelectPointerDown(input)
  Tool->>Tool: compute hit and new selection
  Tool->>Cmd: emit SetSelection / RecordSelectionChange
  Tool->>Cmd: emit SetSelectToolState(Dragging)
  Tool-->>UI: ToolTransition(commands)

  UI->>Tool: SelectPointerMove(input) [Dragging]
  Tool->>Cmd: emit PreviewSelectDrag{cursor_world}
  Cmd->>Doc: apply_select_drag_preview(...)
  Tool-->>UI: ToolTransition(preview commands)

  UI->>Tool: SelectPointerUp(input)
  Tool->>Tool: finish_drag_command() -> optional ApplyDocumentCommand
  Tool->>Cmd: emit RestoreSelectDragPreview
  Cmd->>Doc: restore_select_drag_preview(...)
  Tool->>Cmd: emit ApplyDocumentCommand(MoveShapes/MoveAnchor/MoveHandle)?
  Cmd->>Doc: apply_command(...)
  Tool->>Cmd: emit SetSelectToolState(Idle)
  Tool-->>UI: ToolTransition(commands)
```

*Figure 6.1: SelectTool pointer gesture command sequence across `Phase0Shell`,
`SelectTool` FSM, `ToolCommand` queue, and `Document`.*

______________________________________________________________________

## 7. Command System (Undo/Redo + Scripting)

Gauss should treat **Commands** as the unit of truth for edits, enabling:

- undo/redo
- script execution
- deterministic tests ("apply a sequence of commands")
- macro recording (later)

The PoC notes undo/redo uses GPUI Component `History` for grouping.
【111†using-gpui-and-gpui-component.md】

### 7.0 Action layer (implemented)

Actions represent user intent ("Delete Selection", "Undo") and form the public
API surface for all editor behaviour. They are the entry point for UI, scripts,
and tests. Actions are dispatched through a command system (§7.1) to produce
undoable state mutations.

**Design decision (2025-12):** Actions are implemented as an **enum with
methods** rather than a trait, for the following reasons:

- **Exhaustive matching**: All action variants can be matched at compile time,
  ensuring dispatch tables are complete.
- **Serialization**: Enums are trivially serializable, enabling future macro
  recording and playback.
- **Simplicity**: No type erasure or dynamic dispatch complexity.

The `Action` enum lives in `crates/gauss-core/src/model/action.rs` and is
GPUI-independent for testability. Each variant carries only the data needed to
describe the intent; actual execution is delegated to the command dispatch
layer.

Actions are categorized by `ActionKind`:

- **Document**: Mutates document state; produces undoable Commands.
- **Editor**: Mutates editor state (selection, viewport, tool).

This categorization enables the dispatcher to route actions appropriately.

### 7.1 Command design (implemented 2025-12)

Commands are concrete, undoable state changes that bridge user intent (Actions)
to atomic document mutations. Commands capture:

- **Pre-conditions**: Can the command execute? (e.g., is there a selection?)
- **Context**: What data is needed? (e.g., which shape IDs are selected?)
- **Inverse**: How to undo? (store sufficient data at apply time)
- **Name**: Human-readable description for undo/redo menu entries

**Design decision:** Commands are implemented as an **enum with data** rather
than a trait, for the following reasons:

- **Exhaustive matching**: All command variants can be matched at compile time,
  ensuring dispatch tables are complete.
- **Serialization**: Enums are trivially serializable, enabling future macro
  recording and playback.
- **Consistency**: Matches the Action enum design from task 0.1.1.
- **Simplicity**: No type erasure or dynamic dispatch complexity.

The `Command` enum lives in `crates/gauss-core/src/model/command/mod.rs` and is
GPUI-independent for testability. The relationship between Actions, Commands,
and DocOps (document operations) is:

For screen readers: The following diagram shows Actions flowing to Commands,
then to DocOps.

```text
Action (user intent)       e.g., DeleteSelection
   │
   ▼  prepare_command()
Command (undoable mutation) e.g., DeleteSelectionCommand { ids: [...] }
   │
   ▼  apply()
DocChange (one or more DocOps) e.g., RemoveShape { index, shape }
```

Terminology:

- **DocOp (document operation; plural DocOps)**: An atomic, invertible document
  mutation.
- **DocChange (plural DocChanges)**: An ordered batch of DocOps applied as a
  single unit.

DocOps are atomic, invertible document mutations defined in
`crates/gauss-core/src/model/ops.rs`. A `DocChange` batches multiple DocOps
into a single unit of application.

Commands sit above DocOps as user-intent operations and the unit of undo/redo.
Command implementations may either emit DocOps/DocChanges or mutate the
document directly for simple cases; both patterns are valid and coexist. The
undo stack records Commands and their inverses, not individual DocOps. Direct
mutations must still capture enough data to produce a correct inverse. See
[ADR 0001](adrs/adr-0001-command-docop-relationship.md) for the formal decision.

Rule of thumb:

- Prefer DocOps/DocChanges when a mutation is already expressed as a DocOp, or
  when multiple atomic edits need batching or reuse across Commands.
- Prefer direct document mutation when the change is simple, local to one
  Command, the inverse is trivial to capture, and expressing it as DocOps would
  add boilerplate without reuse.

DocOps may be applied directly for transient previews (for example, during drag
interactions) against a scratch document or preview layer. These previews must
never be recorded in history; the final commit is recorded as a Command, which
may apply a DocChange payload. This is a design decision; implementation
remains future work.

The command system provides:

- `prepare_command()` — bridges Actions to Commands, capturing context
- `Command::apply()` — executes mutation, returns `CommandInverse`
- `CommandInverse::apply()` — reverses the mutation for undo
- `UserError` — user-facing semantic errors (EmptySelection, ShapeNotFound)
- Diagnostic logging uses the `log` crate to surface command failures in
  release builds, and Phase 0 surfaces undo/redo failures in the status line,
  so users see history drift immediately.

Commands should be small and composable:

- `DeleteShapes` (implemented)
- `InsertNode`, `DeleteNode` (future)
- `SetTransform`, `SetStyle`, `SetPathData` (future)
- `ReparentNode`, `ReorderChildren` (future)
- `SetSelection` (editor-state command; separate history stack is plausible)

### 7.2 Key Context System (implemented 2025-12)

Key contexts determine which keyboard shortcuts are active based on the current
editor state. The system enables mode-specific shortcuts while maintaining a
central, GPUI-independent binding registry.

**Design decision:** Key contexts are implemented as an **enum with
`AsRef<str>` conversion** rather than raw strings, for the following reasons:

- **Exhaustive matching**: All context variants can be matched at compile time.
- **Type safety**: Prevents typos in context strings.
- **Testability**: Context logic testable without GPUI.
- **GPUI compatibility**: `AsRef<str>` provides string conversion for GPUI's
  key binding API.

The `KeyContext` enum lives in `crates/gauss-core/src/model/key_context.rs`
with variants:

- `Global` — Always active (Undo, Redo, Selection Undo/Redo, tool switching)
- `DrawMode` — Active when Pen tool is selected
- `ManipulateMode` — Active when Select tool is selected (Delete key)
- `TextEdit` — Reserved for future on-canvas text editing

**Dual History Stacks:** Gauss maintains separate undo/redo stacks for document
edits and selection changes:

- **Document history** (Ctrl+Z / Ctrl+Y): Edits to shapes, paths, styles, etc.
- **Selection history** (Ctrl+Shift+Z / Ctrl+Shift+Y): Changes to what is
  selected.

This design enables users to traverse selection states independently of
document edits. For example, after undoing a selection change, the user can
redo the selection without affecting document state. This deviates from the
macOS convention of Cmd+Shift+Z for Redo.

Context strings use the format `gauss-{name}` for namespacing (e.g.,
`"gauss-global"`, `"gauss-manipulate"`). Strings contain only letters, digits,
`_`, or `-` per GPUI requirements.

**Layered architecture:**

```text
Model Layer (GPUI-independent)
├── KeyContext enum           crates/gauss-core/src/model/key_context.rs
├── Keystroke type            crates/gauss-core/src/model/keystroke/mod.rs
└── ActionBinding registry    crates/gauss-core/src/model/keybinding.rs

UI Layer (GPUI-dependent)
├── GPUI Action bridge        src/ui/action_bridge.rs
├── GPUI keystroke formatter  src/ui/action_bridge/keystroke.rs
└── bind_keymap() refactor    src/ui/phase0_shell/mod.rs
```

The `Keystroke` type provides a platform-independent keystroke representation
with a `secondary` modifier flag (Cmd on macOS, Ctrl elsewhere). The
`ActionBinding` registry maps Actions to Keystrokes with context scoping.

The UI layer bridges model Actions to GPUI Action structs (e.g., `GpuiUndo`,
`GpuiSelectAll`) and registers keybindings via `register_action_bindings()`. It
also formats model keystrokes into GPUI keybinding strings via the
`keystroke_to_gpui_string` helper in `src/ui/action_bridge/keystroke.rs`.

#### 7.2.1 GPUI Key Context Limitation and Workaround

**Problem**: GPUI's `.key_context()` method *replaces* the previous context
rather than stacking multiple contexts. This means it is not possible to apply
both Global and mode-specific contexts to the same element simultaneously.

**Current Workaround**: The `action_bridge` module expands Global bindings to
all known contexts at registration time. When a binding specifies
`KeyContext::Global`, the `add_binding_for_contexts()` function duplicates it
across all context variants (DrawMode, ManipulateMode, etc.). The view layer
currently sets only `KeyContext::Global` as the GPUI context.

**Implementation Reference**: See `CollectedBindings::from_default_bindings()`
and `add_binding_for_contexts()` in `src/ui/action_bridge/mod.rs` for the
binding expansion logic.

**Architectural Risk**: Mode-specific bindings are not enforced by GPUI's
context isolation. The system relies on runtime mode checks within action
handlers rather than GPUI's context-based dispatch. Keybinding conflicts must
be managed manually.

**Future Considerations**: If GPUI adds context stacking support, explore
nested elements with different contexts for mode-specific shortcut scoping. The
current enum-based `KeyContext` design supports migration to proper context
stacking without API changes.

### 7.3 Grouping and "boring but essential" correctness

To avoid user-hostile undo behaviour:

- group multi-step interactions into a single undo step
- clear history appropriately when opening a new document (PoC pitfall)

#### 7.3.1 Single-entry-per-gesture audit (0.3.1)

All Phase 0 interactions already produce single undo entries by design. The
audit confirmed the following:

- Drag gestures use a preview + commit pattern through the tool-command
  boundary: preview updates are applied via `PreviewSelectDrag` and
  `RestoreSelectDragPreview` without recording, and pointer-up optionally emits
  one `ApplyDocumentCommand`.
- Each `apply_command()` call produces exactly one `history.record()` call.
- Entry count is now verified by parameterized unit tests, BDD scenarios,
  and GPUI integration tests.
- `DocumentUndoHistory::len()` exposes the realized entry count for test
  assertions.

#### 7.3.2 Command grouping API (0.3.2)

Roadmap item 0.3.2 adds an explicit transaction surface to
`DocumentUndoHistory`:

- `begin_group()` starts a grouping transaction.
- `record()` appends commands to the active group while it is open.
- `end_group()` commits the group as one realized undo entry.
- Empty groups are a no-op and do not create history entries.

Design decisions:

- Grouping boundaries are model-layer APIs, not GPUI-only helpers. This keeps
  grouping behaviour testable in unit and behavioural suites without UI
  dependencies.
- Boundary misuse returns deterministic `HistoryError` variants:
  `GroupAlreadyActive`, `NoActiveGroup`, `UndoWhileGroupActive`, and
  `RedoWhileGroupActive`.
- Replay failures return structured `HistoryError` variants
  (`UndoReplayFailed` / `RedoReplayFailed`) carrying both failing command name
  and reason, while retaining stable user-visible error messages.
- Grouped commands are not realized until `end_group()` succeeds; therefore
  `len()` remains unchanged while a group is active and increments by one on
  commit.

#### 7.3.2.1 UI surfacing of history errors

`handle_history_result()` in `src/ui/phase0_shell/draw/mod.rs` pattern-matches
on `Result<(), HistoryError>` and stores failures in
`Phase0Shell::last_history_error` (a `String`) and `last_history_error_typed`
(the full `HistoryError` enum).  Successful operations clear both fields.

These errors are surfaced to the user through the shell status bar:
`file_status_line()` in `src/ui/phase0_shell/view.rs` returns
`"History error: {error}"` whenever `last_history_error` is set.  History
errors take priority over all other file statuses (save/open errors); this
precedence is verified by `file_status_line_precedence` in
`src/ui/phase0_shell/view_tests.rs`.

The same path covers `apply_tool_commands()` in
`src/ui/phase0_shell/tool_commands.rs`, which records errors from tool-driven
`ApplyDocumentCommand` failures into `last_history_error`, and
`apply_command()` in `draw/mod.rs`, which clears the error on successful edits
to provide a recovery path after a prior failure.

The current approach has known limitations.  Because the status bar clears the
error on the next successful command, a persistent replay failure (e.g.
`UndoReplayFailed`) may be silently overwritten without the user taking any
recovery action.  There is no programmatic hook for callers outside
`Phase0Shell` to observe or react to history errors, and the typed
`last_history_error_typed` field is not yet used to drive distinct UI
affordances such as disabling undo/redo controls after a replay failure.

The preferred future direction is structured error propagation through the
command bus so that subscribers — scripting, tests, future panels — can react
to history drift.  On `UndoReplayFailed` or `RedoReplayFailed` the affected
history direction should be disabled in the toolbar and menu, accompanied by a
"clear history" action rather than silently leaving the stack in an
indeterminate state.  This aligns with §7.1's design decision to use typed
`HistoryError` variants instead of untyped strings, and prepares the
architecture for the macro-recording and scripting integrations described in
§13.

Validation coverage now includes:

- model tests for grouped undo/redo batch semantics and boundary errors,
- BDD scenarios for grouped happy and unhappy paths,
- GPUI tests that exercise grouped command application through `Phase0Shell`
  test helpers and verify one-step undo behaviour.

______________________________________________________________________

## 8. Geometry & Numerics

Illustration tools live and die on geometry correctness. Foundational choices:

### 8.1 Coordinate precision

- Use **f64** in the document model for precision and stable export
- Convert to **f32** only at the rendering boundary

### 8.2 Path representation

Prefer a representation that maps directly to SVG path commands:

- move/line/cubic/quadratic/close
- arcs are an SVG feature; decide whether to store arcs as arcs or normalize to
  cubic curves (tradeoff: fidelity vs simplicity)

### 8.3 Geometry kernel boundaries

Separate geometry operations from the document model:

- `gauss_geometry` (pure math):
  - bounding boxes, transforms
  - bezier evaluation and splitting
  - hit testing (distance-to-segment/curve)
  - path boolean ops / offset / stroke expansion (later)
  - flattening and simplification
  - tessellation helpers

This isolation keeps performance work and correctness work localized.

______________________________________________________________________

## 9. Rendering Architecture (GPUI Canvas + Caching)

The PoC uses `Canvas` + `PathBuilder` and recommends:

- viewport transform model→screen
- fill then stroke then selection overlays
- predictable anchor/handle markers

### 9.1 Render pipeline

Rendering should be a pure function of:

- document state
- editor overlays (selection, hover, guides)
- viewport state

Suggested stages:

1. **Scene extraction**: derive a “render list” from the document tree (visible
   nodes in paint order)
2. **Resource resolution**: resolve styles, gradients, patterns, markers, etc.
3. **Tessellation/cache**: cache expensive shape conversions, keyed by (node id
   - geometry hash + style hash)
4. **Draw**: emit GPUI draw ops (fill, stroke, overlays)

### 9.2 Incremental invalidation

Introduce “dirty flags”:

- per-node geometry dirty
- style dirty
- transform dirty
- resource dirty

The renderer uses these to avoid rebuilding paths every frame.

### 9.3 Separation of concerns

- The renderer owns caches, but not document truth.
- The engine triggers “invalidate” notifications to wake observers (GPUI
  `Context::notify`) when state changes.

______________________________________________________________________

## 10. Persistence & File Format Strategy

### 10.1 Canonical format: SVG (+ optional Gauss metadata)

The core action payload constructors own numeric admission. Path coordinates,
gradient endpoints, centres and focal points use `finite_scalar`, which also
normalizes signed zero for bitwise hashing. Size components, radial radii and
`StrokeWidth` reuse `non_negative_length`. SVG stroke attributes use
`StrokeWidth` directly. Gradient offsets and opacity use `UnitF32` after any
offset percentage conversion. The SVG adapter owns syntax, defaults, error
categories and rounding to byte alpha. It rejects invalid numbers without
clipping. These checks cover import and action construction. Raw model fields
can still be set directly by other callers.

Goal: **always produce valid SVG**.

Gauss-specific metadata should be stored in **namespaced attributes** or within
`<metadata>` to preserve compatibility with other tools. This mirrors how other
SVG-native editors extend SVG.

**Rules:**

- The visible artwork must remain standard SVG
- Gauss metadata must not change rendering in other viewers
- Provide an export mode that strips all Gauss metadata (“web-ready SVG”)

**Implemented SVG module ownership.**

`svg::export` keeps document traversal, SVG headers and export policy in
`export/mod.rs`. That module writes shared definitions through the private
`export::defs` child, validates resource references for the checked entry
points, and delegates each shape to the private `export::paint` child, which
appends path geometry, paint references and opacity to the output string. Gauss
shape attributes come from the private `export::shape_metadata` child when the
export mode requests them. The paint child returns no export error: checked
entry points validate references first, and unchecked serialization renders a
missing gradient or pattern reference as `none`.

`svg::import` keeps orchestration in `import/mod.rs`. Both public import
functions and the GPUI file adapter converge on `import_svg_with_resources`.
Its private `metadata::parse_validated` parses one XML document and checks
namespace policy. Resource and paint readers borrow nodes from that document.
Original child ranges preserve resource bodies and distinguish absent metadata
from an empty block. The ordered `drawable::paths` iterator excludes paths
under definitions, patterns and symbols. Geometry and Gauss attributes come
from the same surviving node. The standalone proof
`kani crates/gauss-svg/proofs/drawable.rs` checks four arbitrary descriptors
for order and identity, trusting XML parsing and ancestor classification.
Generated import tests exercise that boundary.

The importer resolves shape paint against previously collected resources.
`resource_tags/mod.rs` retains resource traversal and gradient, pattern and
symbol construction. Its private `resource_tags::paint` child interprets paint
attributes, gradient stops and numeric attribute values, resolves known
resource references and returns `SvgImportError` for invalid values or missing
referenced resources. The extraction changes private ownership, not the public
SVG entry points.

#### 10.1.1 Gauss metadata namespace policy

Gauss defines one canonical metadata namespace identity:

- Prefix: `gauss`
- URI: `https://gauss.dev/ns/metadata/1`
- SVG declaration:
  `xmlns:gauss="https://gauss.dev/ns/metadata/1"`

Namespace usage policy:

- Export writes the canonical `xmlns:gauss` declaration on the SVG root.
- Metadata may use `gauss:*` namespaced attributes and/or namespaced payload
  inside `<metadata>`.
- Import rejects SVG where `gauss` is bound to a non-canonical URI.
- Import rejects Gauss namespace usage when canonical `xmlns:gauss`
  declaration is missing.

This policy is documented in `docs/adrs/adr-0005-gauss-metadata-namespace.md`.

#### 10.1.2 SVG Path Parsing Architecture

Both import entry points reach the same private `path_data` module through
`parse_shape_from_tag`. Its scanner borrows the remaining path text. Every
successful step consumes an explicit command letter and zero, two or six
decimal operands. Each number passes through `finite_scalar`. Malformed or
unsupported syntax returns `InvalidPathData`. The scanner keeps no token vector
or numeric string buffer.

```mermaid
flowchart LR
    A[Path data] --> B[Consume command and operands]
    B --> C[Check predecessor]
    C --> D[Reserve retained items]
    D --> E[Update geometry]
    E -->|More input| B
    E -->|End| F[Return PathGeom]
    B -->|Invalid| G[Discard path]
    C -->|Invalid| G
    D -->|Refused| G
```

*Figure 10.1. A path is published only after the final command succeeds.*

The importer owns admission through the `parse_path_data_with` callback. The
document budget reserves one anchor for `M` and two items for `L` or `C` (an
anchor and a segment). Handles are inline anchor fields. Closure changes flags
and retains the last segment kind, defaulting to a line. No new item is charged
for `Z`. Every check precedes the first geometry write, including the outgoing
handle on the previous anchor. An error aborts the whole import.

A streaming `svgtypes` adapter would need a second grammar check because its
iterator expands implicit commands and accepts exponents. The local scanner
preserves explicit commands and converts decimal text directly to `f32`. The
parser remains private to SVG import. Expansion to other SVG shapes belongs to
roadmap 1.7.1.

The [#362 qualification](https://github.com/leynos/gauss/issues/362) compared
release builds on Linux x86-64. Each scanner decoded `M0 0`, repeated
`L10 5C1 2 3 4 5 6` pairs and a final `Z`. The harness consumed each decoded
command through `black_box`, excluding XML, geometry storage and build time.
Median throughput over five warm samples was as follows.

| Repetitions | Bytes     | Parses per sample | Local MiB/s | `svgtypes` 0.15.3 MiB/s |
| ----------- | --------- | ----------------- | ----------- | ----------------------- |
| 8           | 141       | 50,000            | 110.8       | 113.2                   |
| 65,536      | 1,114,117 | 8                 | 131.4       | 119.1                   |

Valgrind recorded zero additional heap allocations or bytes for five parses
over a zero-parse control at both sizes. Peak retained scanner state is one
cursor and one decoded command (16 and 28 bytes locally). The dependency uses a
32-byte iterator and yields a 56-byte segment before conversion. These sizes
exclude call frames and decimal conversion internals. Compiled symbol sizes
were 747 bytes for the local loop plus 745 for number parsing, and 1,029 bytes
for the alternative adapter plus 4,245 for its dependency's `next_impl`. These
measurements exclude shared helpers. Both adapters mapped relative commands and
truncated cubics to `InvalidPathData`. The alternative also accepted `M1.2.3`
and rejected `M0,,0`. The grammar differences decide the choice, given the
mixed timing results.

#### 10.1.3 Metadata payload round-trip

Gauss persists editor-only data as namespaced attributes on `<path>` elements
and preserves the `<metadata>` block verbatim through load/save cycles.

**Shape-level attributes** (emitted on each `<path>` element):

| Attribute      | Purpose                     | Format                                        |
| -------------- | --------------------------- | --------------------------------------------- |
| `gauss:id`     | Stable shape identity       | 16-digit lowercase hex of `KeyData::as_ffi()` |
| `gauss:name`   | User-assigned shape name    | UTF-8 string                                  |
| `gauss:locked` | Shape is locked for editing | `"true"` when set                             |
| `gauss:hidden` | Shape is hidden from view   | `"true"` when set                             |

Default-valued attributes are omitted: `gauss:name` is absent when no name is
set; `gauss:locked` and `gauss:hidden` are absent when `false`.

**`ShapeId` encoding**: the `ShapeId` (a slotmap `KeyData`) is encoded as the
zero-padded 16-character lowercase hexadecimal representation of its 64-bit
`as_ffi()` value. Decoding uses `KeyData::from_ffi()`. Null keys are never
emitted and rejected on import.

**Forward-compatible attribute preservation**: any `gauss:*` attribute not
recognized by the current version is stored as a `GaussAttribute` in
`Shape::gauss_metadata` and re-emitted on export. This allows future Gauss
versions to add new attributes without older versions dropping them.

**`<metadata>` block preservation**: the raw inner content of the first
`<metadata>` child of the SVG root is captured on import and stored in
`EngineState::gauss_metadata_block`. On export, when present, the content is
written inside a `<metadata>` element between `<defs>` and shape elements. This
preserves third-party metadata (Dublin Core, Inkscape, RDF) as well as future
Gauss document-level metadata.

**Implementation modules**:

- `crates/gauss-svg/src/svg/metadata.rs` — `shape_id_to_hex()`,
  `shape_id_from_hex()`.
- `crates/gauss-svg/src/svg/import/gauss_attrs.rs` — namespace-aware extraction
  via full `roxmltree` parse.
- `crates/gauss-svg/src/svg/export/mod.rs` — `write_metadata_block()` and
  `export_svg_with_metadata()`.
- `crates/gauss-svg/src/svg/export/shape_metadata.rs` —
  `write_shape_gauss_metadata()`.
- `crates/gauss-svg/src/svg/export/paint.rs` — private `write_shape_path()`
  serialization.
- `crates/gauss-svg/src/svg/import/resource_tags/paint.rs` — private paint,
  gradient-stop and numeric attribute parsing helpers.

#### 10.1.4 Web-ready export policy

Gauss now implements an explicit metadata-stripping export policy for
web-publishing workflows:

- `export_svg_with_resources_web_ready()` emits SVG without
  `xmlns:gauss`, without `gauss:*` shape attributes, and without persisted
  `<metadata>` payload blocks. The signature accepts a `CanvasSize` value that
  controls the exported root `width`, `height`, and `viewBox` sizing.
- `export_svg_with_resources_web_ready_checked()` applies the same metadata
  stripping while preserving existing missing-resource validation
  (`MissingGradientReference` and `MissingPatternReference`) and uses the same
  `CanvasSize` sizing semantics as unchecked web-ready export. Only the checked
  form enforces the emitted byte limit.
- Re-importing web-ready output treats the document as plain SVG and restores
  shape metadata to defaults (`name = None`, `locked = false`,
  `hidden = false`, opaque metadata empty).

### 10.2 When SVG becomes "not tenable"

If future features require concepts SVG cannot represent cleanly (e.g.,
advanced non-SVG effects stacks), the preferred approach is:

1. Keep SVG as the *interchange/export* format.
2. Store Gauss-native document as an open, documented format (e.g., a JSON/CBOR
   “GaussDoc” with an SVG projection), but **only if** round-tripping and
   fidelity cannot be preserved with SVG+metadata.

This is a decision to be captured in an ADR (see §17).

______________________________________________________________________

## 11. Accessibility Architecture (AccessKit)

AccessKit provides cross-platform adapters and requires an accessibility tree
with **stable node IDs**; immediate-mode toolkits must keep IDs stable across
frames.

### 11.1 A11y service as a first-class subsystem

Create an `A11yService` that:

- builds an AccessKit tree from current UI + document state
- pushes incremental updates
- maps AccessKit action requests back into Gauss Actions/Commands

Roadmap items `0.6.1` and `0.6.2` now implement the tree projection,
incremental update, and the stable chrome semantics of this contract in the
Phase 0 shell:

- `A11yService` snapshots `Phase0Shell` state into a deterministic AccessKit
  tree with root window, title bar chrome, status, canvas, and shape list nodes.
- The first synchronization emits a full `TreeUpdate` with tree metadata; later
  synchronizations emit incremental node deltas (insert/update/remove) and
  focus updates only when semantic accessibility state changes.
- Shape nodes derive IDs from `ShapeId::to_accesskit_node_id()`, while title
  bar and chrome nodes use reserved constants. ID collisions return typed
  service errors to keep failures explicit during development and testing.
- `src/ui/phase0_shell/accessibility.rs` now serves as the canonical source for
  chrome node semantics (stable IDs, labels, and shortcut hints), and tree
  construction consumes this metadata directly.
- Window chrome semantics now expose explicit AccessKit roles and labels:
  titlebar nodes use `Role::TitleBar`, while chrome control nodes use
  `Role::Button` with label, description, and keyboard shortcut metadata.
- Phase 0 now routes supported AccessKit chrome button requests through the
  existing `Phase0Shell` window-action handlers, keeping keyboard, UI, and
  accessibility activation on the same execution path.
- Unsupported or stale AccessKit node/action pairs fail closed with typed
  routing errors instead of mutating shell state or silently no-oping.

#### 11.1.1 Initial accessibility tree publication sequence

Accessibility caption: this sequence shows the first render cycle wiring where
`Phase0Shell` invokes `A11yService`, `TreeBuilder` projects shell and document
state into a snapshot with stable node IDs, and the AccessKit adapter publishes
the initial full tree before render completion.

```mermaid
sequenceDiagram
  participant GPUIWindow
  participant Phase0Shell
  participant A11yService
  participant TreeBuilder
  participant NodeIds
  participant DocumentState
  participant AccessKitAdapter

  GPUIWindow->>Phase0Shell: request_render_cycle()
  Phase0Shell->>A11yService: on_window_ready(shell_state, document_state)

  A11yService->>TreeBuilder: build_full_tree(shell_state, document_state)
  TreeBuilder->>Phase0Shell: get_shell_state()
  TreeBuilder->>DocumentState: list_shapes()
  loop for each ShapeId
    TreeBuilder->>NodeIds: shape_id_to_node_id(shape_id)
    NodeIds-->>TreeBuilder: node_id
  end
  TreeBuilder-->>A11yService: snapshot

  A11yService->>AccessKitAdapter: publish_initial_tree(snapshot)
  AccessKitAdapter-->>A11yService: ack
  A11yService-->>Phase0Shell: on_a11y_ready()
  Phase0Shell-->>GPUIWindow: render_complete()
```

#### 11.1.2 Incremental accessibility update sequence

Accessibility caption: this sequence shows update-time behaviour after user
interaction, including snapshot rebuild, diff computation, and conditional
publish where no-op diffs are skipped while non-no-op diffs are sent as
incremental updates.

```mermaid
sequenceDiagram
  participant GPUIWindow
  participant Phase0Shell
  participant A11yService
  participant TreeBuilder
  participant DiffEngine
  participant DocumentState
  participant AccessKitAdapter

  GPUIWindow->>Phase0Shell: user_interaction(event)
  Phase0Shell->>Phase0Shell: update_shell_and_document_state()
  Phase0Shell->>A11yService: on_state_changed(shell_state, document_state)

  A11yService->>TreeBuilder: build_full_tree(shell_state, document_state)
  TreeBuilder->>DocumentState: list_shapes()
  TreeBuilder-->>A11yService: new_snapshot

  A11yService->>DiffEngine: diff(old_snapshot, new_snapshot)
  DiffEngine-->>A11yService: diff
  A11yService->>DiffEngine: is_noop(diff)
  DiffEngine-->>A11yService: false_or_true

  alt diff is not noop
    A11yService->>AccessKitAdapter: publish_incremental_update(diff)
    AccessKitAdapter-->>A11yService: ack
    A11yService->>A11yService: old_snapshot = new_snapshot
  else diff is noop
    A11yService->>A11yService: keep_old_snapshot()
  end

  A11yService-->>Phase0Shell: on_a11y_update_complete()
  Phase0Shell-->>GPUIWindow: continue_render_cycle()
```

### 11.2 Accessibility coverage expectations

Minimum “day one”:

- full keyboard navigation for UI chrome
- all actions reachable via shortcuts or menu search
- canvas is focusable and described
- object-level navigation can start minimal (selection list, next/prev object),
  then expand

### 11.3 Text is a known risk

AccessKit adapters support single/multi-line text controls but **rich
text/hypertext** support is limited today.

Therefore:

- Phase 1 should avoid betting the architecture on a rich-text-heavy UI without
  a plan
- If Illustrator-style text editing is needed early, treat it as a dedicated
  subsystem with clear a11y acceptance criteria

______________________________________________________________________

## 12. Localization Architecture

Localizability must be designed in from day one:

- All user-visible strings are resource IDs (no inline UI strings)
- Shortcut names and command names are localizable
- Number/date formatting uses locale-aware formatting
- UI layout must tolerate string expansion (German, Finnish, etc.)

The current implementation is GPUI-independent and exposes `Catalog`,
`Localizer`, `Locale`, `MessageId`, and `I18nError` through `gauss::i18n`. The
facade re-exports `Catalog` and `Localizer`; `src/i18n/catalog/mod.rs`
re-exports `Localizer` from its private child module.

`Catalog` stores the messages for one locale and provides the default en-GB
translations. The private `src/i18n/catalog/localizer.rs` module owns the
locale-to-catalogue map, default locale, and lookup fallback. Keeping
single-locale storage and population apart from locale selection and fallback
keeps each focused module within the 400-line source-file budget.

Construction from a locale-to-catalogue map asserts that the default locale's
catalogue is present. Adding a catalogue only inserts or replaces the catalogue
for its locale. Lookup checks the requested locale before falling back to the
default. If neither has the message, it returns `I18nError::MessageNotFound`
with the effective locale.

Translated catalogues are compile-time Rust tables in
`src/i18n/catalog/locales/`, one module per locale. The private `SHIPPED`
registry in `src/i18n/catalog/locales/mod.rs` pairs each BCP 47 tag with its
table; `Catalog::shipped_tags` and `Catalog::for_locale` expose the registry,
and `Localizer::with_shipped_catalogs` builds a localizer containing the source
catalogue plus every translation. `Localizer::default` uses that constructor,
while `Localizer::new` remains the source-only constructor for callers that
need no translations.

Locale selection is exact after `Locale`'s lowercase normalization. There is no
region or script alias table: `fr-CA` falls back to `en-GB` rather than
borrowing `fr`. `en-US`, `es-419`, `es-ES`, `pt-BR`, `pt-PT`, `zh-Hans`, and
`zh-Hant` therefore remain distinct catalogues. The user interface does not yet
expose locale selection; `Phase0Shell` defaults to `en-GB`.

The translated catalogues are machine-drafted and await native-speaker review.
Their key and placeholder parity with the source is enforced by unit tests, not
by a build script. Voice, terminology, and the contribution workflow are
documented in the [localization style guide](localization-styleguide.md), the
[localization glossary](localization-glossary.md), and the
[translator guide](translators-guide.md).

______________________________________________________________________

## 13. Scriptability Architecture (RustPython + LLM control)

### 13.1 The scripting boundary

Expose a stable, documented scripting API that is *not* the same as internal
Rust structs.

**Design constraints:**

- scripts call Actions/Commands (not private internals)
- scripts can query document state via safe snapshots or read-only handles
- long operations run async and report progress

### 13.2 The “gauss” Python module (proposed)

Provide:

- `gauss.app` — open docs, active document, UI info
- `gauss.doc` — query and edit via commands
- `gauss.commands` — constructors for command objects
- `gauss.selection` — selection APIs
- `gauss.export` — export helpers (SVG, raster later)
- `gauss.events` — subscribe to document change events (optional)

### 13.3 LLM control

Treat LLM control as **a client of scripting**, not a special path. This keeps
the architecture simple and avoids parallel command systems.

______________________________________________________________________

## 14. UI Toolkit Strategy: GPUI Component vs Custom Controls

GPUI Component should be the default for standard UI: buttons, inputs, menus,
panels, etc.

However, an Illustrator-class tool will require **custom controls**, at least
for:

- bezier/anchor editors
- gradient editors (stops, ramps)
- colour pickers and sliders beyond stock components
- transform handles, measurement overlays
- path boolean UI affordances

### 14.1 Implementation stage: Widget Capability Audit

Early in Phase 1, do a focused audit:

1. List required UI controls for Phase 1–2 (toolbars, layers, properties,
   colour)
2. Map each to an existing GPUI Component widget or "needs custom"
3. Define a tiny internal widget library for missing pieces (consistent
   focus/keyboard/a11y)

**Best estimate:** GPUI Component will cover most *chrome*, but **custom
canvas-adjacent controls will be required early**, because path editing and
gradient editing are core illustration workflows.

#### Design Decision: Typed Audit Catalogue (2026-03-22)

**Status**: Implemented (roadmap item 0.8.1)

**Decision**: The Phase 1-2 control requirements are maintained as a typed Rust
inventory in `src/ui/widget_audit/` rather than as prose-only documentation.

**Rationale**: A typed inventory enables automated validation through unit
tests, BDD tests, and GPUI tests. This prevents the audit from drifting out of
sync with the roadmap and ensures completeness checks can be automated. Each
control entry captures phase, surface, user job, states, keyboard requirements,
accessibility requirements, action-command linkage, requirement sources, and
current shell evidence in a structured format.

**Implementation**: The `ControlInventory` struct in `src/ui/widget_audit/`
provides query methods for filtering controls by phase, surface, and evidence
status. Human-readable documentation is derived from the typed inventory and
published in `docs/widget-capability-audit.md`. Tests in
`tests/widget_audit_test.rs` and `tests/widget_capability_audit_bdd.rs`
validate inventory completeness and consistency.

**Alternatives Considered**: Prose-only documentation was rejected because it
cannot be validated automatically and is prone to drift. A runtime UI viewer
was rejected as unnecessary ceremony for a planning artefact.

**Validation**: Roadmap item 0.8.1 is complete when the inventory exists,
documentation is published, and all tests pass.

______________________________________________________________________

## 15. Platform & OS Integration Boundary

Create a small `platform` facade providing:

- file dialogs (open/save/export)
- clipboard (SVG, text)
- drag-and-drop
- filesystem paths and recent files
- accessibility adapter wiring (per OS)
- font enumeration and text shaping hooks (later)

The PoC already notes headless prompt differences and recommends thin adapters
for dialog behaviour.

______________________________________________________________________

## 16. Testing Strategy

The PoC recommends:

- behaviour-heavy tests at controller/model boundary
- a small set of `#[gpui::test]` integration tests for wiring/input

### 16.1 Test layers

- **Unit tests**: geometry, parsing/serialization, command invariants
- **BDD/controller tests**: tool state machines and command sequences
- **Golden tests**:
  - SVG read/write round-trip
  - web-ready export output normalization
- **GPUI integration tests**: ensure actions route correctly, focus order works

### 16.2 Accessibility regression tests (recommended)

- snapshot accessibility tree for key screens
- validate “all controls have names/roles”
- manual screen-reader smoke tests per platform (automate where possible)

______________________________________________________________________

## 17. Repository / crate structure

Gauss now uses a workspace that enforces the first crate boundary split:

```text
/crates
  gauss-core        # document, selection, viewport, commands, tools
  gauss-svg         # svg parse/serialize + gauss metadata
  gauss-test-macros # private proc-macro: scoped lint allowance for fixture expansion
  test_support      # workspace-private fixtures on gauss-core (excluded from default-members)
/src
  lib.rs            # re-exports gauss::model and gauss::svg from workspace crates
  ui                # GPUI app wiring, views, panels, keymaps
  main.rs           # desktop entrypoint for the gauss binary
/docs
  ARCHITECTURE.md   # this doc
  ADR/              # architectural decision records
  ACCESSIBILITY.md  # a11y support matrix
```

Enforce dependencies:

- `gauss-core` has no GPUI dependency
- `gauss-svg` and `gauss` both depend on `gauss-core`; `gauss` additionally
  depends on `gauss-svg` and GPUI-facing crates
- `test_support` depends on `gauss-core`, not on the app crate
- `gauss-test-macros` is `publish = false` and is consumed only as a
  dev-dependency of test targets; it has no runtime consumer and therefore no
  place in the shipped dependency graph

Nothing in this workspace is published to a registry. `gauss`, `gauss-core`,
`gauss-svg` and `gauss-test-macros` each set `publish = false`, and
`test_support` is built only for tests. Gauss is delivered as a desktop
application, so the crate boundaries above record internal composition and
build-time coupling; they are not a public API contract with external
consumers. Adding a crate therefore needs no SemVer or registry decision, but
it must still satisfy the dependency rules above.

Plain `cargo build` and `cargo test` do not select `test_support` as a
top-level workspace member because it is excluded from the workspace
`default-members` list. Cargo can still build `test_support` when it is a
dependency of selected packages. Use `cargo test --workspace` or
`cargo test -p test_support` to run that package explicitly.

Future extraction remains available if the codebase grows into it:

- `gauss-geometry` for heavier geometry kernels or boolean operations
- `gauss-render` for scene extraction and draw adapters
- `gauss-a11y` for reusable AccessKit integration
- `gauss-script` for RustPython hosting

______________________________________________________________________

## 18. Architectural Decision Records (ADRs)

Record decisions that affect long-term maintainability in `docs/adrs/`.

Initial ADR candidates:

1. **Doc model and ID strategy** (slotmap vs arena vs custom)
2. **Path arc strategy** (native arcs vs convert-to-cubic)
3. **SVG metadata strategy** (namespaced attrs vs metadata block vs sidecar)
4. **Command serialization format** (JSON/CBOR/none initially)
5. **Text engine choice** (when needed for Illustrator-style text)
6. **Boolean ops library choice** (when needed)

______________________________________________________________________

## 19. How this Architecture Supports the Roadmap

This architecture deliberately front-loads “foundational” capabilities that
unlock large swaths of Illustrator-era features:

- **Commands + tool FSMs** → all editing features, undo/redo, scripts,
  accessibility actions
- **Style/resource stores** → gradients, patterns, transparency, symbols,
  appearances
- **Geometry kernel isolation** → path editing, booleans, offsets, strokes,
  guides
- **Renderer cache + invalidation** → performance at scale, smooth interaction
- **SVG-first persistence** → reliable export and compatibility, web-ready
  workflows

______________________________________________________________________

## 20. Immediate Next Steps (Architecture Work Items)

These are concrete “architecture-first” tasks that should be implemented before
broad feature work accelerates:

1. **Action/Command registry** (typed actions, key contexts, command dispatch)
2. **Core EngineState** (document + selection + viewport + resources)
3. **History and grouping** (undo/redo, clear-on-open correctness)
4. **SVG load/save + metadata policy** (round-trip tests)
5. **Tool framework** (trait + FSM patterns; selection + pen start)
6. **A11yService skeleton** (stable IDs, UI chrome accessibility)
7. **i18n scaffolding** (string catalogue, localized command names)
8. **Widget capability audit** (GPUI Component vs custom controls plan)

Status update: roadmap items `0.5.1` through `0.5.4` implemented the tool
framework baseline: Tool trait boundary, PenTool extraction, SelectTool
extraction, and shared deterministic hit testing for selection/hover. Roadmap
items `0.6.1`, `0.6.2`, and `0.6.3` are now implemented in the Phase 0 shell,
including AccessKit chrome action routing through `Phase0Shell` with typed
fail-closed handling for unsupported node/action pairs.

______________________________________________________________________

## 21. Build and release pipeline

Gauss ships Debian packages and RPM packages for Linux, MSI installers for
Windows, and `.pkg` installers for macOS, all from one reusable pipeline. Three
workflows and two configuration files own it:

- `.github/workflows/release.yml` (“Release Binary”) runs on a `v*.*.*` tag
  push, or as a reusable workflow through `workflow_call`. It resolves the
  crate version and binary name once, fans out to one build per target, and
  attaches the collected artefacts to the draft GitHub release.
- `.github/workflows/build-and-package.yml` (“Build and Package”) is the
  per-platform job body, called once for each entry of the platform matrix.
- `.github/workflows/release-dry-run.yml` calls `release.yml` on pull requests
  with `dry-run: true`, so a pull request exercises the full build without
  publishing. It deliberately does not inherit secrets: a called workflow
  already receives `secrets.GITHUB_TOKEN`, and inheriting every secret would
  expose credentials such as `CS_ACCESS_TOKEN` to a pull-request run.
- `.github/release-staging.toml` maps each target key to the artefacts to
  stage, the staging directory template, and the checksum algorithm.
- `Cross.toml` and the per-target `docker/Dockerfile.*` images give cross-rs a
  build environment carrying the xkbcommon development packages GPUI links,
  which the cross-rs 0.2.5 base images do not provide. `xkbcommon` declares
  `#[link(name = "xkbcommon")]` and `#[link(name = "xkbcommon-x11")]`, and
  `x11rb` links `libxcb` because gpui enables `allow-unsafe-code` without
  `dl-libxcb`. Installing `libxkbcommon-dev` and `libxkbcommon-x11-dev` is
  therefore sufficient: `libxkbcommon-x11-dev` depends on both `libxcb1-dev` and
  `libxcb-xkb-dev`, which is where the `libxcb` headers arrive from.
  `libxcb-xinput-dev` is not needed, because `x11rb`'s `xinput` feature only
  enables protocol definitions. Both packages come from the repositories the
  base images already configure, which is why neither Dockerfile rewrites
  `/etc/apt/sources.list`. The aarch64 image still registers arm64 as a foreign
  architecture, because the image's native architecture is amd64.

  Two further gaps only surface once the build gets past dependency
  installation, so they were found by building the workspace rather than by
  reading the images. First, `.cargo/config.toml` pins `linker = "clang"` for
  `x86_64-unknown-linux-gnu`, and the images ship neither `clang` nor `mold`.
  Cross exports a linker for the *target* triple only, so build scripts, which
  compile for the container's native x86_64 triple, kept resolving `clang` and
  failed before any project crate was reached. Each Dockerfile therefore sets
  `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=gcc`. The override is scoped to
  the build images: host builds keep the `clang` the Cargo configuration
  selects, and the release path links with the platform linker as ADR 0006
  requires. The images have no `mold` either, which is harmless because the
  release action exports `RUSTFLAGS`, and a set `RUSTFLAGS` shadows the
  configuration's `rustflags` table.

  Second, the images' Xenial `libxcb1` is 1.11.1, which predates
  `xcb_send_request_with_fds64`; `x11rb`'s `xcb_ffi` backend references that
  symbol, so the final link of the `gauss` binary failed with an undefined
  reference even though every crate had compiled. `libxcb1-dev` pins
  `libxcb1 (= 1.11.1-1ubuntu1)` exactly, so the pair has to move together. The
  images install the Bionic 1.13 pair from `ports.ubuntu.com` directly, which
  declares only `libc6 (>= 2.17)` and so installs cleanly on the image's glibc
  2.23. Bionic is used for these two packages alone; the rest of the sysroot
  stays as the base image built it, because replacing `libc6` would
  desynchronize the compiler's sysroot.

  Because that fetch bypasses apt's signature checking, the images download
  over HTTPS and verify each file against a pinned SHA-256 before installing
  it. A plain HTTP fetch would let a network attacker substitute the package
  that ends up inside the release binary. The digests are the ones Ubuntu's
  signed `bionic-updates` index publishes for version `1.13-2~ubuntu18.04`, so
  the pinned values are corroborated against the distribution's own metadata
  rather than only against this repository.

The Linux packager derives no dependencies of its own: with no `deb-depends` or
`rpm-depends` supplied, the generated DEB and RPM metadata declares an empty
dependency list, and a clean system then installs a binary that cannot start.
`build-and-package.yml` therefore passes the SONAME-owning packages for both
families. The release binary links `libxcb.so.1`, `libxcb-xkb.so.1`,
`libxkbcommon.so.0`, `libxkbcommon-x11.so.0` and `libz.so.1`. Debian splits XCB
per extension, so `libxcb-xkb1` carries the XKB SONAME; Fedora and EL9 keep it
inside the single `libxcb` package, and both provide `libz.so.1` from `zlib`.
Those package names are the ones each family actually ships, checked against
the distributions' package indexes rather than inferred by analogy between the
two naming schemes.

Release modes are never hard-coded per workflow. The `determine-release-modes`
action normalizes the triggering event into `should_publish`, `dry-run`, and
`should-upload-workflow-artifacts`: a tag push publishes, a pull request does
not, and an explicit `dry-run` input overrides both. The `release` job is
guarded on `should_publish`, so a dry run builds the artefacts and discards
them. `ensure-cargo-version` receives `check-tag: ${{ fromJSON(...) }}`, so the
tag is compared with the manifest version only when the run is allowed to
publish.

The action's `publish` and `dry-run` inputs are fed from this workflow's
`inputs` context. That forwarding is what makes the overrides real: a reusable
workflow inherits the caller's event context, so a caller that sets
`dry-run: true` from a tag push still presents a `push` event, which the helper
would read as an instruction to publish. Pairing `inputs` with the event keeps
the declared inputs in control.

Forwarding alone does not cover `publish`, because the pinned helper checks
`dry-run` first and then returns `true` for any `push` event *before* it reads
its own `publish` input. A caller that sets `publish: false` from a tag push is
therefore told to publish, and a caller that merely omits the input gets the
declared `false` default, which has the same effect.
`scripts/release_publish_intent.py` closes that gap. It narrows the action's
verdict using the workflow's `inputs` context, which GitHub populates only when
the workflow was invoked through `workflow_call`: an empty `publish` means a
direct run, so the event-derived verdict stands and a direct tag push still
publishes; a populated value is the caller's instruction and is authoritative.
The resolver runs after the action and can only turn publishing *off*, so it
never enables a release the action declined and a dry run stays a dry run
whatever a caller asks for.

The resolver keys on the `inputs` context rather than on `GITHUB_EVENT_NAME`. A
called workflow reports the caller's event name, and the runner reserves that
variable: a step-level `env:` assignment does not shadow it, which was verified
on a scratch workflow and rules out the event as a discriminator.

Because the pinned helper models only `push`, `pull_request`, and
`workflow_call`, a caller that runs on any other event makes it raise. The
`workflow_dispatch` case is reachable without this workflow declaring that
trigger, since a manually started caller can invoke it through `workflow_call`.
The metadata job therefore checks the inherited event before calling the action
and fails with a message naming the restriction, rather than surfacing an
opaque traceback. Only `push` and `pull_request` callers are supported; the
declared `publish` and `dry-run` inputs are the supported way to override a
tag-push caller's behaviour.

`wix-extension-version` defaults to empty on both workflows, which asks
`windows-package` to match the installed WiX CLI's major version. A pinned
default cannot do that: the action installs whatever `dotnet tool` resolves, so
a literal `6` failed against CLI `7.0.1`. The metadata job reads the value from
`inputs` rather than the caller's event JSON for the same reason as the release
modes above.

Every workflow uses the same `leynos/shared-actions` commit. The branch first
pinned `df81280`, main then moved the whole estate to `81374b6`, and the branch
adopted main's pin rather than holding a stale revision: `df81280` is an
ancestor of `81374b6`, and every action these workflows call exists at the
newer pin with the inputs they pass. The release workflows are outside the
build standard's suite-provisioning rules: a release stays on the platform
linker by design ([ADR 0006](adrs/adr-0006-rust-build-standard.md)), and its
build steps assign `RUSTFLAGS` themselves. Two contracts bound them. The CI
half of the standard in `tests/build_standard/ci_steps.rs` enumerates only
`ci.yml` and `coverage-main.yml`, so it never reads a release workflow. The
reachability contract in `tests/build_standard/ci_reachability_workflows.rs`
does sweep every file in `.github/workflows`, so it grants the three release
and packaging workflows an exemption keyed to their exact paths. The exemption
is not a blanket skip: `exempt_release_workflow` still requires every job to
declare a provable literal runner and rejects any step that reaches a test
suite, so a release workflow that starts testing fails the contract. A new or
renamed workflow inherits nothing and is inspected in full.

### 21.1 Build job flow

For screen readers: the following flowchart follows one call of the
build-and-package workflow, which selects a single platform job from
`inputs.platform` and then runs that platform's build, packaging, and
conditional workflow-artefact upload.

The workflow declares one job per platform, and each names its runner
literally. The build standard's reachability contract proves which operating
system every job executes on, and it accepts only a literal label or an exact
`${{ matrix.<field> }}`. A runner supplied through `workflow_call` is
unprovable by construction, so there is no `runner` input: a job-level `if`
selects the job from `inputs.platform` and the others skip. The macOS job keeps
one matrix row per architecture because the two need different hosts —
`macos-15` is Apple silicon, and `macos-15-intel` is the only image that builds
x86_64 natively — and each row runs only for the target the caller asked for.

```mermaid
flowchart TD
  Start([Start build-and-package call])
  Pick{inputs.platform}

  Start --> Pick

  Pick -- linux --> LCheckout[Checkout repository]
  LCheckout --> LGenMan[Generate man page with pandoc if available]
  LGenMan --> LDeps[Install Linux system dependencies]
  LDeps --> LBuild["rust_build_release<br/>target=inputs.target"]
  LBuild --> LPackages["linux_packages<br/>formats=deb,rpm"]
  LPackages --> LPrune[Prune linux packaging metadata]
  LPrune --> LUpload{"should_upload_workflow_artifacts"}
  LUpload -- yes --> LUploadStep[Upload linux artifacts]
  LUpload -- no --> End([End call])

  Pick -- windows --> WCheckout[Checkout repository]
  WCheckout --> WUv[Install uv]
  WUv --> WBuild["rust_build_release<br/>target=inputs.target"]
  WBuild --> WStage["stage_release_artefacts<br/>using release_staging_toml"]
  WStage --> WCapture["Capture staged paths<br/>binary_path<br/>man_path<br/>license_path"]
  WCapture --> WPkg["windows_package<br/>build MSI"]
  WPkg --> WUpload{"should_upload_workflow_artifacts"}
  WUpload -- yes --> WUploadStep["Upload windows artifacts<br/>staged dir + MSI"]
  WUpload -- no --> End

  Pick -- macos --> MRow{inputs.target<br/>== matrix.target}
  MRow -- yes --> MCheckout[Checkout repository]
  MCheckout --> MUv[Install uv]
  MUv --> MBuild["rust_build_release<br/>target=inputs.target"]
  MBuild --> MStage["stage_release_artefacts<br/>using release_staging_toml"]
  MStage --> MCapture[Capture staged paths]
  MCapture --> MPkg["macos_package<br/>build PKG"]
  MPkg --> MRename[Rename PKG with arch suffix]
  MRename --> MUpload{"should_upload_workflow_artifacts"}
  MUpload -- yes --> MUploadStep["Upload macOS artifacts<br/>staged dir + PKG"]
  MUpload -- no --> End
  MRow -- no --> End

  LUploadStep --> End
  WUploadStep --> End
  MUploadStep --> End
```

*Figure 21.1: The build-and-package workflow, showing how `inputs.platform`
selects one of three literal-runner jobs. The Linux job installs the system
development packages, packages with `linux-packages`, and prunes the
intermediate metadata that packaging leaves in `dist`. The Windows and macOS
jobs stage artefacts from `release-staging.toml` first, because the installer
actions take the staged binary, manual page, and licence paths as inputs. Every
job ends at the workflow-artefact upload gate, which a dry run closes.*

The manual page is genuinely optional on both paths, and each path expresses
that differently. The staging configuration marks the page optional while the
binary and the licence file are required, and the man-page step publishes the
generated path as an output that is empty when `pandoc` is absent.
`linux-packages` rejects a `man-paths` entry that does not exist, so
`man-paths` is fed from that output rather than a fixed path: a missing
`pandoc` yields a warning and a package without a manual page, not a failed
build.

`rust_build_release` runs with `skip-man-page-discovery: 'true'`. The action
otherwise requires a page under `target/generated-man/...` or a build-script
output directory, and this repository has neither a `build.rs` nor a
`clap_mangen` generator. Packaging reads the `pandoc` output in `dist` instead,
so the action's own discovery would fail the build looking for a page that
never exists.

### 21.2 Trigger-to-release sequence

Accessibility caption: this sequence shows both ways the pipeline starts — a
tag push or a `workflow_call` into the release workflow, and a pull-request dry
run that reaches the same workflow with `dry-run: true` — and then the metadata
resolution, the three platform builds running in parallel, and the conditional
release job that creates a draft release and attaches the downloaded artefacts
only when `should_publish` is true.

```mermaid
sequenceDiagram
  actor Dev as Developer
  participant GH as GitHub
  participant ReleaseWF as release_yml
  participant BuildPkg as build_and_package_yml
  participant Shared as shared_actions
  participant Rel as GitHubRelease
  participant Art as WorkflowArtifacts

  Dev->>GH: Push tag vX.Y.Z or open PR

  alt Tag push or workflow_call
    GH->>ReleaseWF: Trigger Release Binary workflow
    ReleaseWF->>Shared: determine_release_modes
    Shared-->>ReleaseWF: should_publish, dry_run, should_upload_workflow_artifacts
    ReleaseWF->>Shared: ensure_cargo_version
    Shared-->>ReleaseWF: crate version
    ReleaseWF->>Shared: export_cargo_metadata
    Shared-->>ReleaseWF: bin_name

    par Linux matrix
      ReleaseWF->>BuildPkg: Call build_and_package_yml platform=linux
      BuildPkg->>Shared: rust_build_release + linux_packages
      opt Upload linux artifacts
        BuildPkg->>Art: upload-artifact dist
      end
    and Windows matrix
      ReleaseWF->>BuildPkg: Call build_and_package_yml platform=windows
      BuildPkg->>Shared: rust_build_release
      BuildPkg->>Shared: stage_release_artefacts
      BuildPkg->>Shared: windows_package
      opt Upload windows artifacts
        BuildPkg->>Art: upload-artifact staged dir + msi
      end
    and macOS matrix
      ReleaseWF->>BuildPkg: Call build_and_package_yml platform=macos
      BuildPkg->>Shared: rust_build_release
      BuildPkg->>Shared: stage_release_artefacts
      BuildPkg->>Shared: macos_package
      opt Upload macOS artifacts
        BuildPkg->>Art: upload-artifact staged dir + pkg
      end
    end

    alt should_publish == true and dry_run == false
      ReleaseWF->>Rel: Ensure draft release for tag
      ReleaseWF->>Art: download-artifact repo_name-*
      ReleaseWF->>Shared: upload_release_assets(dist)
      Shared-->>Rel: Attach assets to release
    else dry_run or publish disabled
      Note over ReleaseWF: Release job skipped
    end

  else PR dry run
    GH->>ReleaseWF: Trigger via release_dry_run_yml with dry_run=true
    ReleaseWF->>Shared: determine_release_modes (dry_run)
    Shared-->>ReleaseWF: should_publish=false
    ReleaseWF->>BuildPkg: Execute build jobs only
    Note over Rel,Art: No release or artifact upload
  end
```

*Figure 21.2: Trigger-to-release sequence across the release workflow, the
build-and-package workflow, and the shared actions they call. The three
platform builds share no ordering; the release job waits on all of them and
then attaches every artefact whose name matches `<repo_name>-*`.*

The release job creates the draft release with
`gh release create --draft --verify-tag` when one does not already exist, so a
re-run of a failed upload reuses the same release instead of failing on a
duplicate tag. `upload-release-assets` reports a failure through its
`upload-error` output rather than by exit status, and a final step turns that
output into a failed job.

______________________________________________________________________

### Appendix A: Terminology

- **Action**: an intent (e.g., “Delete Selection”)
- **Command**: a concrete, undoable state change
- **Tool**: an input-driven FSM that emits commands
- **Document**: saved artwork state
- **Editor state**: selection/viewport/tool/UI state
- **Web-ready SVG**: export mode that strips editor metadata, optimizes output
