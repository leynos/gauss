# Gauss localization style guide

This guide defines the house style for Gauss user-facing text and explains how
that style carries into every translation. It applies to the Phase 0 shell
surfaces that read messages through `gauss::i18n`: window chrome, the tool
rail, mode and file status, style controls, document titles, and accessibility
labels. It does not cover documentation prose, which follows the
[documentation style guide](documentation-style-guide.md), or developer-facing
diagnostics such as `I18nError` display strings, which are not catalogue
entries.

The per-locale terminology and register decisions live in the
[localization glossary](localization-glossary.md). The catalogue layout, locale
registry, fallback rules, placeholder mechanics, and contribution workflow live
in the [translator guide](translators-guide.md). This document owns voice,
tone, usage, and writing mechanics only.

Voice is the product's constant character; tone varies with context.
Translators keep the voice fixed and adapt the tone to the target culture's
conventions.[^1]

## Voice

Gauss speaks clearly, calmly, and respectfully. Messages describe what happened
or what a control does. They do not blame the user, dramatize failure, joke, or
adopt marketing language.

In practice this means:

- Labels name the action or object in the shortest accurate form the surface
  allows.
- Status and error templates state the condition first and retain the relevant
  error text or path.
- Messages never add a remedy, warning, guarantee, or explanation that the
  source catalogue does not contain.
- Messages never take on a personality, use exclamations, or rely on
  culturally specific metaphors.

This voice is invariant. A translation that reads as bossy, jokey, apologetic,
or ceremonial has changed the product, not just the language.

## Tone by content type

Tone shifts with context while the voice stays fixed. Table 1 lists the content
families in the source catalogue and the representative keys that define each
family.

Table 1: Content families and representative source keys

| Content family        | Representative keys                                                                 | Expected shape                                          |
| --------------------- | ----------------------------------------------------------------------------------- | ------------------------------------------------------- |
| Tool and edge modes   | `tool_mode.draw`, `tool_mode.manipulate`, `edge_mode.line`, `edge_mode.bezier_auto` | One or two words; no terminal punctuation               |
| Mode status templates | `tool.status.mode_with_edge`, `tool.status.mode`                                    | Short `label: value` template with placeholders         |
| Window chrome actions | `chrome.file.new`, `chrome.file.open`, `chrome.file.save`, `chrome.edit.undo`       | Verb or noun label, title case in en-GB                 |
| Chrome descriptions   | `chrome.titlebar.recent`                                                            | Short noun phrase in sentence case                      |
| Tool tooltips         | `tool.tooltip.select`, `tool.tooltip.draw_path`, `tool.tooltip.draw_circle`         | Action phrase, title case in en-GB                      |
| Status bar labels     | `status.zoom_in`, `status.zoom_area`, `status.snap_grid`                            | Compact parallel labels                                 |
| File status results   | `status.saved`, `status.opened`, `status.save_failed`, `status.open_failed`         | Result statement with a retained error or path          |
| File status errors    | `status.history_error`, `status.shell_error`                                        | Condition, then the retained error text                 |
| Constrained status    | `status.maximized`, `status.zoom_ratio_1_1`, `status.plain_text`                    | Fixed marker, ratio, or short format label              |
| Style controls        | `style.stroke`, `style.fill`, `style.stroke_loading`, `style.fill_loading`          | Paint term, optionally followed by a loading state      |
| Document title        | `doc.untitled`                                                                      | Lowercase en-GB placeholder name; locale casing applies |
| Accessibility labels  | `a11y.canvas`, `a11y.shape_list`, `a11y.shape_item`, `a11y.window_title`            | Noun phrase naming the widget; never an instruction     |

The consuming modules are the evidence for each family: tool and edge labels
are resolved in `src/ui/phase0_shell/i18n_helpers.rs`, chrome labels in
`src/ui/phase0_shell/chrome.rs`, tooltips in
`src/ui/phase0_shell/tool_rail.rs`, status text in
`src/ui/phase0_shell/view.rs` and `src/ui/phase0_shell/chrome_panels.rs`, style
labels in `src/ui/phase0_shell/style_controls.rs`, and accessibility labels in
`src/ui/phase0_shell/a11y_service/tree_builder.rs`.

