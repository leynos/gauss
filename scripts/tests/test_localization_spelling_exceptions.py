"""Regression tests for the localization documentation's spelling exceptions.

`typos.local.toml` masks the quoted foreign-language values, deliberate
counterexamples and the fixed `with_shipped_catalogs()` API name with exact
Markdown-only patterns. These tests hold the same contract as
`test_spelling_exceptions.py`: each intended literal passes, while the same
token in English prose and an ordinary adjacent typo still fail.
"""

from __future__ import annotations

import re
import tomllib
from pathlib import Path

import pytest
from hypothesis import given, strategies as st
from spelling_exception_support import (
    REPOSITORY_ROOT,
    is_covered,
    load_overlay_patterns,
    run_gate,
    tracked_markdown_files,
)

#: Surrounding prose for the mask-boundary test. Backticks are excluded so a
#: generated delimiter cannot merge with the literal's own delimiters.
SURROUNDING_TEXT = st.text(
    alphabet=st.characters(blacklist_characters="`"), max_size=20
)

#: Exact quoted literals the localization documentation legitimately contains.
#: Each entry is the complete masked span, not a bare word or all code spans.
LOCALIZATION_LITERALS = (
    "`Minimise`",
    "`Maximise`",
    "`[MAXIMISED]`",
    "`catalog` (only in an American-English catalogue)",
    "formal `Sie`",
    "American `Center`",
    "`Align Center`",
    "`Aligner sur la grille`",
    "`Rata Tengah Vertikal`",
    "`Bézier (automatico)`",
    "`zonder titel`",
    "`Erro do shell do aplicativo`",
    "`Erro do shell do aplicativo: {error}`",
    "`Erro da interface da aplicação`",
    "`Erro da interface da aplicação: {error}`",
    "`Contur`",
    "`Manipulare`",
    "`with_shipped_catalogs()`",
)

#: Exact API code spans that legitimately carry the American `catalog` spelling.
#: Each name is written without its surrounding backticks.
API_NAMES = (
    "Catalog",
    "Catalog::default_en_gb",
    "Catalog::default_en_gb()",
    "Catalog::for_locale",
    "Catalog::for_locale(&Locale)",
    "Catalog::shipped_tags",
    "Catalog::shipped_tags()",
    "Localizer::with_shipped_catalogs",
    "Localizer::with_shipped_catalogs()",
    "with_shipped_catalogs()",
)

#: The tokens inside those literals, used to prove prose and typo checks stay on.
LOCALIZATION_TOKENS = (
    "Minimise",
    "Maximise",
    "MAXIMISED",
    "catalog",
    "Sie",
    "Center",
    "sur",
    "Vertikal",
    "automatico",
    "titel",
    "Erro",
    "Contur",
    "Manipulare",
    "catalogs",
)


@pytest.fixture(scope="module")
def markdown_patterns() -> list[re.Pattern[str]]:
    """Load the Markdown-only masks that exempt quoted localization literals."""
    return load_overlay_patterns("markdown_only")


@pytest.mark.parametrize("literal", LOCALIZATION_LITERALS)
def test_each_quoted_localization_literal_is_masked(
    markdown_patterns: list[re.Pattern[str]], literal: str
) -> None:
    """An intended quoted literal sits inside a Markdown-only mask."""
    assert is_covered(markdown_patterns, literal, 0, len(literal)), (
        f"no Markdown-only mask covers {literal!r}"
    )


#: Every span the localization masks must cover, labelled by its family.
MASKED_SPANS = (
    *((literal, "literal") for literal in LOCALIZATION_LITERALS),
    *((f"`{name}`", "API") for name in API_NAMES),
)


def _uncovered_spans(
    patterns: list[re.Pattern[str]], path: Path
) -> list[tuple[str, str]]:
    """Return the labelled spans in `path` that no Markdown mask covers."""
    text = path.read_text(encoding="utf-8")
    return [
        (span, family)
        for span, family in MASKED_SPANS
        for match in re.finditer(re.escape(span), text)
        if not is_covered(patterns, text, match.start(), match.end())
    ]


def test_every_current_masked_span_is_covered(
    markdown_patterns: list[re.Pattern[str]],
) -> None:
    """Each quoted literal and API span in tracked Markdown is masked."""
    uncovered = [
        f"{path.relative_to(REPOSITORY_ROOT)}: {family} {span}"
        for path in tracked_markdown_files()
        for span, family in _uncovered_spans(markdown_patterns, path)
    ]

    assert not uncovered, "spans outside a Markdown mask:\n" + "\n".join(uncovered)


@pytest.mark.parametrize("token", LOCALIZATION_TOKENS)
def test_an_unrelated_use_of_each_localization_token_is_not_masked(
    markdown_patterns: list[re.Pattern[str]], token: str
) -> None:
    """The same token in English prose stays visible to the gate."""
    line = f"English prose mentions {token} as an ordinary word."
    start = line.index(token)

    assert not is_covered(markdown_patterns, line, start, start + len(token)), (
        f"a Markdown mask hides the prose token {token!r}"
    )


