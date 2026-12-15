//! Contract for the `CodeScene` string-heavy exemptions in this repository.
//!
//! ADR 0007 records why the workflow-contract modules that decode YAML, Make,
//! shell and argv text are exempted from `String Heavy Function Arguments`, and
//! why a genuine parse boundary must instead gain a validating newtype. These
//! tests keep the exemption set exact, documented and free of inline
//! directives, so widening it needs an explicit source change rather than a
//! quiet edit to the rule file.

use std::collections::{BTreeMap, BTreeSet};

use camino::Utf8Path;
use cap_std::{ambient_authority, fs_utf8::Dir};
use serde_json::{Value, json};

/// The tracked `CodeScene` rule file.
const RULES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/.codescene/code-health-rules.json"
));

/// The single rule this repository overrides.
const RULE: &str = "String Heavy Function Arguments";

/// The decision record every exemption must be recorded in.
const DECISION_RECORD: &str = "docs/adrs/adr-0007-codescene-string-heavy-parser-boundaries.md";

/// The disposition Table 1 uses for an authorized exact-path exemption.
const EXEMPTION: &str = "exact-path rule";

/// The exact paths authorized by ADR 0007.
///
/// Adding or removing a path means changing the decision record and this list
/// together; the rule file alone is not sufficient.
const EXEMPT_PATHS: [&str; 8] = [
    "tests/build_standard/ci_reachability.rs",
    "tests/build_standard/ci_reachability_make_source.rs",
    "tests/build_standard/ci_reachability_make_source_controls.rs",
    "tests/build_standard/ci_reachability_make_tests.rs",
    "tests/build_standard/ci_reachability_make_tools.rs",
    "tests/build_standard/ci_reachability_make_trace.rs",
    "tests/build_standard/ci_reachability_make_python_routes.rs",
    "tests/build_standard/ci_reachability_workflows_tests.rs",
];

/// Mutation cases that exercise the document-level guards.
#[path = "codescene_rules_mutations.rs"]
mod mutations;

/// Opens the repository root through the capability boundary used by tests.
fn project_directory() -> Result<Dir, String> {
    Dir::open_ambient_dir(env!("CARGO_MANIFEST_DIR"), ambient_authority())
        .map_err(|error| format!("opening the project capability: {error}"))
}

/// Parses the rule file, failing with the parser error when it is malformed.
fn rule_document() -> Result<Value, String> {
    serde_json::from_str(RULES)
        .map_err(|error| format!("the CodeScene rule file is not valid JSON: {error}"))
}

/// Returns one required string field of a JSON object.
fn string_field<'value>(object: &'value Value, name: &str) -> Result<&'value str, String> {
    object
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("rule set is missing the string field `{name}`: {object}"))
}

/// Returns the rule sets as an array, rejecting any other shape.
fn rule_sets(document: &Value) -> Result<&[Value], String> {
    document
        .get("rule_sets")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| "the CodeScene rule file has no `rule_sets` array".to_owned())
}

/// Requires one exact repository-relative path with no glob metacharacter.
fn exact_path(rule_set: &Value) -> Result<&str, String> {
    let path = string_field(rule_set, "matching_content_path")?;
    if path.is_empty() || path.chars().any(|character| "*?[]{}".contains(character)) {
        return Err(format!(
            "`matching_content_path` must be one exact path, not a glob: {path}"
        ));
    }
    let is_rust_file = Utf8Path::new(path)
        .extension()
        .is_some_and(|file_extension| file_extension.eq_ignore_ascii_case("rs"));
    if !path.starts_with("tests/build_standard/") || !is_rust_file {
        return Err(format!(
            "`matching_content_path` must name a workflow-contract Rust file: {path}"
        ));
    }
    Ok(path)
}

/// Requires a non-empty rationale that cites the governing issue.
fn rationale(rule_set: &Value, path: &str) -> Result<(), String> {
    let document = string_field(rule_set, "matching_content_path_doc")?;
    if document.trim().is_empty() || !document.contains("#257") {
        return Err(format!(
            "the rationale for {path} must be non-empty and cite issue #257"
        ));
    }
    Ok(())
}