### Labels and tooltips

Labels name a command, tool, mode, or control. Keep them as short as the target
language allows and do not add a full stop. Title case in the source reflects
English UI convention; translators apply the target language's casing rules
rather than reproducing English capitalization. A label and its tooltip may use
different grammar: `tool.tooltip.select` names an action, while
`tool_mode.draw` names a mode.

### Status and error templates

Each template states a result or condition and retains the supplied value:

- `status.saved` and `status.opened` report a completed operation and the path.
- `status.save_failed` and `status.open_failed` report a failed operation and
  the error text.
- `status.history_error` reports an undo-history failure.
- `status.shell_error` reports a failure in the Phase 0 application shell. It
  is not an operating-system command shell; see the glossary for the
  localizability note.

Translate the pattern for the family, not each message in isolation. Keep
`{path}` and `{error}` exactly as written; the renderer substitutes them with a
plain string replacement in `src/ui/phase0_shell/view.rs`.

### Constrained status values

`status.maximized` is the marker `[MAX]` preceded by one space, a six-character
value in total. `status.zoom_ratio_1_1` is `1:1`. Both values occupy fixed
slots beside other status text and are treated as invariant markers until a
layout change is tested. `status.plain_text` is a short format label and does
translate.

### Accessibility labels

Accessibility labels are read by assistive technology, so they must remain
complete noun phrases that name the widget. Do not shorten them into command
labels, do not add instructions, and do not translate `a11y.window_title`. The
`{index}` placeholder in `a11y.shape_item` identifies an unnamed shape and must
survive unchanged.

## Formality and register

The base register is professional plain language. Prefer direct instructions,
short sentences, and vocabulary that a developer or designer already knows.
Avoid slang, jokes, idioms, and needlessly ceremonial phrasing.

Register does not translate literally. Each locale expresses professional
distance with its own conventions: formal or informal address, imperative or
infinitive instructions, honorifics, and gender strategies. The
[localization glossary](localization-glossary.md) records the choice for each
shipped locale. The rules are:

- Use one address form consistently throughout a catalogue.
- Prefer the register used by established software in that locale, using the
  Microsoft localization style guides as the reference corpus.[^2]
- Avoid gendering the reader or a third party. Where the language forces
  grammatical gender, use its accepted generic or neutral convention and never
  assume the user's gender.
- Honorific systems follow the same rule: use the standard polite register of
  technical documentation without humble or exalted forms.

## Usage rules

Do:

- Preserve the distinctions that the message families encode. `Draw` selects a
  mode; `Draw Path` names a tool. `Align Centre` positions horizontally
  (`align.centre`); `Align Middle` positions vertically (`align.middle`).
- Keep repeated patterns parallel. All `status.*_failed` messages use the same
  result-then-error shape in a given locale.
- Keep the message family's punctuation and length conventions. Status labels
  stay compact; accessibility labels stay complete.
- Follow the [glossary](localization-glossary.md) for product names, technical
  terminology, and the per-locale mappings.

Do not:

- Do not translate message keys, placeholder names, or the braces around them.
- Do not translate the product name `Gauss`, the ratio `1:1`, or the status
  marker `[MAX]`.
- Do not rename a control, add an affected file, or invent a consequence that
  the source does not state.
- Do not add humour, idioms, gender assumptions, or culturally specific
  metaphors.
- Do not replace a paint term such as `Stroke` or `Fill` with a near-synonym
  that blurs the distinction between outline and interior.

## Grammar and mechanics across locales

- **Word order and agreement.** Placeholders move with the target language's
  syntax. A placeholder is never locked to its English position, but its name
  and braces are literal.
- **Sentence shape.** The source favours short statements. Keep that structure;
  do not merge a condition and an error into one long period.
