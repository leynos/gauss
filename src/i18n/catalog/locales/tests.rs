//! Tests for the shipped locale catalogues.
//!
//! The tests enforce the catalogue contract described in
//! `docs/translators-guide.md`: every locale defines the source key set, keeps
//! the source placeholders, and resolves through the localizer.

use std::collections::BTreeSet;

use proptest::prelude::*;

use super::SHIPPED;
use crate::i18n::{Catalog, Locale, Localizer, MessageId};

/// BCP 47 tags that Gauss ships, as an independent test oracle.
///
/// This list deliberately duplicates the registry so that an accidental
/// addition or removal fails the suite instead of agreeing with itself.
const EXPECTED_SHIPPED_TAGS: &[&str] = &[
    "ar", "cs", "cy", "da", "de", "el", "en-US", "es-419", "es-ES", "fa", "fi", "fr", "gd", "he",
    "hi", "hu", "id", "it", "ja", "ko", "nb", "nl", "pl", "pt-BR", "pt-PT", "ro", "ru", "sv", "th",
    "tr", "uk", "vi", "zh-Hans", "zh-Hant",
];

/// Return the en-GB source catalogue under test.
fn source_catalog() -> Catalog { Catalog::default_en_gb() }

/// Check that every brace in `value` belongs to one balanced, non-nested pair.
fn validate_braces(value: &str) -> Result<(), &'static str> {
    let mut is_open = false;
    for character in value.chars() {
        match character {
            '{' if is_open => return Err("placeholders must not nest"),
            '{' => is_open = true,
            '}' if is_open => is_open = false,
            '}' => return Err("closing brace without an opening brace"),
            _ => {}
        }
    }
    if is_open {
        return Err("placeholder is missing a closing brace");
    }
    Ok(())
}

/// Extract the `{placeholder}` names from a message value.
///
/// The catalogue contract treats the braces as literal syntax, so a value with
/// an unbalanced brace, an empty name, or a nested placeholder is malformed.
/// Rejecting those shapes keeps a translation such as `{tool` from passing the
/// placeholder comparison as if it were `{tool}`.
fn placeholders(value: &str) -> Result<BTreeSet<&str>, &'static str> {
    validate_braces(value)?;
    let names: BTreeSet<&str> = value.split(['{', '}']).skip(1).step_by(2).collect();
    if names.iter().any(|name| name.is_empty()) {
        return Err("placeholder name is empty");
    }
    Ok(names)
}

#[test]
fn shipped_catalogues_match_the_expected_tags() {
    let tags: Vec<&str> = SHIPPED.iter().map(|(tag, _)| *tag).collect();
    assert_eq!(
        tags, EXPECTED_SHIPPED_TAGS,
        "shipped catalogue tags should match the independent tag oracle"
    );
}

#[test]
fn public_shipped_tags_match_the_registry() {
    assert_eq!(
        Catalog::shipped_tags(),
        EXPECTED_SHIPPED_TAGS,
        "Catalog::shipped_tags should expose the registry tags in order"
    );
}

#[test]
fn every_shipped_catalogue_matches_the_source_key_set() {
    let source = source_catalog();
    let mut source_keys: Vec<&str> = source.messages.keys().map(String::as_str).collect();
    source_keys.sort_unstable();

    for &(tag, entries) in SHIPPED {
        let mut keys: Vec<&str> = entries.iter().map(|(key, _)| *key).collect();
        keys.sort_unstable();
        let unique: BTreeSet<&str> = keys.iter().copied().collect();
        assert_eq!(
            unique.len(),
            keys.len(),
            "catalogue `{tag}` should not repeat a message key"
        );
        assert_eq!(
            keys, source_keys,
            "catalogue `{tag}` should define exactly the source keys"
        );
    }
}

#[test]
fn every_shipped_catalogue_preserves_source_placeholders() {
    let source = source_catalog();

    for &(tag, entries) in SHIPPED {
        for &(key, value) in entries {
            let Some(source_value) = source.get(&MessageId::from(key)) else {
                panic!("source catalogue should define `{key}`");
            };
            let source_placeholders = placeholders(source_value)
                .expect("source catalogue should use balanced placeholders");
            let catalogue_placeholders = match placeholders(value) {
                Ok(names) => names,
                Err(error) => {
                    panic!("catalogue `{tag}` has malformed placeholders in `{key}`: {error}")
                }
            };
            assert_eq!(
                catalogue_placeholders, source_placeholders,
                "catalogue `{tag}` should preserve the placeholders of `{key}`"
            );
        }
    }
}

#[test]
fn placeholders_reject_incomplete_brace_syntax() {
    let reordered =
        placeholders("{edge} then {tool}").expect("reordered placeholders should be valid");
    assert_eq!(
        reordered,
        BTreeSet::from(["edge", "tool"]),
        "reordered placeholders should retain their names"
    );

    assert!(
        placeholders("{tool").is_err(),
        "an opening brace without a closing brace should be rejected"
    );
    assert!(
        placeholders("tool}").is_err(),
        "a closing brace without an opening brace should be rejected"
    );
    assert!(
        placeholders("{}").is_err(),
        "an empty placeholder name should be rejected"
    );
    assert!(
        placeholders("{tool{edge}}").is_err(),
        "nested placeholders should be rejected"
    );
}