/// Requires exactly one override of [`RULE`] at zero weight and no thresholds.
fn only_rule_override(rule_set: &Value, path: &str) -> Result<(), String> {
    let overrides = rule_set
        .get("rules")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{path} has no `rules` array"))?;
    if overrides.len() != 1 {
        return Err(format!(
            "{path} must override exactly one rule, found {}",
            overrides.len()
        ));
    }
    let rule = overrides
        .first()
        .ok_or_else(|| format!("{path} has an empty `rules` array"))?;
    if string_field(rule, "name")? != RULE {
        return Err(format!("{path} may override only `{RULE}`"));
    }
    let weight = rule
        .get("weight")
        .ok_or_else(|| format!("{path} has no rule weight"))?;
    if !is_zero_weight(weight) {
        return Err(format!(
            "{path} must disable `{RULE}` with weight 0.0, found {weight}"
        ));
    }
    match rule_set.get("thresholds") {
        None => {}
        Some(Value::Array(thresholds)) if thresholds.is_empty() => {}
        Some(Value::Array(_)) => {
            return Err(format!(
                "{path} must not override thresholds; ADR 0007 authorizes exact-path rule weights \
                 only"
            ));
        }
        Some(other) => {
            return Err(format!(
                "{path} has a `thresholds` field that is not an array: {other}"
            ));
        }
    }
    Ok(())
}

/// Reports whether a JSON weight disables the rule.
///
/// `CodeScene` accepts integer `0` and floating-point `0.0`, and `serde_json`
/// keeps those two spellings distinct in `Value` equality, so both must be
/// accepted while any non-numeric value is rejected.
fn is_zero_weight(weight: &Value) -> bool { *weight == json!(0) || *weight == json!(0.0) }

/// The usage note points readers at the decision and the developer guidance.
fn usage_document_reference(document: &Value) -> Result<(), String> {
    let usage = string_field(document, "usage")?;
    if !usage.contains("docs/developers-guide.md#codescene-string-heavy-arguments") {
        return Err(format!(
            "the rule file `usage` must link the developer guidance anchor, found: {usage}"
        ));
    }
    Ok(())
}

/// Validates the rule document and returns the exact path set it declares.
///
/// This is the document-only boundary: it checks the usage note, every rule
/// set, duplicate paths and the authorized path set without touching the
/// filesystem, so the guards can be exercised against mutated fixtures.
fn validated_paths(document: &Value) -> Result<BTreeSet<&str>, String> {
    usage_document_reference(document)?;
    let mut seen = BTreeSet::new();
    for rule_set in rule_sets(document)? {
        let path = exact_path(rule_set)?;
        rationale(rule_set, path)?;
        only_rule_override(rule_set, path)?;
        if !seen.insert(path) {
            return Err(format!("{path} is exempted more than once"));
        }
    }
    let expected: BTreeSet<&str> = EXEMPT_PATHS.into_iter().collect();
    if seen != expected {
        return Err(format!(
            "the rule file paths must match ADR 0007 exactly; expected {expected:?}, found \
             {seen:?}"
        ));
    }
    Ok(seen)
}

/// Every authorized module exists, so no exemption outlives its source.
///
/// The expected path set is compared exactly, so a new exemption cannot be
/// added to the rule file without updating ADR 0007 and this contract.
#[test]
fn rule_sets_are_exact_documented_and_authorized() -> Result<(), String> {
    let document = rule_document()?;
    let directory = project_directory()?;
    for path in validated_paths(&document)? {
        directory
            .read_to_string(path)
            .map_err(|error| format!("the exempt module {path} is not readable: {error}"))?;
    }
    Ok(())
}

/// ADR 0007's module dispositions, parsed once from its Table 1.
///
/// The table is the record, so a caller that wants to know how a module was
/// disposed reads this map rather than re-scanning prose. Parsing eagerly is
/// also what makes the table itself checkable: a row without a disposition
/// column fails to parse instead of being silently skipped, which is the
/// failure that let an exemption go unrecorded.
struct DecisionRecord<'record> {
    /// Module file name to its disposition, for every row Table 1 declares.
    dispositions: BTreeMap<&'record str, &'record str>,
}