- **Text expansion.** Translations may run longer than the source; German
  commonly expands by about a third.[^3] Toolbars and status slots are the
  least tolerant surfaces, so prefer the compact form there.
- **Punctuation.** Apply the target locale's rules for quotation marks,
  spacing, and terminal punctuation, except inside placeholders, the `1:1`
  ratio, and the `[MAX]` marker. French uses a space before a colon; CJK
  locales use full-width punctuation.
- **Numbers, dates, and units.** The current catalogue contains no dates or
  units, and `1:1` is invariant. Number formatting is not yet implemented; do
  not introduce localized digits into fixed markers without a rendering test.
- **Capitalization.** Follow the target language's rules rather than mirroring
  English title case. Keep `Gauss` and placeholder names exactly as written in
  every script.
- **Plurals and grammatical number.** The shipped messages carry no counts, and
  the keyed catalogue has no plural engine. See the
  [translator guide](translators-guide.md#6-plural-forms) before proposing a
  count-bearing message.
- **Scripts and transliteration.** Write loan words in the script the locale's
  technical writing conventionally uses. Never transliterate identifiers,
  placeholders, or the product name.

## Locale integrity

- Treat `Catalog::default_en_gb()` in
  [`src/i18n/catalog/mod.rs`](../src/i18n/catalog/mod.rs) as the source
  catalogue. Preserve every message key and every placeholder.
- Preserve meaningful BCP 47 variants. Do not collapse `en-US` into `en-GB`,
  `es-419` into `es-ES`, `pt-BR` into `pt-PT`, or `zh-Hans` into `zh-Hant`.
  Regional and script variants exist because their vocabulary, orthography, or
  register genuinely differ.
- For right-to-left locales, follow the direction policy in the
  [translator guide](translators-guide.md#8-right-to-left-locales). Do not add
  invisible direction marks to catalogue values to compensate for a layout
  problem.
- Do not translate locale tags or message keys.

## Machine-readable output

The catalogue supplies human-readable labels only. The machine-readable
boundary is:

- AccessKit roles, node identifiers, and actions, which are constructed in
  `src/ui/phase0_shell/a11y_service/tree_builder.rs` and never read from the
  catalogue. Only the label text translates.
- Message keys, which are stable lookup identifiers and are never translated.
- Placeholder names and brace syntax, which are part of the interpolation
  contract.
- SVG element names, attributes, and metadata written by `gauss-svg`, which are
  not catalogue values.

The `I18nError` display strings are developer diagnostics, not user-facing
catalogue entries. They remain in English and are out of scope for translation.

## Quality checklist

Before submitting or updating a locale, confirm:

1. Every source key is present and no extra key exists.
2. Every placeholder keeps its exact name and braces.
3. Terminology matches the glossary and the locale's own section.
4. One address form and one register are used consistently.
5. Message families remain parallel across repeated patterns.
6. Labels stay compact; accessibility labels stay complete noun phrases.
7. Product names, `1:1`, and `[MAX]` are unchanged.
8. Punctuation and capitalization follow the locale, not English.
9. No humour, idiom, or invented content has crept in.
10. Directional behaviour follows the translator guide's right-to-left policy.

When a source message is ambiguous, inspect its call site and record the
question for review instead of guessing.

[^1]: The voice and tone distinction is standard localization practice; see,
    for example, [POEditor's guidance on voice and tone guides][poeditor] and
    [Mailchimp's content style guide][mailchimp].

[^2]: Per-language register conventions for software are documented in the
    [Microsoft localization style guides][microsoft], which this project uses
    as its reference corpus.

[^3]: On expansion rates and layout impact, see [W3C's guidance on text size
    in translation][w3c-size].

[poeditor]: https://poeditor.com/blog/voice-and-tone-guide/
[mailchimp]: https://styleguide.mailchimp.com/voice-and-tone/
[microsoft]: https://learn.microsoft.com/en-us/globalization/reference/microsoft-style-guides
[w3c-size]: https://www.w3.org/International/articles/article-text-size
