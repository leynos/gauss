# Architectural decision record (ADR) 0007: Move selection history into the editor core

## Status

Proposed.

## Date

2026-12-27.

## Context and problem statement

[ADR 0002](adr-0002-undo-history-crate-selection.md) chose `undo_2` for
document history and left selection history with the graphical shell.
[Phase 0.9](https://github.com/leynos/gauss/issues/348) requires the same
deletion, selection and tool behaviour without a window. A headless caller
cannot complete a selection undo while the shell owns its history.

## Decision outcome / proposed direction

Amend only the selection ownership decision in ADR 0002. Keep the existing
`undo_2` document history, grouping and historical branching unchanged. Give
`EngineState` an independent pair of selection stacks. Each entry holds the
selections before and after a change. Ignore identical selections, keep the
existing limit of 1,000 undo entries on push and preserve pending redo entries
when recording a new selection. Selection replay moves an entry between stacks
and resets the select tool without editing the drawing.

Core dispatch records selection changes after successful edits. The core also
applies tool output in order so that a drag preview can be restored before the
final command enters document history. Opening a document resets both
histories. The shell still handles focus, hover, painting and error display.

## Outstanding decisions

Review the ownership amendment in
[issue #351](https://github.com/leynos/gauss/issues/351). Acceptance of this
proposal leaves the document history decision intact.