impl<'record> DecisionRecord<'record> {
    /// Parses the disposition table out of `text`.
    ///
    /// Table 1 has a module column and a disposition column. Header and rule
    /// rows are skipped; a module row whose disposition cell is missing is an
    /// error, because the record would otherwise appear to say nothing.
    fn parse(text: &'record str) -> Result<Self, String> {
        let mut dispositions = BTreeMap::new();
        for line in text.lines() {
            let Some(module) = table_module(line) else {
                continue;
            };
            let disposition = line
                .split('|')
                .nth(3)
                .map(str::trim)
                .filter(|cell| !cell.is_empty())
                .ok_or_else(|| format!("ADR 0007 has no disposition column for {module}"))?;
            dispositions.insert(module, disposition);
        }
        if dispositions.is_empty() {
            return Err("ADR 0007 declares no Module and Disposition table".to_owned());
        }
        Ok(Self { dispositions })
    }

    /// Requires the record to give `path` the exempt disposition.
    ///
    /// A module the record mentions for another reason — measured as below the
    /// threshold, or repaired with newtypes — has no authorized exemption, so
    /// this rejects it instead of accepting the bare name.
    fn require_exemption_recorded(&self, path: &str) -> Result<(), String> {
        let Some(module) = path.rsplit('/').next() else {
            return Err(format!("{path} has no file name component"));
        };
        match self.dispositions.get(module) {
            Some(&disposition) if disposition == EXEMPTION => Ok(()),
            Some(&other) => Err(format!(
                "{path} is exempted but ADR 0007 records the disposition {other:?}, not \
                 {EXEMPTION:?}"
            )),
            None => Err(format!(
                "{path} is exempted but ADR 0007 never records a disposition for {module}"
            )),
        }
    }
}

/// Returns the module a disposition-table row declares, if `line` is one.
///
/// A row names its module in backticks in the first column; the header and the
/// alignment row use plain text there, so they yield `None`.
fn table_module(line: &str) -> Option<&str> {
    let cell = line.strip_prefix('|')?.split('|').next()?.trim();
    cell.strip_prefix('`')?.strip_suffix('`')
}

/// The decision record names every exempt module, so the set stays reviewable.
///
/// The rule file and this contract can be updated together while ADR 0007 still
/// describes a smaller set; a packaging change once added an exemption that way.
/// Recording each module's disposition is what makes a widened set reviewable as
/// a decision rather than as a config edit, so this guard fails both when a
/// module is absent from the record and when it is present without the exempt
/// disposition.
#[test]
fn decision_record_records_every_exempt_module() -> Result<(), String> {
    let directory = project_directory()?;
    let text = directory
        .read_to_string(DECISION_RECORD)
        .map_err(|error| format!("ADR 0007 is not readable: {error}"))?;
    let record = DecisionRecord::parse(&text)?;
    for path in EXEMPT_PATHS {
        record.require_exemption_recorded(path)?;
    }
    Ok(())
}

/// One exempt module's source, paired with the path a failure message names.
///
/// The pairing is not cosmetic: it lets the guard take one argument, and it is
/// what the rejecting case constructs, so a fixture can supply a module whose
/// text carries a directive without the guard needing a filesystem.
struct ModuleSource<'source> {
    /// The repository-relative module path.
    path: &'source str,
    /// The module's full text.
    text: &'source str,
}

impl<'source> ModuleSource<'source> {
    /// Wraps one module's path and text for the directive guard.
    const fn new(path: &'source str, text: &'source str) -> Self { Self { path, text } }

    /// Requires the module to carry no inline `CodeScene` directive.
    ///
    /// Reading supplied text rather than a path keeps the rule checkable
    /// against a fixture, so a mutation case can prove the guard rejects a
    /// directive instead of only observing that the real modules are clean.
    fn require_no_inline_directive(&self) -> Result<(), String> {
        if self.text.contains("@codescene") {
            return Err(format!(
                "{} carries an inline CodeScene directive; ADR 0007 authorizes exact-path rule \
                 weights only",
                self.path
            ));
        }
        Ok(())
    }
}

/// Exempt modules carry no inline directive, so the remedy stays config-only.
///
/// `String Heavy Function Arguments` is module-level, and `CodeScene` directives
/// apply only to function-level smells. A directive here would be an
/// unauthorized suppression that does not even target the reported factor.
#[test]
fn exempt_modules_carry_no_inline_directive() -> Result<(), String> {
    let directory = project_directory()?;
    for path in EXEMPT_PATHS {
        let text = directory
            .read_to_string(path)
            .map_err(|error| format!("the exempt module {path} is not readable: {error}"))?;
        ModuleSource::new(path, &text).require_no_inline_directive()?;
    }
    Ok(())
}