#[test]
fn non_source_catalogues_translate_the_draw_label() {
    let source = source_catalog();
    let source_draw = source
        .get(&MessageId::tool_mode_draw())
        .expect("source catalogue should define tool_mode.draw");

    for &(tag, entries) in SHIPPED {
        if tag == "en-US" {
            continue;
        }
        let catalog = Catalog::from_entries(entries);
        let draw = catalog
            .get(&MessageId::tool_mode_draw())
            .expect("catalogue should define tool_mode.draw");
        assert_ne!(
            draw, source_draw,
            "catalogue `{tag}` should translate tool_mode.draw instead of copying English"
        );
    }
}

#[test]
fn en_us_catalogue_uses_american_spelling() {
    let entries = SHIPPED
        .iter()
        .find(|(tag, _)| *tag == "en-US")
        .map(|(_, entries)| *entries)
        .expect("en-US catalogue should be registered");
    let catalog = Catalog::from_entries(entries);
    assert_eq!(
        catalog.get(&MessageId::align_centre()),
        Some("Align Center"),
        "en-US should use the American spelling of Centre"
    );
}

#[test]
fn catalogue_for_locale_returns_a_shipped_translation() {
    let gaelic = Locale::from_language_tag("gd");
    let catalog = Catalog::for_locale(&gaelic).expect("Gaelic catalogue should be shipped");
    assert_eq!(
        catalog.get(&MessageId::tool_mode_draw()),
        Some("Dealbhaich"),
        "Gaelic catalogue should translate the draw label"
    );
}

#[test]
fn catalogue_for_locale_resolves_every_display_case_tag() {
    for &(tag, _) in SHIPPED {
        let locale = Locale::from_language_tag(tag);
        assert!(
            Catalog::for_locale(&locale).is_some(),
            "catalogue for `{tag}` should resolve from its display-case tag",
        );
    }
}

#[test]
fn catalogue_for_locale_returns_none_for_the_source_locale() {
    assert!(
        Catalog::for_locale(&Locale::en_gb()).is_none(),
        "en-GB is the source catalogue, not a shipped translation"
    );
}

#[test]
fn shipped_localizer_resolves_a_translated_locale() {
    let localizer = Localizer::with_shipped_catalogs();
    let welsh = Locale::from_language_tag("cy");
    assert_eq!(
        localizer
            .lookup(&welsh, &MessageId::tool_mode_draw())
            .expect("Welsh catalogue should resolve"),
        "Llunio",
        "Welsh draw label should come from the Welsh catalogue"
    );
}

#[test]
fn shipped_localizer_falls_back_for_a_region_variant() {
    let localizer = Localizer::with_shipped_catalogs();
    let canadian_french = Locale::from_language_tag("fr-CA");
    assert_eq!(
        localizer
            .lookup(&canadian_french, &MessageId::tool_mode_draw())
            .expect("fallback should resolve"),
        "Draw",
        "fr-CA has no catalogue, so lookup should fall back to en-GB"
    );
}

#[test]
fn default_localizer_includes_shipped_catalogues() {
    let localizer = Localizer::default();
    let welsh = Locale::from_language_tag("cy");
    assert_eq!(
        localizer
            .lookup(&welsh, &MessageId::tool_mode_draw())
            .expect("Welsh catalogue should resolve from the default localizer"),
        "Llunio",
        "Localizer::default should resolve the shipped Welsh draw label"
    );

    let canadian_french = Locale::from_language_tag("fr-CA");
    assert_eq!(
        localizer
            .lookup(&canadian_french, &MessageId::tool_mode_draw())
            .expect("the default localizer should fall back to en-GB"),
        "Draw",
        "Localizer::default should fall back for an unshipped region variant"
    );
}

/// Build a tag with each ASCII letter's case chosen independently.
fn case_permuted(tag: &str, uppercase: &[bool]) -> String {
    tag.chars()
        .enumerate()
        .map(|(index, character)| {
            if uppercase.get(index).copied().unwrap_or(false) {
                character.to_ascii_uppercase()
            } else {
                character.to_ascii_lowercase()
            }
        })
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn catalogue_lookup_ignores_ascii_case(
        uppercase in proptest::collection::vec(any::<bool>(), 0..=16),
    ) {
        for &(tag, _) in SHIPPED {
            let permuted = case_permuted(tag, &uppercase);
            let expected = Catalog::for_locale(&Locale::from_language_tag(tag))
                .expect("every shipped tag should resolve in its display case");
            prop_assert_eq!(
                Catalog::for_locale(&Locale::from_language_tag(&permuted)),
                Some(expected),
                "tag `{}` should resolve like `{}`",
                permuted,
                tag
            );
        }
    }

    #[test]
    fn unshipped_region_and_script_variants_fall_back_to_en_gb(
        region in "[A-Z]{2}",
        script_region in "[A-Z]{2}",
    ) {
        let localizer = Localizer::with_shipped_catalogs();
        for tag in [format!("fr-{region}"), format!("zh-Hant-{script_region}")] {
            let locale = Locale::from_language_tag(&tag);
            prop_assert!(
                Catalog::for_locale(&locale).is_none(),
                "`{}` should not have its own catalogue",
                tag
            );
            prop_assert_eq!(
                localizer
                    .lookup(&locale, &MessageId::tool_mode_draw())
                    .expect("an unshipped tag should fall back to en-GB"),
                "Draw",
                "`{}` should fall back to en-GB",
                tag
            );
        }
    }
}
