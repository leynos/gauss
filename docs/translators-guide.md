# Gauss translator guide

This guide explains how to translate Gauss user-facing messages, how the
catalogue registry and fallback behave, and how to validate a change. It
assumes the reader has read the
[localization style guide](localization-styleguide.md) for voice, tone, and
usage, and consults the [localization glossary](localization-glossary.md) for
terminology and per-locale register notes.

## 1. Introduction

Gauss uses a compile-time, keyed catalogue rather than Project Fluent, gettext,
or an external resource loader. The architecture decision is recorded in
[the architecture design](gauss-architecture-design.md#12-localization-architecture):
the current messages are short labels and single-sentence status templates, so
a keyed lookup with plain placeholder substitution is sufficient. A future
grammar-sensitive requirement, such as plurals or grammatical gender selection,
is a trigger to revisit that decision rather than to extend the keyed system
silently.

The source locale is `en-GB`. The source catalogue is
`Catalog::default_en_gb()` in
[`src/i18n/catalog/mod.rs`](../src/i18n/catalog/mod.rs); it defines the message
key set that every translation must match. The public API is re-exported from
`gauss::i18n` in `src/i18n/mod.rs`:

- `Catalog` stores one locale's messages.
- `Localizer` stores locale-to-catalogue mappings, the default locale, and
  lookup fallback.
- `Locale` wraps a BCP 47 language tag and normalizes it to ASCII lowercase.
- `MessageId` is a stable lookup key.
- `I18nError` reports lookup failures.

The translated catalogues live in `src/i18n/catalog/locales/`. They are
machine-drafted and have not received native-speaker review. Table 1 lists the
shipped tags.

Table 1: Locales Gauss ships, by script family

| Script family | Tags                                                                                                                                                        |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Latin         | `cs`, `cy`, `da`, `de`, `en-GB`, `en-US`, `es-419`, `es-ES`, `fi`, `fr`, `gd`, `hu`, `id`, `it`, `nb`, `nl`, `pl`, `pt-BR`, `pt-PT`, `ro`, `sv`, `tr`, `vi` |
| Cyrillic      | `ru`, `uk`                                                                                                                                                  |
| Greek         | `el`                                                                                                                                                        |
| RTL           | `ar`, `fa`, `he`                                                                                                                                            |
| Indic         | `hi`                                                                                                                                                        |
| Thai          | `th`                                                                                                                                                        |
| CJK           | `ja`, `ko`, `zh-Hans`, `zh-Hant`                                                                                                                            |

`en-GB` is both the source locale and a shipped tag: it is always available
through `Catalog::default_en_gb()` and is never listed in the translation
registry. The other 34 tags have translation modules.

Locale selection is not yet exposed in the user interface. `Phase0Shell` holds a
`Locale` value and defaults to `en-GB`; a caller can supply another locale
through the test-only setter, but the application does not offer a preference
screen. The catalogue data and the `Localizer::with_shipped_catalogs()`
constructor exist so that the selection work can build on them without
replacing the storage model.

## 2. The locale registry

`SHIPPED` in
[`src/i18n/catalog/locales/mod.rs`](../src/i18n/catalog/locales/mod.rs) is the
authoritative registry. It pairs each BCP 47 tag with that locale's
compile-time message table. `Catalog::shipped_tags()` exposes the tag list, and
`Catalog::for_locale(&Locale)` returns the matching catalogue.

Two deliberate mirrors exist:

- `EXPECTED_SHIPPED_TAGS` in `src/i18n/catalog/locales/tests.rs` duplicates the
  tag list as an independent test oracle. A test that only read the registry
  back could not catch an accidental addition or removal, because it would be
  confirming that the registry agrees with itself.
- Table 1 in this guide is documentation. It must be updated when the registry
  changes, but it is not read at runtime.

There is no Cargo metadata mirror, no build script audit, and no
`cargo:rerun-if-changed` dependency. The catalogues are Rust data compiled into
the binary; editing a locale rebuilds the crate in the ordinary way.

### Fallback policy

Selection and fallback are separate steps.

`Locale::from_language_tag` lowercases the ASCII tag and performs no other
validation or canonicalization. `Localizer::lookup` then applies this order:

1. The requested locale's catalogue, when one exists and contains the message.
2. The default locale's catalogue (`en-GB`), per message.
3. `I18nError::MessageNotFound`, reporting the effective locale.

There is no alias table, no region or script matching, and no system-locale
detection. Table 2 records the consequences.

Table 2: Lookup outcomes for representative tags

| Requested tag | Catalogue consulted | Result                                              |
| ------------- | ------------------- | --------------------------------------------------- |
| `en-GB`       | `en-GB`             | Source message                                      |
| `en-us`       | `en-US`             | United States English message; case is normalized   |
| `fr`          | `fr`                | French message                                      |
| `fr-FR`       | none; `en-GB`       | English message; `fr-FR` is not an alias for `fr`   |
| `fr-CA`       | none; `en-GB`       | English message                                     |
| `de-DE`       | none; `en-GB`       | English message                                     |
| `es-419`      | `es-419`            | Latin American Spanish message                      |
| `zh-Hant`     | `zh-Hant`           | Traditional Chinese message                         |
| `xx`          | none; `en-GB`       | English message, not `I18nError::UnsupportedLocale` |

`I18nError::UnsupportedLocale` is returned only when neither the requested
locale nor the default locale has any catalogue, which cannot happen for a
`Localizer` constructed by `Localizer::new()` or
`Localizer::with_shipped_catalogs()`.

The exact-match rule keeps meaningful variants distinct. `es-419` and `es-ES`
are not synonyms, `pt-BR` and `pt-PT` are not synonyms, and `zh-Hans` and
`zh-Hant` are not synonyms. Adding a regional alias later is a design change,
not a glossary decision.

## 3. File structure

Each shipped translation is a Rust module under `src/i18n/catalog/locales/`,
named after the tag with hyphens replaced by underscores:

```plaintext
src/i18n/catalog/
├── mod.rs                  Source catalogue and Catalog API
├── localizer.rs            Lookup and fallback
└── locales/
    ├── mod.rs              SHIPPED registry
    ├── tests.rs            Contract tests
    ├── ar.rs
    ├── cs.rs
    ├── cy.rs
    └── …
```

A locale module contains one `MESSAGES` table and no logic:

```rust
//! Welsh (`cy`) message catalogue.

/// Welsh translations of the shipped Gauss messages.
pub(super) const MESSAGES: &[(&str, &str)] = &[
    ("tool_mode.draw", "Llunio"),
    ("tool_mode.manipulate", "Trin"),
    // …
];
```

The source catalogue uses insertion helpers rather than a single table, but the
key set is the same. Translators edit only the locale module and, when
terminology changes, the glossary. They do not edit `Catalog::default_en_gb`,
the localizer, or the UI call sites.

There is no generated file and no preprocessing layer. The former Fluent option
and the reasons for rejecting it are recorded in the architecture design; do
not introduce FTL syntax into a Rust catalogue value.

## 4. Message key conventions

Message keys are dot-separated logical identifiers. They are opaque to the
runtime: `Catalog` and `MessageId` perform no parsing, and no attribute or term
syntax exists. The domains are shown in Table 3.

Table 3: Message key domains

| Domain           | Purpose                                 | Example                       |
| ---------------- | --------------------------------------- | ----------------------------- |
| `tool_mode.*`    | Active tool mode labels                 | `tool_mode.draw`              |
| `edge_mode.*`    | Edge mode labels                        | `edge_mode.bezier_auto`       |
| `tool.status.*`  | Mode status templates                   | `tool.status.mode_with_edge`  |
| `tool.tooltip.*` | Tool rail tooltips                      | `tool.tooltip.draw_rectangle` |
| `chrome.*`       | File, edit, settings, and window chrome | `chrome.file.export_web`      |
| `status.*`       | Status bar labels, results, and errors  | `status.snap_grid`            |
| `align.*`        | Alignment buttons                       | `align.centre`                |
| `style.*`        | Stroke and fill controls                | `style.fill_loading`          |
| `doc.*`          | Document title text                     | `doc.untitled`                |
| `a11y.*`         | Accessibility labels                    | `a11y.shape_item`             |

The corresponding constructor methods are in `src/i18n/message/factories.rs`;
for example `MessageId::align_centre()` maps to `align.centre`. The constructor
name and the key string both belong to the source; a translation changes the
value only.

## 5. Variable usage

Variables are literal brace-delimited names that the renderer replaces with a
plain string. Table 4 lists every variable in the shipped catalogue.

Table 4: Catalogue variables

| Variable  | Message family                       | Runtime value                            | Formatting owner  |
| --------- | ------------------------------------ | ---------------------------------------- | ----------------- |
| `{tool}`  | `tool.status.mode`, `mode_with_edge` | Localized tool mode label                | `i18n_helpers.rs` |
| `{edge}`  | `tool.status.mode_with_edge`         | Localized edge mode label                | `i18n_helpers.rs` |
| `{path}`  | `status.saved`, `status.opened`      | Display form of the saved or opened path | `view.rs`         |
| `{error}` | `status.*_error`, `status.*_failed`  | Error text from the failed operation     | `view.rs`         |
| `{index}` | `a11y.shape_item`                    | One-based position of an unnamed shape   | `tree_builder.rs` |

Substitution uses `str::replace` in `src/ui/phase0_shell/i18n_helpers.rs`,
`src/ui/phase0_shell/view.rs`, and
`src/ui/phase0_shell/a11y_service/tree_builder.rs`. Consequences:

- Variable names are case-sensitive and must keep their braces.
- A translation must not add a new variable; the renderer will leave it
  visible in the output.
- A translation must not remove a variable; the value would be dropped.
- Variables may move to fit the target grammar. They may appear more than once
  only if the renderer replaces every occurrence, which `str::replace` does.
- There is no escape syntax. A literal brace in a translated value would be
  treated as a variable delimiter, so avoid braces outside the required
  placeholders.

The tests compare placeholder sets against the source for every key and locale.
They do not check variable types because every argument is a string.

## 6. Plural forms

Gauss has no plural engine and no numeric argument type. All 57 shipped
messages are count-free; `1:1` in `status.zoom_ratio_1_1` is a fixed ratio, not
a formatted number. Inserting Fluent-style select syntax into a value would
render it literally.

Table 5 records the cardinal plural categories from CLDR 38 as reference
material for a future engine. It is not a claim that Gauss selects these
categories today. CLDR 38 is the release that added the `many` category to
French; later releases add `many` to further locales, including Spanish,
Italian, and Portuguese, so refresh the table when a plural engine pins a newer
release.

Table 5: Reference CLDR 38 cardinal plural categories by shipped locale

| Categories                                   | Locales                                                                                                                       |
| -------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `other`                                      | `id`, `ja`, `ko`, `th`, `vi`, `zh-Hans`, `zh-Hant`                                                                            |
| `one`, `other`                               | `da`, `de`, `el`, `en-GB`, `en-US`, `es-419`, `es-ES`, `fa`, `fi`, `hi`, `hu`, `it`, `nb`, `nl`, `pt-BR`, `pt-PT`, `sv`, `tr` |
| `one`, `many`, `other`                       | `fr`                                                                                                                          |
| `one`, `few`, `other`                        | `ro`                                                                                                                          |
| `one`, `few`, `many`, `other`                | `cs`, `pl`, `ru`, `uk`                                                                                                        |
| `one`, `two`, `few`, `other`                 | `gd`                                                                                                                          |
| `one`, `two`, `many`, `other`                | `he`                                                                                                                          |
| `zero`, `one`, `two`, `few`, `many`, `other` | `ar`, `cy`                                                                                                                    |

A count-bearing message requires an API change first: a typed argument, a
selector implementation, and rendering tests for reachable values. Do not add
plural variants to `MESSAGES` in anticipation. The applicable rules are in
[CLDR](https://cldr.unicode.org/index/cldr-spec/plural-rules).

## 7. Adding or updating a locale

### Adding a tag

1. Create `src/i18n/catalog/locales/<module>.rs`, using hyphens replaced by
   underscores in the module name. Copy the key order from
   `Catalog::default_en_gb()` and translate every value.
2. Add `pub(super) mod <module>;` and `("<tag>", <module>::MESSAGES)` to
   `SHIPPED` in `src/i18n/catalog/locales/mod.rs`, in tag order.
3. Add the tag to `EXPECTED_SHIPPED_TAGS` in
   `src/i18n/catalog/locales/tests.rs`.
4. Add a locale section to `docs/localization-glossary.md` with register notes
   and the difficult-term subset.
5. Add the tag to Table 1 in this guide.
6. Run `make test`, then `make check-fmt`, `make lint`, and
   `make markdownlint`.

A copied source catalogue is a scaffold, not a translation. A test rejects a
non-`en-US` catalogue whose `tool_mode.draw` value still reads `Draw`.

### Updating an existing tag

Edit the locale module in place. Keep every key and placeholder, keep the
module documentation, and update the glossary when a preferred term changes. Do
not add a second catalogue for the same tag and do not register a region alias
by hand.

### Observing the result

The catalogue lookup is covered by unit tests rather than a command-line locale
switch. To inspect a translation, temporarily assert the value in a test, or
run the relevant GPUI test with a `Localizer` built from
`with_shipped_catalogs()` and a `Locale` for the tag. Do not add a production
locale switch merely to inspect a string.

## 8. Right-to-left locales

Arabic (`ar`), Persian (`fa`), and Hebrew (`he`) ship right-to-left messages.
The keyed catalogue performs no bidi isolation: it stores logical-order text
and returns it unchanged. GPUI and AccessKit render that text, but the project
has no automated directionality or layout test for right-to-left output.

Rules for catalogue values:

- Store plain logical-order text. Do not insert U+200E LEFT-TO-RIGHT MARK,
  U+200F RIGHT-TO-LEFT MARK, or Unicode isolate controls in a translation.
- Do not reorder characters to make a value look correct in a left-to-right
  editor. Fix the renderer or layout instead.
- Pay attention to values that begin with a Latin name, a digit, or a neutral
  marker. `[MAX]`, `1:1`, and `Gauss` have no strong right-to-left character
  and may affect the paragraph direction when concatenated with other status
  text.
- A future direction policy must be tested against the real GPUI output before
  it becomes a catalogue rule. Record the limitation rather than guessing.

The glossary's locale sections state the register choice; this section owns the
mechanics. Do not maintain a second, incompatible direction rule elsewhere.

## 9. Quality checklist

Before submitting a change, verify:

- [ ] Every source key is present and no orphan key exists.
- [ ] Every placeholder keeps its exact name and braces.
- [ ] No value contains a stray brace or a new variable.
- [ ] Terminology matches the glossary and the locale's register notes.
- [ ] Labels remain compact and accessibility labels remain noun phrases.
- [ ] `Gauss`, `1:1`, and `[MAX]` are unchanged.
- [ ] The locale's punctuation and capitalization rules are applied.
- [ ] The change has been reviewed for meaning by a speaker of the locale, or
      is clearly marked as awaiting that review.
- [ ] The catalogue tests and repository gates pass.

Technical validation and linguistic review are separate obligations. A passing
test proves key coverage and placeholder preservation; it does not prove
natural language quality.

## 10. Validation during build or CI

Gauss has no compile-time catalogue audit and no build script. Validation is
performed by tests:

- `src/i18n/catalog/locales/tests.rs` checks the registry tags, source key
  parity, duplicate keys, placeholder parity, one translated label per locale,
  the en-US spelling variant, and lookup through the shipped localizer.
- `src/i18n/catalog/tests.rs` checks catalogue construction, lookup, and
  fallback behaviour.
- `tests/i18n_bdd.rs` and `tests/features/i18n.feature` describe lookup and
  fallback in behavioural terms.
- `tests/gpui_i18n_module.rs` and
  `src/ui/phase0_shell/a11y_service/tests/i18n_tests.rs` exercise localized
  rendering through the shell and accessibility tree.

Run the repository gates:

```sh
make test
make check-fmt
make lint
make markdownlint
```

`make test` runs the nextest suite and the doctests. A targeted run is useful
while iterating:

```sh
cargo nextest run --profile default -p gauss i18n
```

Known gaps, recorded rather than hidden:

- No native-speaker review has been recorded for any shipped translation.
- No build-time or compile-time key audit exists; a missing key is caught only
  when tests run.
- No plural, number, or date formatting exists.
- No right-to-left layout test exists.
- No user-facing locale selection exists.

## 11. Testing translations

Table 6 lists the test surfaces and what each proves.

Table 6: Localization test surfaces

| Surface                                                | What it proves                                                    |
| ------------------------------------------------------ | ----------------------------------------------------------------- |
| `src/i18n/catalog/locales/tests.rs`                    | Registry, key parity, placeholders, a translated label per locale |
| `src/i18n/catalog/tests.rs`                            | Catalogue construction, lookup order, and fallback                |
| `tests/i18n_bdd.rs`                                    | Lookup and fallback scenarios in behavioural form                 |
| `tests/gpui_i18n_module.rs`                            | A Phase 0 shell status line renders through an injected localizer |
| `src/ui/phase0_shell/a11y_service/tests/i18n_tests.rs` | Accessibility status labels use the same localized messages       |
| `tests/localizer_api.rs`                               | The public `Catalog` and `Localizer` surface remains usable       |

When a test fails, read the assertion message: each catalogue test names the
tag and key concerned. A placeholder failure usually means a translation
dropped or renamed a variable; a key-parity failure usually means a key was
added to the source catalogue without updating every locale.

## 12. Resources

- [Localization architecture](gauss-architecture-design.md#12-localization-architecture)
  — the keyed-catalogue decision and its triggers.
- [Localization style guide](localization-styleguide.md) — voice, tone, and
  writing mechanics.
- [Localization glossary](localization-glossary.md) — source terminology and
  per-locale register and term decisions.
- [Rust `str::replace` documentation](https://doc.rust-lang.org/std/primitive.str.html#method.replace)
  — the substitution primitive used by the renderers.
- [CLDR plural rules](https://cldr.unicode.org/index/cldr-spec/plural-rules) —
  reference categories for future plural support.
- [Unicode bidi algorithm](https://www.unicode.org/reports/tr9/) — background
  for the right-to-left limitation.
- [Microsoft localization style guides](https://learn.microsoft.com/en-us/globalization/reference/microsoft-style-guides)
  — the reference corpus for locale register.
