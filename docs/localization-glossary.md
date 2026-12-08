# Gauss localization glossary

This document is the source of truth for Gauss terminology across every locale.
It records the preferred, allowed, and forbidden forms of each source term,
explains which terms resist translation and why, and records per-locale
terminology and register so translators and reviewers apply the same vocabulary
consistently. It complements the
[localization style guide](localization-styleguide.md), which owns voice, tone,
and writing mechanics, and the [translator guide](translators-guide.md), which
owns the locale registry, catalogue mechanics, and fallback policy.

## Schema

Each row in a terminology table is one term record. The columns are:

- `title`: the canonical source term or concept key. Locale tables use the
  source message key so that every mapping traces to a catalogue record.
- `preferred`: the form translators must use in the stated context.
- `allowed`: acceptable alternatives, separated by semicolons.
- `forbidden`: observed confusing forms, separating variants that must not
  appear, separated by semicolons.

An em dash (—) means the set is empty. It does not mean that nobody has
decided: an em dash in `allowed` means there is no accepted alternative, and an
em dash in `forbidden` means no form has been observed as harmful. Keep `title`
and `preferred` non-empty.

The source catalogue is `Catalog::default_en_gb()` in
`src/i18n/catalog/mod.rs`. The en-GB terms below are authoritative for message
content. The locale tables map only the difficult subset of those terms; they
are not a duplicate of the catalogue.

Forbidden values are conservative. A value appears only for an observed
confusion between Gauss concepts, a regional form that would be wrong in the
stated catalogue, or a spelling that would break a literal interface.

## Source terminology (en-GB)

### English, United Kingdom (`en-GB`)

`en-GB` is the source locale. Its complete catalogue is
`Catalog::default_en_gb()`; the tables below define the terminology that every
translation maps into. There is no separate en-GB translation table, because
the source records are the table.

### Product and invariant names

The product names in this table are invariant in every locale. They are not
translated or respelt, and they keep their source spelling in Latin-script
locales; surrounding grammar follows the target language. Two recorded kinds of
exception qualify that rule: a Latin-script locale may use the accented
`Bézier` where Table 1 allows it, and a non-Latin-script locale may record a
transliteration for a name whose Table 1 row allows one, as Arabic does for
`Bezier`. `Gauss` has no alternative in any script.

`Web` is the English source term for the export target rather than a product
name: a locale may use its established equivalent, such as Welsh `we` or Finnish
`verkko`, but must not substitute a generic term for the Internet.

Table 1: Product and invariant names

| title     | preferred   | allowed                                                                                                 | forbidden                        |
| --------- | ----------- | ------------------------------------------------------------------------------------------------------- | -------------------------------- |
| Gauss     | `Gauss`     | —                                                                                                       | `GAUSS`; `gauss` (in prose)      |
| Bezier    | `Bezier`    | `Bézier` (where the locale conventionally writes the accent); `بيزيه` (recorded Arabic transliteration) | `Bezier curve` for the label     |
| Web       | `Web`       | `web` (in prose); the locale's established equivalent (Welsh `we`, Finnish `verkko`)                    | `Internet` for the export target |
| BCP 47    | `BCP 47`    | `BCP47`                                                                                                 | `BCP-47`                         |
| CLDR      | `CLDR`      | `Unicode CLDR`                                                                                          | —                                |
| SVG       | `SVG`       | —                                                                                                       | `svg` (in prose)                 |
| AccessKit | `AccessKit` | —                                                                                                       | `Access Kit`                     |
| GPUI      | `GPUI`      | —                                                                                                       | `gpui` (in prose)                |
| 1:1       | `1:1`       | —                                                                                                       | `1 : 1`; `1/1`                   |
| MAX       | `[MAX]`     | —                                                                                                       | `[Max]`; `[MAXIMUM]`             |

### Editor and document concepts

These terms carry precise meanings in Gauss's editor model. Substituting a
near-synonym blurs a distinction the product depends on.

Table 2: Editor and document terms

| title         | preferred       | allowed                                   | forbidden                           |
| ------------- | --------------- | ----------------------------------------- | ----------------------------------- |
| tool mode     | `tool mode`     | `tool`                                    | `mode` (for the enum)               |
| edge mode     | `edge mode`     | —                                         | `line mode`                         |
| draw (mode)   | `Draw`          | `draw mode`                               | `pen`; `sketch`                     |
| manipulate    | `Manipulate`    | `manipulate mode`; `selection mode`       | `edit` (for the mode)               |
| line (edge)   | `Line`          | `straight`                                | `polyline`                          |
| Bezier (auto) | `Bezier (auto)` | `Bézier (auto)`                           | `auto curve`                        |
| canvas        | `canvas`        | `drawing canvas`; `artboard` (informal)   | `page`; `sheet`                     |
| shape         | `shape`         | `object`                                  | `element`; `item`                   |
| shape list    | `Shapes`        | `shape list` (in prose)                   | `layer list`                        |
| path          | `path`          | `traced path`                             | `route`                             |
| stroke        | `stroke`        | `outline` (where no graphics term exists) | `border`; `line width`              |
| fill          | `fill`          | `fill colour`; `interior`                 | `background`; `paint`               |
| grid          | `grid`          | `snap grid`                               | `mesh`                              |
| snap          | `snap`          | `snap to grid`                            | `stick`                             |
| zoom          | `zoom`          | `zoom in`; `zoom out`                     | `scale` (for the action)            |
| selection     | `selection`     | `selected shapes`                         | `highlight`                         |
| untitled      | `untitled`      | —                                         | `Untitled` (in en-GB)               |
| document      | `document`      | `drawing`                                 | `file` (for the in-memory document) |

### Window chrome and actions

Table 3: Window chrome and action terms

| title               | preferred             | allowed                                          | forbidden                   |
| ------------------- | --------------------- | ------------------------------------------------ | --------------------------- |
| New                 | `New`                 | `New document`                                   | `Create` (for the command)  |
| Open                | `Open`                | `Open file`                                      | `Load` (for the command)    |
| Save                | `Save`                | `Save file`                                      | `Store`; `Write`            |
| Export Web          | `Export Web`          | `Export to Web`                                  | `Publish`; `Upload`         |
| Open recent project | `Open recent project` | `Open a recent project`                          | `Recent files`              |
| Settings            | `Settings`            | `Preferences` (only if the UI renames the panel) | `Options`                   |
| Undo                | `Undo`                | —                                                | `Revert`; `Back`            |
| Redo                | `Redo`                | `Repeat`                                         | `Reapply`                   |
| Minimize            | `Minimize`            | —                                                | `Minimise`; `Collapse`      |
| Maximize            | `Maximize`            | —                                                | `Maximise`; `Fullscreen`    |
| Close Window        | `Close Window`        | `Close window` (content-type casing)             | `Quit`; `Exit`              |
| Restore window      | `Restore window`      | —                                                | `Unmaximize`                |
| Toggle fullscreen   | `Toggle fullscreen`   | `Enter fullscreen`; `Exit fullscreen`            | `Maximize` (for fullscreen) |
| Window menu         | `Window menu`         | —                                                | `System menu`               |
| Window title bar    | `Window title bar`    | `Title bar`                                      | `Header`                    |

### Status, diagnostics, and constrained values

Table 4: Status and diagnostic terms

| title         | preferred       | allowed                   | forbidden                         |
| ------------- | --------------- | ------------------------- | --------------------------------- |
| saved         | `Saved`         | `Saved successfully`      | `Stored`                          |
| opened        | `Opened`        | `Opened successfully`     | `Loaded`                          |
| history error | `History error` | `Undo history error`      | `Record error`                    |
| shell error   | `Shell error`   | `Application shell error` | `Terminal error`; `Console error` |
| save failed   | `Save failed`   | `Could not save`          | `Write error`                     |
| open failed   | `Open failed`   | `Could not open`          | `Load error`                      |
| loading       | `loading`       | `Loading`                 | `Please wait`                     |
| plain text    | `Plain Text`    | `Plain text`              | `ASCII`; `Raw text`               |
| maximized     | `[MAX]`         | —                         | `[Maximized]`; `[MAXIMISED]`      |
| zoom ratio    | `1:1`           | —                         | `100%`                            |

### Accessibility and localization concepts

Table 5: Accessibility and localization terms

