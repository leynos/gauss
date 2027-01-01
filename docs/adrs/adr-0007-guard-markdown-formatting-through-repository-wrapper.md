# Architectural decision record (ADR) 007: Guard Markdown formatting through a repository wrapper

## Status

Accepted on 30 December 2026. `make fmt` and `make check-fmt` route
`mdtablefix` selection and in-place writes through `scripts/format_markdown.py`
and `scripts/format_markdown_write.py`, preserving the formatter's conflict
guard while excluding the byte-for-byte imported upstream migration guide.

## Date

2026-12-30.

## Context and problem statement

The rstest-bdd v0.6.1 adoption imports the upstream v0.6.0 migration guide
byte-for-byte into `docs/`. Its paragraph wrapping differs from this
repository's formatter on two lines, but the imported copy must not be
rewritten locally. `mdtablefix` 0.6.1 has no per-file ignore, and
`--git --include-untracked --list-files` cannot be combined with explicit
paths. Passing explicit paths also installs the formatter's unguarded conflict
policy (`ConflictGuard::unguarded()`), so a format run during a paused merge,
rebase, revert, or cherry-pick could rewrite conflicted Markdown. Make word
splitting also cannot preserve paths containing spaces or decode the formatter's
`\\`, `\n`, and `\r` path escaping.

ExecPlan decision D4
([issue-398 ExecPlan](../execplans/issue-398-adopt-rstest-bdd-v0-6-1-and-qualify-the-gpui-harness.md#decision-log))
records the wrapper chosen for the migration. A build-tooling decision that
adds a guarded Python write path needs a durable design record so future
maintainers can see why the Makefile does not call `mdtablefix` directly.

## Decision drivers

- Keep the imported upstream guide byte-for-byte identical without weakening
  formatting for the rest of the repository.
- Preserve `mdtablefix`'s selection, conflict refusal, and changed-file
  leave-alone behaviour when the wrapper writes in place.
- Keep the submission path safe against repository redirection variables,
  symlinks, outside-tree paths, and unbounded subprocesses.
- Keep the wrapper testable and the CI reachability route explicit.

## Options considered

- Use `mdtablefix --git` directly and accept the migration guide drift. This
  breaks the byte-for-byte requirement.
- List explicit paths from Make. `mdtablefix` cannot combine explicit paths
  with `--git`, and explicit paths install the unguarded conflict policy.
- Route selection and writes through a repository Python wrapper. This is the
  option taken. The wrapper reproduces the file checks the formatter applies
  under `--git`, and its tests pin the selection, guard, and write behaviour.

## Decision outcome

`make fmt` and `make check-fmt` invoke `MARKDOWN_FORMATTER`, which runs
`scripts/format_markdown.py` with `MDTABLEFIX` and one `--vendor` argument per
path in `UPSTREAM_BDD_GUIDES`. The wrapper asks
`mdtablefix --git --include-untracked --list-files` for the formatter's own
selection, decodes its path escaping, and drops the vendored guide.

For `--mode in-place`, the wrapper formats each selected path through the
formatter's print mode and passes the result to
`scripts/format_markdown_write.py`. The writer checks the governing Git
directory, with redirection variables removed, immediately before the atomic
replacement, and preserves the formatter's refusal of conflicted Markdown and
its leave-alone rule for a target changed after it was read. A save that lands
after the final check and before the replacement remains an unavoidable
compare-and-swap race in a portable Python writer. The temporary file is
discarded if the target changed. Forwarded rules are limited to the formatter's
formatting flags, and Git and formatter subprocesses have a deadline.

`make format-markdown-test` runs the wrapper's formatting, lint, and pytest
checks through `format-markdown-format`, `format-markdown-lint`, and
`format-markdown-pytest`. The `uv` route is classified in
`tests/build_standard/ci_reachability_make_python_routes.rs`.

## Consequences

- Changing `UPSTREAM_BDD_GUIDES` or the formatter flags requires updating the
  Makefile and the build-standard contracts together.
- The wrapper's write path duplicates a small part of `mdtablefix`'s guard.
  Its regression suite, including the paused-operation and post-temporary guard
  tests, must remain green when either script changes.
- Consumers of `make fmt` and `make check-fmt` keep the same commands; only
  the internal route through `MARKDOWN_FORMATTER` changes.