@pytest.mark.parametrize("literal", LOCALIZATION_LITERALS)
def test_an_ordinary_typo_adjacent_to_each_literal_stays_visible(
    markdown_patterns: list[re.Pattern[str]], literal: str
) -> None:
    """A mask ends at the quoted literal and does not swallow its neighbour."""
    line = f"{literal} is teh recorded value."
    start = line.index("teh")

    assert not is_covered(markdown_patterns, line, start, start + 3), (
        f"the mask for {literal!r} also hides an adjacent typo"
    )


def test_the_generated_configuration_confines_masks_to_markdown(
    markdown_patterns: list[re.Pattern[str]],
) -> None:
    """Every mask is rendered under `[type.markdown]`, never globally."""
    generated = tomllib.loads(
        (REPOSITORY_ROOT / "typos.toml").read_text(encoding="utf-8")
    )
    masks = {pattern.pattern for pattern in markdown_patterns}

    assert masks <= set(generated["type"]["markdown"]["extend-ignore-re"]), (
        "the generated configuration lost a Markdown mask"
    )
    assert not masks & set(generated["default"]["extend-ignore-re"]), (
        "a Markdown mask leaked into the global ignore set"
    )


def test_the_gate_accepts_every_localization_literal(tmp_path: Path) -> None:
    """The real gate passes prose made only of the quoted literals."""
    result = run_gate(tmp_path, "\n\n".join(LOCALIZATION_LITERALS))

    assert result.returncode == 0, result.stdout + result.stderr


def test_the_gate_reports_every_localization_token_in_english_prose(
    tmp_path: Path,
) -> None:
    """The real gate still diagnoses each token outside its quoted literal."""
    prose = "\n\n".join(
        f"English prose mentions {token} as an ordinary word."
        for token in LOCALIZATION_TOKENS
    )
    result = run_gate(tmp_path, prose)
    output = result.stdout + result.stderr

    assert result.returncode == 2, output
    missing = [
        token
        for token in LOCALIZATION_TOKENS
        if not re.search(rf"\b{re.escape(token)}\b", output)
    ]
    assert not missing, f"the gate did not report {missing}: {output}"


def test_the_gate_reports_a_typo_adjacent_to_masked_literals(tmp_path: Path) -> None:
    """A typo beside a masked literal is still diagnosed."""
    prose = "\n\n".join(
        f"{literal} is teh recorded value." for literal in LOCALIZATION_LITERALS
    )
    result = run_gate(tmp_path, prose)
    output = result.stdout + result.stderr

    assert result.returncode == 2, output
    assert re.search(r"error: `teh` should be", output), output


@pytest.mark.parametrize("name", API_NAMES)
def test_each_exact_api_code_span_is_masked(
    markdown_patterns: list[re.Pattern[str]], name: str
) -> None:
    """An exact API spelling sits inside a Markdown-only mask."""
    span = f"`{name}`"

    assert is_covered(markdown_patterns, span, 0, len(span)), (
        f"no Markdown-only mask covers the API span `{name}`"
    )


@pytest.mark.parametrize("name", API_NAMES)
def test_text_appended_inside_an_api_code_span_is_not_masked(
    markdown_patterns: list[re.Pattern[str]], name: str
) -> None:
    """Extra text inside the backticks stays visible to the gate."""
    span = f"`{name} teh`"
    start = span.index("teh")

    assert not is_covered(markdown_patterns, span, start, start + 3), (
        f"the mask for `{name}` also hides appended text"
    )


@pytest.mark.parametrize("literal", LOCALIZATION_LITERALS)
@given(prefix=SURROUNDING_TEXT, suffix=SURROUNDING_TEXT)
def test_a_mask_covers_only_the_quoted_literal(
    markdown_patterns: list[re.Pattern[str]],
    literal: str,
    prefix: str,
    suffix: str,
) -> None:
    """A mask accepts the literal span and rejects spans that extend beyond it."""
    line = f"{prefix}{literal}{suffix}"
    start = len(prefix)
    end = start + len(literal)

    assert is_covered(markdown_patterns, line, start, end), (
        f"the mask should cover {literal!r} inside {line!r}"
    )
    if prefix:
        assert not is_covered(markdown_patterns, line, start - 1, end), (
            f"the mask for {literal!r} should not extend leftwards in {line!r}"
        )
    if suffix:
        assert not is_covered(markdown_patterns, line, start, end + 1), (
            f"the mask for {literal!r} should not extend rightwards in {line!r}"
        )


def test_the_gate_accepts_every_exact_api_code_span(tmp_path: Path) -> None:
    """The real gate passes prose made only of the exact API spans."""
    result = run_gate(tmp_path, "\n\n".join(f"`{name}`" for name in API_NAMES))

    assert result.returncode == 0, result.stdout + result.stderr


def test_the_gate_reports_appended_text_inside_an_api_code_span(
    tmp_path: Path,
) -> None:
    """The real gate diagnoses text appended inside an exact API span."""
    result = run_gate(tmp_path, "`Localizer::with_shipped_catalogs() teh`")
    output = result.stdout + result.stderr

    assert result.returncode == 2, output
    assert re.search(r"error: `teh` should be", output), output