| title           | preferred         | allowed                                           | forbidden                      |
| --------------- | ----------------- | ------------------------------------------------- | ------------------------------ |
| accessible name | `accessible name` | `accessibility label`                             | `alt text` (for a widget name) |
| drawing canvas  | `Drawing canvas`  | `Canvas`                                          | `Work area`                    |
| shape item      | `Shape {index}`   | `Shape number {index}`                            | `Item {index}`                 |
| locale          | `locale`          | `language tag`                                    | `language` (for the tag)       |
| source locale   | `source locale`   | `source language`                                 | `base language`                |
| target locale   | `target locale`   | `translation locale`                              | `destination language`         |
| catalogue       | `catalogue`       | `catalog` (only in an American-English catalogue) | `dictionary`                   |
| message key     | `message key`     | `message identifier`                              | `string ID`                    |
| placeholder     | `placeholder`     | `variable`                                        | `token`                        |
| fallback        | `fallback`        | `fallback locale`                                 | `default language` (ambiguous) |
| register        | `register`        | `formality`                                       | `tone` (for address form)      |

## Localizability notes

### Draw, Draw Path, and the tool family

`Draw` is a tool-mode label (`tool_mode.draw`). `Draw Path`, `Draw Curve`,
`Draw Rectangle`, and `Draw Circle` are tooltips for distinct tools
(`tool.tooltip.*`). A locale may use the same verb root, but it must not
collapse the mode label into a tool name. The mode label names a state; the
tooltip names an action.

### Manipulate

`Manipulate` is the mode in which clicks select and move existing shapes. It is
not an editing command in the undo sense, and it is not `Select` (the tool
tooltip). Locales that use their ordinary word for "edit" for this mode must
make sure it does not collide with undo/redo labels or with `Settings`.

### Centre and Middle

`align.centre` centres horizontally; `align.middle` centres vertically. Several
languages use one word for both. Use a qualifier for the vertical action rather
than duplicating the horizontal label, and record the choice in the locale
section.

### Stroke and Fill

`style.stroke` names the outline paint; `style.fill` names the interior paint.
They are not `Line` (an edge mode), `Contour` as a generic shape boundary, or a
background colour. Keep the pair parallel in every locale.

### Shell error

`status.shell_error` reports a failure in the Phase 0 application shell
(`Phase0Shell`), not an operating-system command shell and not a terminal. A
translation that says "terminal error" or "console error" changes the meaning.
Use a term for the application frame or interface, and record it in the locale
section.

### Untitled casing

`doc.untitled` is the English lowercase placeholder document name. Its casing
is not a universal rule: German nouns are capitalized, and languages that do
not use case keep their normal form. The value names a document; it is not a
sentence.

### Fixed markers, ratios, and counts

`status.maximized` is the marker `[MAX]` preceded by one space, a six-character
value in total. `status.zoom_ratio_1_1` is `1:1`. Both occupy fixed slots and
remain unchanged in every catalogue until a layout and rendering test justifies
a locale-specific form. The catalogue contains no counts or dates; there is no
plural engine.

### Placeholders

`{tool}`, `{edge}`, `{path}`, `{error}`, and `{index}` are literal substitution
names. They may move, but their spelling and braces may not change. A locale
table's preferred value preserves them exactly. See the
[translator guide](translators-guide.md#5-variable-usage) for the runtime
contract.

### Regional and script variants

`en-GB` and `en-US` are distinct because they differ in spelling. `es-419` and
`es-ES` are distinct because Latin American and European vocabulary differ.
`pt-BR` and `pt-PT` are distinct for the same reason. `zh-Hans` and `zh-Hant`
are distinct scripts with different regional vocabulary. Do not treat one tag
as an alias for another, and do not fill a variant by copying its sibling
without review.

Locales written in the Latin script keep `Gauss`, `Bezier`, message keys, and
placeholders in their source spelling, except for the recorded accent that
Table 1 allows; no other transliteration applies. Locale sections for other
scripts record their script-specific handling.

### Right-to-left and CJK mechanics

The glossary records register and terminology only. Direction controls, bidi
isolation, punctuation width, and line breaking belong to the
[translator guide](translators-guide.md#8-right-to-left-locales). A locale
section may state that a term is written in Arabic, Hebrew, or Persian script;
it must not prescribe invisible direction marks.

### Unreviewed status

Every non-source catalogue in this repository is machine-drafted and has no
recorded native-speaker review. The `preferred` column in a locale table
therefore records the form the current draft catalogue uses so that translators
and reviewers can work consistently. It is not a claim of linguistic approval.
Register statements are working conventions drawn from general software usage
and, where named, the Microsoft style-guide corpus; they need review alongside
the terminology. A reviewer decision that changes a term must update the
catalogue, this table, and any affected message in the same change.

## Locale terminology

Every section below maps the difficult source-term subset into one shipped
locale and records its register notes, script handling, and review status. The
`preferred` column repeats the value in the catalogue module so that reviewers
can compare the two without opening the code.

### Arabic (`ar`)

Modern Standard Arabic is the register; there is no T–V distinction. Short
labels omit the copula, so a literal English sentence shape is unnecessary. The
catalogue is written in logical order for a right-to-left layout. Latin product
names keep their script. `Bezier` is the recorded exception: the catalogue
transliterates it as `بيزيه`, and Table 1 lists that form.

`حد` is the ordinary word for a border or limit and is the draft term for the
stroke paint; `خط` is reserved for the line edge mode, so the two must not be
swapped. Egyptian or Gulf dialect forms do not belong in the catalogue. The
draft uses `الواجهة` for the application shell in `status.shell_error`; a
reviewer should confirm that it does not read as the graphical interface more
broadly.

Source: [ar.rs](../src/i18n/catalog/locales/ar.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 6: Arabic terminology

| title                   | preferred                   | allowed | forbidden |
| ----------------------- | --------------------------- | ------- | --------- |
| `tool_mode.draw`        | `رسم`                       | —       | —         |
| `tool_mode.manipulate`  | `تعديل`                     | —       | —         |
| `edge_mode.bezier_auto` | `بيزيه (تلقائي)`            | —       | —         |
| `chrome.file.save`      | `حفظ`                       | —       | —         |
| `chrome.edit.undo`      | `تراجع`                     | —       | —         |
| `chrome.edit.redo`      | `إعادة`                     | —       | —         |
| `status.snap_grid`      | `الالتقاط إلى الشبكة`        | —       | —         |
| `align.centre`          | `محاذاة إلى الوسط`          | —       | —         |
| `align.middle`          | `محاذاة إلى المنتصف عموديًا` | —       | —         |
| `style.stroke`          | `حد`                        | —       | —         |
| `style.fill`            | `تعبئة`                     | —       | —         |
| `status.shell_error`    | `خطأ في الواجهة: {error}`   | —       | —         |
| `doc.untitled`          | `بلا عنوان`                  | —       | —         |

### Czech (`cs`)

Czech software convention uses the infinitive or a noun for buttons and
addresses the reader with the formal second-person plural (`vy`) in full
sentences. Use `vy` forms, never `ty`. Diacritics are part of the orthography
and must not be stripped.

`čára` is a drawn line and `linie` an abstract or geometric line; the edge mode
is a straight segment between anchors, so the draft uses `čára`. `Kreslit` is
the verb "to draw" and reads naturally as a mode label. `Tah` and `Výplň` are
the graphics terms for stroke and fill. `Chyba aplikačního shellu` keeps the
technical loan but scopes it to the application.

Source: [cs.rs](../src/i18n/catalog/locales/cs.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 7: Czech terminology

| title                   | preferred                           | allowed | forbidden |
| ----------------------- | ----------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Kreslit`                           | —       | —         |
| `tool_mode.manipulate`  | `Upravit`                           | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automaticky)`              | —       | —         |
| `chrome.file.save`      | `Uložit`                            | —       | —         |
| `chrome.edit.undo`      | `Zpět`                              | —       | —         |
| `chrome.edit.redo`      | `Znovu`                             | —       | —         |
| `status.snap_grid`      | `Přichytit k mřížce`                | —       | —         |
| `align.centre`          | `Zarovnat na střed`                 | —       | —         |
| `align.middle`          | `Zarovnat svisle na střed`          | —       | —         |
| `style.stroke`          | `Tah`                               | —       | —         |
| `style.fill`            | `Výplň`                             | —       | —         |
| `status.shell_error`    | `Chyba aplikačního shellu: {error}` | —       | —         |
| `doc.untitled`          | `bez názvu`                         | —       | —         |

### Welsh (`cy`)

Welsh uses the formal second-person plural and the imperative ending `-wch` in
instructions; the pronoun `chi` is the formal form and `ti` must not appear.
This follows the Microsoft Welsh style guide and the Welsh Government
bilingual-software standards.

Loan words such as `Bezier` and `grid` keep Latin script. Initial-consonant
mutation applies to ordinary nouns but not to `Gauss`, message keys, or
placeholders. `Llunio` is "forming or drawing" and pairs with the tool names;
`Trin` is "handling or manipulating". `Strôc` and `Llenwi` are the graphics
terms. `plisgyn` is the draft term for the application shell in
`status.shell_error`; it can also mean a pod or husk, so a reviewer should
confirm the computing sense.

Source: [cy.rs](../src/i18n/catalog/locales/cy.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 8: Welsh terminology

| title                   | preferred                      | allowed | forbidden |
| ----------------------- | ------------------------------ | ------- | --------- |
| `tool_mode.draw`        | `Llunio`                       | —       | —         |
| `tool_mode.manipulate`  | `Trin`                         | —       | —         |
| `edge_mode.bezier_auto` | `Bezier (awto)`                | —       | —         |
| `chrome.file.save`      | `Cadw`                         | —       | —         |
| `chrome.edit.undo`      | `Dadwneud`                     | —       | —         |
| `chrome.edit.redo`      | `Ailwneud`                     | —       | —         |
| `status.snap_grid`      | `Snapio i'r grid`              | —       | —         |
| `align.centre`          | `Alinio i'r canol`             | —       | —         |
| `align.middle`          | `Alinio i'r canol yn fertigol` | —       | —         |
| `style.stroke`          | `Strôc`                        | —       | —         |
| `style.fill`            | `Llenwi`                       | —       | —         |
| `status.shell_error`    | `Gwall plisgyn: {error}`       | —       | —         |
| `doc.untitled`          | `di-deitl`                     | —       | —         |

### Danish (`da`)

Danish software convention uses the informal singular `du` and infinitive
labels such as `Gem` and `Åbn`. Modern Danish has no T–V distinction in this
context. Compounds are written as one word, which keeps status labels compact.

`Streg` is the stroke paint and `Fyld` the fill. `Annuller fortryd` is the
established redo label. `Fejl i programskallen` names the application shell
rather than a terminal.

Source: [da.rs](../src/i18n/catalog/locales/da.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 9: Danish terminology

| title                   | preferred                        | allowed | forbidden |
| ----------------------- | -------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Tegn`                           | —       | —         |
| `tool_mode.manipulate`  | `Rediger`                        | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automatisk)`            | —       | —         |
| `chrome.file.save`      | `Gem`                            | —       | —         |
| `chrome.edit.undo`      | `Fortryd`                        | —       | —         |
| `chrome.edit.redo`      | `Annuller fortryd`               | —       | —         |
| `status.snap_grid`      | `Snap til gitter`                | —       | —         |
| `align.centre`          | `Centrer`                        | —       | —         |
| `align.middle`          | `Midterjuster lodret`            | —       | —         |
| `style.stroke`          | `Streg`                          | —       | —         |
| `style.fill`            | `Fyld`                           | —       | —         |
| `status.shell_error`    | `Fejl i programskallen: {error}` | —       | —         |
| `doc.untitled`          | `uden navn`                      | —       | —         |

### German (`de`)

German uses the formal `Sie` in sentences and infinitives for actions. Nouns
are capitalized. Compounds are written as one word; the catalogue keeps them
short enough for fixed status slots.

`Kontur` and `Füllung` are the established graphics terms for stroke and fill.
`Fehler der Programmoberfläche` is the draft rendering of the application shell;
`Shell-Fehler` is an accepted technical alternative, but `Terminalfehler` is
forbidden because it changes the meaning.

Source: [de.rs](../src/i18n/catalog/locales/de.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 10: German terminology

| title                   | preferred                                | allowed        | forbidden        |
| ----------------------- | ---------------------------------------- | -------------- | ---------------- |
| `tool_mode.draw`        | `Zeichnen`                               | —              | —                |
| `tool_mode.manipulate`  | `Bearbeiten`                             | —              | —                |
| `edge_mode.bezier_auto` | `Bézier (automatisch)`                   | —              | —                |
| `chrome.file.save`      | `Speichern`                              | —              | —                |
| `chrome.edit.undo`      | `Rückgängig`                             | —              | —                |
| `chrome.edit.redo`      | `Wiederholen`                            | —              | —                |
| `status.snap_grid`      | `Am Raster ausrichten`                   | —              | —                |
| `align.centre`          | `Zentriert`                              | —              | —                |
| `align.middle`          | `Mittig ausrichten`                      | —              | —                |
| `style.stroke`          | `Kontur`                                 | —              | —                |
| `style.fill`            | `Füllung`                                | —              | —                |
| `status.shell_error`    | `Fehler der Programmoberfläche: {error}` | `Shell-Fehler` | `Terminalfehler` |
| `doc.untitled`          | `Unbenannt`                              | —              | —                |

### Greek (`el`)

Greek software convention uses the formal plural `εσείς` in sentences and noun
forms or the second-person plural subjunctive for actions. `Περίγραμμα` names
an outline and `Γέμισμα` an interior fill; keep both distinct from `γραμμή`
(line).

`Σφάλμα διεπαφής εφαρμογής` names the application shell rather than a terminal.
The draft uses the monotonic accent system throughout.

Source: [el.rs](../src/i18n/catalog/locales/el.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 11: Greek terminology

| title                   | preferred                            | allowed | forbidden |
| ----------------------- | ------------------------------------ | ------- | --------- |
| `tool_mode.draw`        | `Σχεδίαση`                           | —       | —         |
| `tool_mode.manipulate`  | `Επεξεργασία`                        | —       | —         |
| `edge_mode.bezier_auto` | `Μπεζιέ (αυτόματο)`                  | —       | —         |
| `chrome.file.save`      | `Αποθήκευση`                         | —       | —         |
| `chrome.edit.undo`      | `Αναίρεση`                           | —       | —         |
| `chrome.edit.redo`      | `Επανάληψη`                          | —       | —         |
| `status.snap_grid`      | `Προσκόλληση στο πλέγμα`             | —       | —         |
| `align.centre`          | `Στοίχιση στο κέντρο`                | —       | —         |
| `align.middle`          | `Στοίχιση κάθετα στη μέση`           | —       | —         |
| `style.stroke`          | `Περίγραμμα`                         | —       | —         |
| `style.fill`            | `Γέμισμα`                            | —       | —         |
| `status.shell_error`    | `Σφάλμα διεπαφής εφαρμογής: {error}` | —       | —         |
| `doc.untitled`          | `χωρίς τίτλο`                        | —       | —         |

### English, United States (`en-US`)

United States English differs from the source locale in regional spelling only.
The catalogue follows American `Center`; British spellings are forbidden in
this tag. Do not copy `en-GB` values without checking each one, and do not
introduce a regional term that the source does not use.

`Save`, `Undo`, and `Redo` match the source. The tag exists so that a future
source-locale change or a regional review has a distinct catalogue rather than
an alias.

Source: [en_us.rs](../src/i18n/catalog/locales/en_us.rs). The catalogue values
are machine-drafted and native-speaker review is pending.

Table 12: English, United States terminology

| title                   | preferred              | allowed | forbidden      |
| ----------------------- | ---------------------- | ------- | -------------- |
| `tool_mode.draw`        | `Draw`                 | —       | —              |
| `tool_mode.manipulate`  | `Manipulate`           | —       | —              |
| `edge_mode.bezier_auto` | `Bezier (auto)`        | —       | —              |
| `chrome.file.save`      | `Save`                 | —       | —              |
| `chrome.edit.undo`      | `Undo`                 | —       | —              |
| `chrome.edit.redo`      | `Redo`                 | —       | —              |
| `status.snap_grid`      | `Snap to Grid`         | —       | —              |
| `align.centre`          | `Align Center`         | —       | `Align Centre` |
| `align.middle`          | `Align Middle`         | —       | —              |
| `style.stroke`          | `Stroke`               | —       | —              |
| `style.fill`            | `Fill`                 | —       | —              |
| `status.shell_error`    | `Shell error: {error}` | —       | —              |
| `doc.untitled`          | `untitled`             | —       | —              |

### Spanish, Latin America (`es-419`)

Latin American Spanish uses `usted` as the neutral formal address and avoids
Spain-specific vocabulary. The draft standardizes on `Configuración`,
`cuadrícula`, and `pantalla completa`. `Centrar` covers horizontal centring;
vertical centring needs an explicit qualifier.

`Trazo` and `Relleno` are the graphics terms. `Error de la interfaz` names the
application shell. Do not substitute European forms such as `grelha` or `ecrã`.

Source: [es_419.rs](../src/i18n/catalog/locales/es_419.rs). The catalogue
values are machine-drafted and native-speaker review is pending.

Table 13: Spanish, Latin America terminology

| title                   | preferred                        | allowed | forbidden |
| ----------------------- | -------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Dibujar`                        | —       | —         |
| `tool_mode.manipulate`  | `Manipular`                      | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automático)`            | —       | —         |
| `chrome.file.save`      | `Guardar`                        | —       | —         |
| `chrome.edit.undo`      | `Deshacer`                       | —       | —         |
| `chrome.edit.redo`      | `Rehacer`                        | —       | —         |
| `status.snap_grid`      | `Ajustar a la cuadrícula`        | —       | —         |
| `align.centre`          | `Alinear al centro`              | —       | —         |
| `align.middle`          | `Alinear al medio verticalmente` | —       | —         |
| `style.stroke`          | `Trazo`                          | —       | —         |
| `style.fill`            | `Relleno`                        | —       | —         |
| `status.shell_error`    | `Error de la interfaz: {error}`  | —       | —         |
| `doc.untitled`          | `sin título`                     | —       | —         |

### Spanish, Spain (`es-ES`)

European Spanish uses `usted` and Spain-specific vocabulary. It shares much of
the Latin American catalogue but differs in zoom and vertical-alignment
wording. Do not collapse the two tags or copy one over the other without review.

`Trazo` and `Relleno` are the graphics terms. `Error de la interfaz` names the
application shell. `Reducir zoom` and `Aumentar zoom` are the draft zoom
labels, distinct from `Alejar` and `Acercar` in `es-419`.

Source: [es_es.rs](../src/i18n/catalog/locales/es_es.rs). The catalogue values
are machine-drafted and native-speaker review is pending.

Table 14: Spanish, Spain terminology

| title                   | preferred                       | allowed                 | forbidden |
| ----------------------- | ------------------------------- | ----------------------- | --------- |
| `tool_mode.draw`        | `Dibujar`                       | —                       | —         |
| `tool_mode.manipulate`  | `Manipular`                     | —                       | —         |
| `edge_mode.bezier_auto` | `Bézier (automático)`           | —                       | —         |
| `chrome.file.save`      | `Guardar`                       | —                       | —         |
| `chrome.edit.undo`      | `Deshacer`                      | —                       | —         |
| `chrome.edit.redo`      | `Rehacer`                       | —                       | —         |
| `status.snap_grid`      | `Ajustar a la cuadrícula`       | —                       | —         |
| `align.centre`          | `Alinear al centro`             | —                       | —         |
| `align.middle`          | `Alinear al centro (vertical)`  | `Centrar verticalmente` | —         |
| `style.stroke`          | `Trazo`                         | —                       | —         |
| `style.fill`            | `Relleno`                       | —                       | —         |
| `status.shell_error`    | `Error de la interfaz: {error}` | —                       | —         |
| `doc.untitled`          | `sin título`                    | —                       | —         |

### Persian (`fa`)

Persian uses formal written register with the polite plural `شما` where a
pronoun is needed; there is no T–V distinction of the European kind. The
catalogue is logical-order right-to-left text. Latin product names keep their
script.

The zero-width non-joiner (U+200C) inside compounds such as `کوچکنمایی` is
ordinary Persian orthography, not a direction control. `خط دور` is the draft
term for the stroke paint, and `خط` is reserved for the line edge mode.
`خطای رابط برنامه` names the application shell rather than a terminal.

Source: [fa.rs](../src/i18n/catalog/locales/fa.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 15: Persian terminology

| title                   | preferred                   | allowed | forbidden |
| ----------------------- | --------------------------- | ------- | --------- |
| `tool_mode.draw`        | `ترسیم`                     | —       | —         |
| `tool_mode.manipulate`  | `ویرایش`                    | —       | —         |
| `edge_mode.bezier_auto` | `بزیه (خودکار)`             | —       | —         |
| `chrome.file.save`      | `ذخیره`                     | —       | —         |
| `chrome.edit.undo`      | `واگرد`                     | —       | —         |
| `chrome.edit.redo`      | `ازنو`                      | —       | —         |
| `status.snap_grid`      | `چسبیدن به شبکه`            | —       | —         |
| `align.centre`          | `تراز وسط`                  | —       | —         |
| `align.middle`          | `تراز وسط عمودی`            | —       | —         |
| `style.stroke`          | `خط دور`                    | —       | —         |
| `style.fill`            | `پرشدگی`                    | —       | —         |
| `status.shell_error`    | `خطای رابط برنامه: {error}` | —       | —         |
| `doc.untitled`          | `بدون عنوان`                | —       | —         |

### Finnish (`fi`)

Finnish has no grammatical gender and no T–V distinction in modern software
usage. The singular `sinä` is standard, and labels use the imperative such as
`Tallenna`. Compounds are written as one word.

`Ääriviiva` is the outline paint and `Täyttö` the fill.
`Sovelluksen kuoren virhe` names the application shell rather than a terminal.
Keep the long compounds out of the fixed status slots where a shorter form is
available.

Source: [fi.rs](../src/i18n/catalog/locales/fi.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 16: Finnish terminology

| title                   | preferred                           | allowed | forbidden |
| ----------------------- | ----------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Piirrä`                            | —       | —         |
| `tool_mode.manipulate`  | `Käsittele`                         | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automaattinen)`            | —       | —         |
| `chrome.file.save`      | `Tallenna`                          | —       | —         |
| `chrome.edit.undo`      | `Kumoa`                             | —       | —         |
| `chrome.edit.redo`      | `Tee uudelleen`                     | —       | —         |
| `status.snap_grid`      | `Kiinnitä ruudukkoon`               | —       | —         |
| `align.centre`          | `Tasaa keskelle`                    | —       | —         |
| `align.middle`          | `Tasaa keskelle pystysuunnassa`     | —       | —         |
| `style.stroke`          | `Ääriviiva`                         | —       | —         |
| `style.fill`            | `Täyttö`                            | —       | —         |
| `status.shell_error`    | `Sovelluksen kuoren virhe: {error}` | —       | —         |
| `doc.untitled`          | `nimetön`                           | —       | —         |

### French (`fr`)

French uses the formal `vous` and infinitives for actions such as
`Enregistrer`. French typography puts a space before a colon and uses the
typographic apostrophe (`’`), which the catalogue follows.

`Contour` and `Remplissage` are the graphics terms. `Erreur de l’interface`
names the application shell; `Erreur de shell` is an accepted technical
alternative, but `Erreur de terminal` is forbidden because it changes the
meaning. Do not use the English `Save` for `Enregistrer`.

Source: [fr.rs](../src/i18n/catalog/locales/fr.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 17: French terminology

| title                   | preferred                         | allowed           | forbidden            |
| ----------------------- | --------------------------------- | ----------------- | -------------------- |
| `tool_mode.draw`        | `Dessiner`                        | —                 | —                    |
| `tool_mode.manipulate`  | `Manipuler`                       | —                 | —                    |
| `edge_mode.bezier_auto` | `Bézier (auto)`                   | —                 | —                    |
| `chrome.file.save`      | `Enregistrer`                     | —                 | —                    |
| `chrome.edit.undo`      | `Annuler`                         | —                 | —                    |
| `chrome.edit.redo`      | `Rétablir`                        | —                 | —                    |
| `status.snap_grid`      | `Aligner sur la grille`           | —                 | —                    |
| `align.centre`          | `Centrer`                         | —                 | —                    |
| `align.middle`          | `Aligner au milieu`               | —                 | —                    |
| `style.stroke`          | `Contour`                         | —                 | —                    |
| `style.fill`            | `Remplissage`                     | —                 | —                    |
| `status.shell_error`    | `Erreur de l’interface : {error}` | `Erreur de shell` | `Erreur de terminal` |
| `doc.untitled`          | `sans titre`                      | —                 | —                    |

### Scottish Gaelic (`gd`)

Scottish Gaelic uses the informal singular `thu`, not the polite plural `sibh`,
following the Microsoft Scottish Gaelic style guide. Labels use the imperative.
Lenition and genitive forms apply to ordinary nouns; product names,
placeholders, and identifiers stay unchanged.

`Dealbhaich` is "draw or design" and `Loidhne` is a line. `Stroc` is the draft
stroke term; `Lìonadh` is the fill. `Mearachd slige na h-aplacaid` names the
application shell rather than a terminal. `Sùm` for zoom and `Stroc` for stroke
are draft coinages or loans and need native review.

Source: [gd.rs](../src/i18n/catalog/locales/gd.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 18: Scottish Gaelic terminology

| title                   | preferred                                       | allowed | forbidden |
| ----------------------- | ----------------------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Dealbhaich`                                    | —       | —         |
| `tool_mode.manipulate`  | `Làimhsich`                                     | —       | —         |
| `edge_mode.bezier_auto` | `Bezier (fèin-obrachail)`                       | —       | —         |
| `chrome.file.save`      | `Sàbhail`                                       | —       | —         |
| `chrome.edit.undo`      | `Neo-dhèan`                                     | —       | —         |
| `chrome.edit.redo`      | `Dèan a-rithist`                                | —       | —         |
| `status.snap_grid`      | `Ceangail ris a' ghriod`                        | —       | —         |
| `align.centre`          | `Co-thaobhaich ris a' mheadhan`                 | —       | —         |
| `align.middle`          | `Co-thaobhaich ris a' mheadhan gu h-inghearach` | —       | —         |
| `style.stroke`          | `Stroc`                                         | —       | —         |
| `style.fill`            | `Lìonadh`                                       | —       | —         |
| `status.shell_error`    | `Mearachd slige na h-aplacaid: {error}`         | —       | —         |
| `doc.untitled`          | `gun tiotal`                                    | —       | —         |

### Hebrew (`he`)

Hebrew uses modern formal written register. Imperative labels conventionally
use the masculine singular form in Microsoft software; this is a default, not
an assumption about the reader. Prefer a passive or impersonal construction
where it is natural, and record an inclusive-language review before changing
the address form.

The catalogue is logical-order right-to-left text. `קו מתאר` is the outline
paint and `מילוי` the fill. `שגיאת ממשק האפליקציה` names the application shell
rather than a terminal.

Source: [he.rs](../src/i18n/catalog/locales/he.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 19: Hebrew terminology

| title                   | preferred                       | allowed | forbidden |
| ----------------------- | ------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `ציור`                          | —       | —         |
| `tool_mode.manipulate`  | `עריכה`                         | —       | —         |
| `edge_mode.bezier_auto` | `בזייה (אוטומטי)`               | —       | —         |
| `chrome.file.save`      | `שמור`                          | —       | —         |
| `chrome.edit.undo`      | `בטל`                           | —       | —         |
| `chrome.edit.redo`      | `בצע שוב`                       | —       | —         |
| `status.snap_grid`      | `הצמד לרשת`                     | —       | —         |
| `align.centre`          | `יישר למרכז`                    | —       | —         |
| `align.middle`          | `יישר לאמצע אנכית`              | —       | —         |
| `style.stroke`          | `קו מתאר`                       | —       | —         |
| `style.fill`            | `מילוי`                         | —       | —         |
| `status.shell_error`    | `שגיאת ממשק האפליקציה: {error}` | —       | —         |
| `doc.untitled`          | `ללא שם`                        | —       | —         |

### Hindi (`hi`)

Hindi uses the formal `आप` in sentences and verb-final word order. Technical
vocabulary often keeps English loans in Latin script; the draft uses Devanagari
where a settled term exists and keeps `Shell` as a technical loan. The
imperative forms used here do not mark the addressee's gender.

`स्ट्रोक` and `भरण` are the graphics terms. `ऐप्लिकेशन शेल त्रुटि` names the
application shell rather than a terminal. `ज़ूम` is the established loan for zoom
and carries the nukta.

Source: [hi.rs](../src/i18n/catalog/locales/hi.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 20: Hindi terminology

| title                   | preferred                  | allowed | forbidden |
| ----------------------- | -------------------------- | ------- | --------- |
| `tool_mode.draw`        | `आरेखित करें`                 | —       | —         |
| `tool_mode.manipulate`  | `संशोधित करें`                | —       | —         |
| `edge_mode.bezier_auto` | `बेज़ियर (स्वचालित)`          | —       | —         |
| `chrome.file.save`      | `सहेजें`                      | —       | —         |
| `chrome.edit.undo`      | `पूर्ववत करें`                 | —       | —         |
| `chrome.edit.redo`      | `फिर से करें`                 | —       | —         |
| `status.snap_grid`      | `ग्रिड पर स्नैप करें`           | —       | —         |
| `align.centre`          | `मध्य संरेखित करें`             | —       | —         |
| `align.middle`          | `लंबवत मध्य संरेखित करें`        | —       | —         |
| `style.stroke`          | `स्ट्रोक`                    | —       | —         |
| `style.fill`            | `भरण`                      | —       | —         |
| `status.shell_error`    | `ऐप्लिकेशन शेल त्रुटि: {error}` | —       | —         |
| `doc.untitled`          | `शीर्षकहीन`                 | —       | —         |

### Hungarian (`hu`)

Hungarian software convention uses the formal `Ön` in sentences and noun or
infinitive forms for actions. Hungarian does not inflect a noun for plural
after a numeral, but the current catalogue has no counts. Compounds are written
as one word where established.

`Körvonal` is the outline paint and `Kitöltés` the fill. `Alkalmazáshéj-hiba`
names the application shell rather than a terminal.

Source: [hu.rs](../src/i18n/catalog/locales/hu.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 21: Hungarian terminology

| title                   | preferred                     | allowed | forbidden |
| ----------------------- | ----------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Rajzolás`                    | —       | —         |
| `tool_mode.manipulate`  | `Kezelés`                     | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automatikus)`        | —       | —         |
| `chrome.file.save`      | `Mentés`                      | —       | —         |
| `chrome.edit.undo`      | `Visszavonás`                 | —       | —         |
| `chrome.edit.redo`      | `Újra`                        | —       | —         |
| `status.snap_grid`      | `Illesztés a rácsra`          | —       | —         |
| `align.centre`          | `Középre igazítás`            | —       | —         |
| `align.middle`          | `Függőleges középre igazítás` | —       | —         |
| `style.stroke`          | `Körvonal`                    | —       | —         |
| `style.fill`            | `Kitöltés`                    | —       | —         |
| `status.shell_error`    | `Alkalmazáshéj-hiba: {error}` | —       | —         |
| `doc.untitled`          | `névtelen`                    | —       | —         |

### Indonesian (`id`)

Indonesian uses the neutral formal `Anda` in sentences and imperative or noun
labels. There is no T–V distinction. Standard Indonesian spelling applies;
`Anda` is capitalized, ordinary nouns are not.

`Garis Tepi` is the draft outline term and `Isian` the fill.
`Kesalahan shell aplikasi` names the application shell rather than a terminal.

Source: [id.rs](../src/i18n/catalog/locales/id.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 22: Indonesian terminology

| title                   | preferred                           | allowed | forbidden |
| ----------------------- | ----------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Gambar`                            | —       | —         |
| `tool_mode.manipulate`  | `Manipulasi`                        | —       | —         |
| `edge_mode.bezier_auto` | `Bezier (otomatis)`                 | —       | —         |
| `chrome.file.save`      | `Simpan`                            | —       | —         |
| `chrome.edit.undo`      | `Urungkan`                          | —       | —         |
| `chrome.edit.redo`      | `Ulangi`                            | —       | —         |
| `status.snap_grid`      | `Rapatkan ke Kisi`                  | —       | —         |
| `align.centre`          | `Rata Tengah`                       | —       | —         |
| `align.middle`          | `Rata Tengah Vertikal`              | —       | —         |
| `style.stroke`          | `Garis Tepi`                        | —       | —         |
| `style.fill`            | `Isian`                             | —       | —         |
| `status.shell_error`    | `Kesalahan shell aplikasi: {error}` | —       | —         |
| `doc.untitled`          | `tanpa judul`                       | —       | —         |

### Italian (`it`)

Italian software convention in professional tools increasingly uses the informal
`tu`; this draft follows that convention for direct instructions and uses noun
labels for buttons. A reviewer who prefers the formal `Lei` must change the
whole catalogue consistently and record the decision here.

`Contorno` and `Riempimento` are the graphics terms. `Errore dell’interfaccia`
names the application shell rather than a terminal.

Source: [it.rs](../src/i18n/catalog/locales/it.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 23: Italian terminology

| title                   | preferred                          | allowed | forbidden |
| ----------------------- | ---------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Disegna`                          | —       | —         |
| `tool_mode.manipulate`  | `Modifica`                         | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automatico)`              | —       | —         |
| `chrome.file.save`      | `Salva`                            | —       | —         |
| `chrome.edit.undo`      | `Annulla`                          | —       | —         |
| `chrome.edit.redo`      | `Ripeti`                           | —       | —         |
| `status.snap_grid`      | `Aggancia alla griglia`            | —       | —         |
| `align.centre`          | `Allinea al centro`                | —       | —         |
| `align.middle`          | `Allinea al centro verticalmente`  | —       | —         |
| `style.stroke`          | `Contorno`                         | —       | —         |
| `style.fill`            | `Riempimento`                      | —       | —         |
| `status.shell_error`    | `Errore dell’interfaccia: {error}` | —       | —         |
| `doc.untitled`          | `senza titolo`                     | —       | —         |

### Japanese (`ja`)

Japanese uses the polite です・ます register in sentences and noun or verb-stem
forms for labels. Avoid humble or exalted honorifics. There is no space between
Japanese text and Japanese punctuation; a space before a Latin placeholder is
acceptable for readability.

`線` is the draft stroke term and `塗り` the fill. `線` also means "line", so a
reviewer should confirm it does not collide with the line edge mode in context.
`アプリケーションシェルエラー` names the application shell rather than a
terminal.

Source: [ja.rs](../src/i18n/catalog/locales/ja.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 24: Japanese terminology

| title                   | preferred                               | allowed | forbidden |
| ----------------------- | --------------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `描画`                                  | —       | —         |
| `tool_mode.manipulate`  | `操作`                                  | —       | —         |
| `edge_mode.bezier_auto` | `ベジェ (自動)`                         | —       | —         |
| `chrome.file.save`      | `保存`                                  | —       | —         |
| `chrome.edit.undo`      | `元に戻す`                              | —       | —         |
| `chrome.edit.redo`      | `やり直す`                              | —       | —         |
| `status.snap_grid`      | `グリッドにスナップ`                    | —       | —         |
| `align.centre`          | `中央揃え`                              | —       | —         |
| `align.middle`          | `上下中央揃え`                          | —       | —         |
| `style.stroke`          | `線`                                    | —       | —         |
| `style.fill`            | `塗り`                                  | —       | —         |
| `status.shell_error`    | `アプリケーションシェルエラー: {error}` | —       | —         |
| `doc.untitled`          | `無題`                                  | —       | —         |

### Korean (`ko`)

Korean uses the polite 합니다 register in sentences and noun or verb-stem forms
for labels. Avoid humble or exalted honorifics. Standard Korean spacing
applies; Latin product names are kept as written.

`직선` is the line edge mode and `선` the stroke paint, so the two concepts
stay distinct. `채우기` is the fill. `애플리케이션 셸 오류` names the
application shell rather than a terminal.

Source: [ko.rs](../src/i18n/catalog/locales/ko.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 25: Korean terminology

| title                   | preferred                       | allowed | forbidden |
| ----------------------- | ------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `그리기`                        | —       | —         |
| `tool_mode.manipulate`  | `조작`                          | —       | —         |
| `edge_mode.bezier_auto` | `베지어 (자동)`                 | —       | —         |
| `chrome.file.save`      | `저장`                          | —       | —         |
| `chrome.edit.undo`      | `실행 취소`                     | —       | —         |
| `chrome.edit.redo`      | `다시 실행`                     | —       | —         |
| `status.snap_grid`      | `눈금선에 스냅`                 | —       | —         |
| `align.centre`          | `가운데 정렬`                   | —       | —         |
| `align.middle`          | `세로 가운데 정렬`              | —       | —         |
| `style.stroke`          | `선`                            | —       | —         |
| `style.fill`            | `채우기`                        | —       | —         |
| `status.shell_error`    | `애플리케이션 셸 오류: {error}` | —       | —         |
| `doc.untitled`          | `제목 없음`                     | —       | —         |

### Norwegian Bokmål (`nb`)

Norwegian Bokmål uses the informal singular `du` and infinitive labels such as
`Lagre` and `Åpne`. There is no T–V distinction in modern usage. Compounds are
written as one word.

`Kontur` is the outline paint and `Fyll` the fill. `Feil i programskallet`
names the application shell rather than a terminal.

Source: [nb.rs](../src/i18n/catalog/locales/nb.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 26: Norwegian Bokmål terminology

| title                   | preferred                        | allowed | forbidden |
| ----------------------- | -------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Tegn`                           | —       | —         |
| `tool_mode.manipulate`  | `Rediger`                        | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automatisk)`            | —       | —         |
| `chrome.file.save`      | `Lagre`                          | —       | —         |
| `chrome.edit.undo`      | `Angre`                          | —       | —         |
| `chrome.edit.redo`      | `Gjør om`                        | —       | —         |
| `status.snap_grid`      | `Fest til rutenettet`            | —       | —         |
| `align.centre`          | `Midtjuster`                     | —       | —         |
| `align.middle`          | `Midtjuster loddrett`            | —       | —         |
| `style.stroke`          | `Kontur`                         | —       | —         |
| `style.fill`            | `Fyll`                           | —       | —         |
| `status.shell_error`    | `Feil i programskallet: {error}` | —       | —         |
| `doc.untitled`          | `uten navn`                      | —       | —         |

### Dutch (`nl`)

Dutch software convention splits between formal `u` and informal `je`. This
draft uses the formal `u` where a sentence needs a pronoun and imperative or
infinitive labels otherwise. A reviewer decision to switch to `je` must change
the whole catalogue consistently.

`Omtrek` is the outline paint and `Vulling` the fill. `Fout in programmaschil`
names the application shell; `Shell-fout` is an accepted technical alternative,
but `Terminalfout` is forbidden because it changes the meaning.

Source: [nl.rs](../src/i18n/catalog/locales/nl.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 27: Dutch terminology

| title                   | preferred                         | allowed      | forbidden      |
| ----------------------- | --------------------------------- | ------------ | -------------- |
| `tool_mode.draw`        | `Tekenen`                         | —            | —              |
| `tool_mode.manipulate`  | `Bewerken`                        | —            | —              |
| `edge_mode.bezier_auto` | `Bézier (automatisch)`            | —            | —              |
| `chrome.file.save`      | `Opslaan`                         | —            | —              |
| `chrome.edit.undo`      | `Ongedaan maken`                  | —            | —              |
| `chrome.edit.redo`      | `Opnieuw`                         | —            | —              |
| `status.snap_grid`      | `Vastzetten aan raster`           | —            | —              |
| `align.centre`          | `Centreren`                       | —            | —              |
| `align.middle`          | `Midden uitlijnen`                | —            | —              |
| `style.stroke`          | `Omtrek`                          | —            | —              |
| `style.fill`            | `Vulling`                         | —            | —              |
| `status.shell_error`    | `Fout in programmaschil: {error}` | `Shell-fout` | `Terminalfout` |
| `doc.untitled`          | `zonder titel`                    | —            | —              |

### Polish (`pl`)

Polish software convention uses impersonal or infinitive forms for actions such
as `Zapisz` and avoids direct `ty`. Where a sentence needs an addressee, use
the formal `Państwo` or an impersonal construction.

`Obrys` is the outline paint and `Wypełnienie` the fill.
`Błąd powłoki aplikacji` names the application shell; `powłoka` also means the
operating system shell, so the qualifier `aplikacji` is required.

Source: [pl.rs](../src/i18n/catalog/locales/pl.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 28: Polish terminology

| title                   | preferred                         | allowed | forbidden |
| ----------------------- | --------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Rysuj`                           | —       | —         |
| `tool_mode.manipulate`  | `Edytuj`                          | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automatyczny)`           | —       | —         |
| `chrome.file.save`      | `Zapisz`                          | —       | —         |
| `chrome.edit.undo`      | `Cofnij`                          | —       | —         |
| `chrome.edit.redo`      | `Ponów`                           | —       | —         |
| `status.snap_grid`      | `Przyciągaj do siatki`            | —       | —         |
| `align.centre`          | `Wyrównaj do środka`              | —       | —         |
| `align.middle`          | `Wyrównaj do środka w pionie`     | —       | —         |
| `style.stroke`          | `Obrys`                           | —       | —         |
| `style.fill`            | `Wypełnienie`                     | —       | —         |
| `status.shell_error`    | `Błąd powłoki aplikacji: {error}` | —       | —         |
| `doc.untitled`          | `bez nazwy`                       | —       | —         |

### Portuguese, Brazil (`pt-BR`)

Brazilian Portuguese uses `você` and Brazilian vocabulary such as `Salvar`,
`Configurações`, and `tela`. Do not substitute European forms. `Traço` and
`Preenchimento` are the graphics terms.

`Erro do shell do aplicativo` names the application shell rather than a
terminal. `Guardar` is the European verb for Save and is forbidden in this tag.

Source: [pt_br.rs](../src/i18n/catalog/locales/pt_br.rs). The catalogue values
are machine-drafted and native-speaker review is pending.

Table 29: Portuguese, Brazil terminology

| title                   | preferred                              | allowed | forbidden |
| ----------------------- | -------------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Desenhar`                             | —       | —         |
| `tool_mode.manipulate`  | `Manipular`                            | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automático)`                  | —       | —         |
| `chrome.file.save`      | `Salvar`                               | —       | `Guardar` |
| `chrome.edit.undo`      | `Desfazer`                             | —       | —         |
| `chrome.edit.redo`      | `Refazer`                              | —       | —         |
| `status.snap_grid`      | `Alinhar à grade`                      | —       | —         |
| `align.centre`          | `Centralizar`                          | —       | —         |
| `align.middle`          | `Alinhar ao meio`                      | —       | —         |
| `style.stroke`          | `Traço`                                | —       | —         |
| `style.fill`            | `Preenchimento`                        | —       | —         |
| `status.shell_error`    | `Erro do shell do aplicativo: {error}` | —       | —         |
| `doc.untitled`          | `sem título`                           | —       | —         |

### Portuguese, Portugal (`pt-PT`)

European Portuguese avoids direct `você` in software, using infinitive or
impersonal constructions, and prefers European vocabulary such as `Guardar`,
`Definições`, `ecrã`, and `grelha`. Do not substitute Brazilian forms.

`Traço` and `Preenchimento` are the graphics terms.
`Erro da interface da aplicação` names the application shell rather than a
terminal. `Salvar` is the Brazilian verb for Save and is forbidden in this tag.

Source: [pt_pt.rs](../src/i18n/catalog/locales/pt_pt.rs). The catalogue values
are machine-drafted and native-speaker review is pending.

Table 30: Portuguese, Portugal terminology

| title                   | preferred                                 | allowed | forbidden |
| ----------------------- | ----------------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Desenhar`                                | —       | —         |
| `tool_mode.manipulate`  | `Manipular`                               | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automático)`                     | —       | —         |
| `chrome.file.save`      | `Guardar`                                 | —       | `Salvar`  |
| `chrome.edit.undo`      | `Anular`                                  | —       | —         |
| `chrome.edit.redo`      | `Refazer`                                 | —       | —         |
| `status.snap_grid`      | `Ajustar à grelha`                        | —       | —         |
| `align.centre`          | `Centrar`                                 | —       | —         |
| `align.middle`          | `Alinhar ao meio`                         | —       | —         |
| `style.stroke`          | `Traço`                                   | —       | —         |
| `style.fill`            | `Preenchimento`                           | —       | —         |
| `status.shell_error`    | `Erro da interface da aplicação: {error}` | —       | —         |
| `doc.untitled`          | `sem título`                              | —       | —         |

### Romanian (`ro`)

Romanian uses the formal `dumneavoastră` in sentences and noun or infinitive
forms for actions. Diacritics are part of the orthography and must not be
stripped.

`Contur` is the outline paint and `Umplere` the fill.
`Eroare a interfeței aplicației` names the application shell rather than a
terminal.

Source: [ro.rs](../src/i18n/catalog/locales/ro.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 31: Romanian terminology

| title                   | preferred                                 | allowed | forbidden |
| ----------------------- | ----------------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Desenare`                                | —       | —         |
| `tool_mode.manipulate`  | `Manipulare`                              | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automat)`                        | —       | —         |
| `chrome.file.save`      | `Salvare`                                 | —       | —         |
| `chrome.edit.undo`      | `Anulare`                                 | —       | —         |
| `chrome.edit.redo`      | `Refacere`                                | —       | —         |
| `status.snap_grid`      | `Fixare la grilă`                         | —       | —         |
| `align.centre`          | `Aliniere la centru`                      | —       | —         |
| `align.middle`          | `Aliniere la mijloc pe verticală`         | —       | —         |
| `style.stroke`          | `Contur`                                  | —       | —         |
| `style.fill`            | `Umplere`                                 | —       | —         |
| `status.shell_error`    | `Eroare a interfeței aplicației: {error}` | —       | —         |
| `doc.untitled`          | `fără titlu`                              | —       | —         |

### Russian (`ru`)

Russian uses the formal `вы` in sentences and infinitive or noun forms for
labels. Cyrillic is used throughout; product names and placeholders stay in
Latin script.

`Обводка` is the outline paint and `Заливка` the fill.
`Ошибка оболочки приложения` names the application shell rather than a terminal.

Source: [ru.rs](../src/i18n/catalog/locales/ru.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 32: Russian terminology

| title                   | preferred                             | allowed | forbidden |
| ----------------------- | ------------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Рисование`                           | —       | —         |
| `tool_mode.manipulate`  | `Редактирование`                      | —       | —         |
| `edge_mode.bezier_auto` | `Безье (авто)`                        | —       | —         |
| `chrome.file.save`      | `Сохранить`                           | —       | —         |
| `chrome.edit.undo`      | `Отменить`                            | —       | —         |
| `chrome.edit.redo`      | `Повторить`                           | —       | —         |
| `status.snap_grid`      | `Привязать к сетке`                   | —       | —         |
| `align.centre`          | `Выровнять по центру`                 | —       | —         |
| `align.middle`          | `Выровнять по середине`               | —       | —         |
| `style.stroke`          | `Обводка`                             | —       | —         |
| `style.fill`            | `Заливка`                             | —       | —         |
| `status.shell_error`    | `Ошибка оболочки приложения: {error}` | —       | —         |
| `doc.untitled`          | `без названия`                        | —       | —         |

### Swedish (`sv`)

Swedish uses the informal singular `du` and imperative labels such as `Spara`
and `Öppna`. There is no T–V distinction in modern usage. Compounds are written
as one word.

`Kontur` is the outline paint and `Fyllning` the fill. `Fel i programskalet`
names the application shell rather than a terminal.

Source: [sv.rs](../src/i18n/catalog/locales/sv.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 33: Swedish terminology

| title                   | preferred                      | allowed | forbidden |
| ----------------------- | ------------------------------ | ------- | --------- |
| `tool_mode.draw`        | `Rita`                         | —       | —         |
| `tool_mode.manipulate`  | `Redigera`                     | —       | —         |
| `edge_mode.bezier_auto` | `Bézier (automatisk)`          | —       | —         |
| `chrome.file.save`      | `Spara`                        | —       | —         |
| `chrome.edit.undo`      | `Ångra`                        | —       | —         |
| `chrome.edit.redo`      | `Gör om`                       | —       | —         |
| `status.snap_grid`      | `Fäst vid rutnätet`            | —       | —         |
| `align.centre`          | `Centrera`                     | —       | —         |
| `align.middle`          | `Justera mitten`               | —       | —         |
| `style.stroke`          | `Kontur`                       | —       | —         |
| `style.fill`            | `Fyllning`                     | —       | —         |
| `status.shell_error`    | `Fel i programskalet: {error}` | —       | —         |
| `doc.untitled`          | `namnlös`                      | —       | —         |

### Thai (`th`)

Thai uses a formal-neutral register without sentence-final polite particles in
UI labels. Thai does not put spaces between words; spaces appear only between
clauses or around Latin text.

`เส้นขอบ` is the outline paint and `เติมสี` the fill. `ข้อผิดพลาดของเชลล์ แอปพลิเคชัน`
names the application shell rather than a terminal.

Source: [th.rs](../src/i18n/catalog/locales/th.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 34: Thai terminology

| title                   | preferred                           | allowed | forbidden |
| ----------------------- | ----------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `วาด`                               | —       | —         |
| `tool_mode.manipulate`  | `จัดการ`                             | —       | —         |
| `edge_mode.bezier_auto` | `เบซิเยร์ (อัตโนมัติ)`                   | —       | —         |
| `chrome.file.save`      | `บันทึก`                              | —       | —         |
| `chrome.edit.undo`      | `เลิกทำ`                             | —       | —         |
| `chrome.edit.redo`      | `ทำซ้ำ`                              | —       | —         |
| `status.snap_grid`      | `ดูดติดตาราง`                         | —       | —         |
| `align.centre`          | `จัดกึ่งกลาง`                          | —       | —         |
| `align.middle`          | `จัดกึ่งกลางแนวตั้ง`                     | —       | —         |
| `style.stroke`          | `เส้นขอบ`                            | —       | —         |
| `style.fill`            | `เติมสี`                              | —       | —         |
| `status.shell_error`    | `ข้อผิดพลาดของเชลล์แอปพลิเคชัน: {error}` | —       | —         |
| `doc.untitled`          | `ไม่มีชื่อ`                             | —       | —         |

### Turkish (`tr`)

Turkish software convention uses the imperative second-person singular for
actions such as `Kaydet` and `Aç`, and avoids honorifics. Vowel harmony and
consonant assimilation apply to loan words; product names stay unchanged. The
dotted and dotless i distinction (`İ`/`ı`) must be preserved.

`Kontur` is the outline paint and `Dolgu` the fill. `Uygulama kabuğu hatası`
names the application shell rather than a terminal.

Source: [tr.rs](../src/i18n/catalog/locales/tr.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 35: Turkish terminology

| title                   | preferred                         | allowed | forbidden |
| ----------------------- | --------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Çiz`                             | —       | —         |
| `tool_mode.manipulate`  | `Düzenle`                         | —       | —         |
| `edge_mode.bezier_auto` | `Bezier (otomatik)`               | —       | —         |
| `chrome.file.save`      | `Kaydet`                          | —       | —         |
| `chrome.edit.undo`      | `Geri al`                         | —       | —         |
| `chrome.edit.redo`      | `Yinele`                          | —       | —         |
| `status.snap_grid`      | `Izgaraya yapıştır`               | —       | —         |
| `align.centre`          | `Ortaya hizala`                   | —       | —         |
| `align.middle`          | `Dikey ortaya hizala`             | —       | —         |
| `style.stroke`          | `Kontur`                          | —       | —         |
| `style.fill`            | `Dolgu`                           | —       | —         |
| `status.shell_error`    | `Uygulama kabuğu hatası: {error}` | —       | —         |
| `doc.untitled`          | `adsız`                           | —       | —         |

### Ukrainian (`uk`)

Ukrainian uses the formal `ви` in sentences and infinitive or noun forms for
labels. Use Ukrainian vocabulary and orthography, not Russian equivalents. The
apostrophe in `прив’язати` is orthographic.

`Обведення` is the outline paint and `Заливка` the fill.
`Помилка оболонки застосунку` names the application shell rather than a
terminal.

Source: [uk.rs](../src/i18n/catalog/locales/uk.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 36: Ukrainian terminology

| title                   | preferred                              | allowed | forbidden |
| ----------------------- | -------------------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Малювання`                            | —       | —         |
| `tool_mode.manipulate`  | `Редагування`                          | —       | —         |
| `edge_mode.bezier_auto` | `Безьє (авто)`                         | —       | —         |
| `chrome.file.save`      | `Зберегти`                             | —       | —         |
| `chrome.edit.undo`      | `Скасувати`                            | —       | —         |
| `chrome.edit.redo`      | `Повторити`                            | —       | —         |
| `status.snap_grid`      | `Прив’язати до сітки`                  | —       | —         |
| `align.centre`          | `Вирівняти по центру`                  | —       | —         |
| `align.middle`          | `Вирівняти посередині`                 | —       | —         |
| `style.stroke`          | `Обведення`                            | —       | —         |
| `style.fill`            | `Заливка`                              | —       | —         |
| `status.shell_error`    | `Помилка оболонки застосунку: {error}` | —       | —         |
| `doc.untitled`          | `без назви`                            | —       | —         |

### Vietnamese (`vi`)

Vietnamese uses the neutral `bạn` where a pronoun is needed and verb-first
labels. There is no T–V distinction of the European kind. Diacritics are part
of the orthography and must not be stripped.

`Nét viền` is the outline paint and `Tô màu` the fill. `Lỗi vỏ ứng dụng` names
the application shell rather than a terminal.

Source: [vi.rs](../src/i18n/catalog/locales/vi.rs). The catalogue values are
machine-drafted and native-speaker review is pending.

Table 37: Vietnamese terminology

| title                   | preferred                  | allowed | forbidden |
| ----------------------- | -------------------------- | ------- | --------- |
| `tool_mode.draw`        | `Vẽ`                       | —       | —         |
| `tool_mode.manipulate`  | `Thao tác`                 | —       | —         |
| `edge_mode.bezier_auto` | `Bezier (tự động)`         | —       | —         |
| `chrome.file.save`      | `Lưu`                      | —       | —         |
| `chrome.edit.undo`      | `Hoàn tác`                 | —       | —         |
| `chrome.edit.redo`      | `Làm lại`                  | —       | —         |
| `status.snap_grid`      | `Bám dính lưới`            | —       | —         |
| `align.centre`          | `Căn giữa`                 | —       | —         |
| `align.middle`          | `Căn giữa theo chiều dọc`  | —       | —         |
| `style.stroke`          | `Nét viền`                 | —       | —         |
| `style.fill`            | `Tô màu`                   | —       | —         |
| `status.shell_error`    | `Lỗi vỏ ứng dụng: {error}` | —       | —         |
| `doc.untitled`          | `không có tiêu đề`         | —       | —         |

### Chinese, Simplified (`zh-Hans`)

Simplified Chinese uses concise noun or verb-object labels and full-width
punctuation in sentences. There is no address form. Mainland terminology is
preferred: `设置`, `保存`, `撤销`. Do not use Traditional forms.

`描边` is the outline paint and `填充` the fill. `应用程序 Shell 错误` names
the application shell rather than a terminal. `取消復原` is the Traditional
redo convention and is forbidden in this tag.

Source: [zh_hans.rs](../src/i18n/catalog/locales/zh_hans.rs). The catalogue
values are machine-drafted and native-speaker review is pending.

Table 38: Chinese, Simplified terminology

| title                   | preferred                      | allowed | forbidden  |
| ----------------------- | ------------------------------ | ------- | ---------- |
| `tool_mode.draw`        | `绘制`                         | —       | —          |
| `tool_mode.manipulate`  | `操作`                         | —       | —          |
| `edge_mode.bezier_auto` | `贝塞尔（自动）`               | —       | —          |
| `chrome.file.save`      | `保存`                         | —       | —          |
| `chrome.edit.undo`      | `撤销`                         | —       | —          |
| `chrome.edit.redo`      | `重做`                         | —       | `取消復原` |
| `status.snap_grid`      | `对齐网格`                     | —       | —          |
| `align.centre`          | `居中对齐`                     | —       | —          |
| `align.middle`          | `垂直居中对齐`                 | —       | —          |
| `style.stroke`          | `描边`                         | —       | —          |
| `style.fill`            | `填充`                         | —       | —          |
| `status.shell_error`    | `应用程序 Shell 错误：{error}` | —       | —          |
| `doc.untitled`          | `无标题`                       | —       | —          |

### Chinese, Traditional (`zh-Hant`)

Traditional Chinese uses Taiwan convention: `設定`, `儲存`, `視窗`, and
`功能表`. There is no address form. Do not use Simplified forms or mainland
vocabulary.

`筆畫` is the outline paint and `填色` the fill. `應用程式 Shell 錯誤` names
the application shell rather than a terminal. `新增` is the Taiwan convention
for New; `新建` is the mainland form and is forbidden in this tag.

Source: [zh_hant.rs](../src/i18n/catalog/locales/zh_hant.rs). The catalogue
values are machine-drafted and native-speaker review is pending.

Table 39: Chinese, Traditional terminology

| title                   | preferred                      | allowed | forbidden |
| ----------------------- | ------------------------------ | ------- | --------- |
| `tool_mode.draw`        | `繪製`                         | —       | —         |
| `tool_mode.manipulate`  | `操作`                         | —       | —         |
| `edge_mode.bezier_auto` | `貝茲（自動）`                 | —       | —         |
| `chrome.file.save`      | `儲存`                         | —       | —         |
| `chrome.edit.undo`      | `復原`                         | —       | —         |
| `chrome.edit.redo`      | `取消復原`                     | —       | —         |
| `status.snap_grid`      | `對齊格線`                     | —       | —         |
| `align.centre`          | `置中對齊`                     | —       | —         |
| `align.middle`          | `垂直置中對齊`                 | —       | —         |
| `style.stroke`          | `筆畫`                         | —       | —         |
| `style.fill`            | `填色`                         | —       | —         |
| `status.shell_error`    | `應用程式 Shell 錯誤：{error}` | —       | —         |
| `doc.untitled`          | `未命名`                       | —       | —         |

## Maintenance

A terminology change is a three-part change:

1. Update the locale module in `src/i18n/catalog/locales/` and rerun the
   catalogue tests.
2. Update the locale table in this glossary and, where the change reflects a
   new source concept, the relevant source table.
3. Update any companion text in the
   [localization style guide](localization-styleguide.md) or
   [translator guide](translators-guide.md) that names the term.

Do not rewrite a catalogue under a documentation-only change. A proposed term
that has no catalogue value and no reviewer decision belongs in the locale
prose as an open question, not in the `preferred` column.

When a new locale is added, add its section here in the same change that
registers the catalogue. A locale with no reviewed terminology still needs a
register note and an explicit statement of what remains unverified.
