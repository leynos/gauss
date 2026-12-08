//! Message catalogues shipped with Gauss, one module per locale tag.
//!
//! Each module stores a complete translation of the en-GB source catalogue
//! defined by [`Catalog::default_en_gb`](super::Catalog::default_en_gb). The
//! catalogue data is compile-time Rust rather than an external resource file,
//! following the keyed-catalogue decision recorded in the architecture design.
//!
//! Every catalogue is machine-drafted from the source catalogue and awaits
//! native-speaker review. The terminology decisions behind these values are
//! recorded in `docs/localization-glossary.md`; the contribution workflow is in
//! `docs/translators-guide.md`.

pub(super) mod ar;
pub(super) mod cs;
pub(super) mod cy;
pub(super) mod da;
pub(super) mod de;
pub(super) mod el;
pub(super) mod en_us;
pub(super) mod es_419;
pub(super) mod es_es;
pub(super) mod fa;
pub(super) mod fi;
pub(super) mod fr;
pub(super) mod gd;
pub(super) mod he;
pub(super) mod hi;
pub(super) mod hu;
pub(super) mod id;
pub(super) mod it;
pub(super) mod ja;
pub(super) mod ko;
pub(super) mod nb;
pub(super) mod nl;
pub(super) mod pl;
pub(super) mod pt_br;
pub(super) mod pt_pt;
pub(super) mod ro;
pub(super) mod ru;
pub(super) mod sv;
pub(super) mod th;
pub(super) mod tr;
pub(super) mod uk;
pub(super) mod vi;
pub(super) mod zh_hans;
pub(super) mod zh_hant;

/// Every shipped catalogue, paired with its BCP 47 tag in registry order.
///
/// Tags use display case (`pt-BR`, `zh-Hans`); [`Locale`](crate::i18n::Locale)
/// lowercases them for lookup. `en-GB` is absent because the source catalogue
/// is always constructed by [`Catalog::default_en_gb`](super::Catalog::default_en_gb).
pub(super) const SHIPPED: &[(&str, &[(&str, &str)])] = &[
    ("ar", ar::MESSAGES),
    ("cs", cs::MESSAGES),
    ("cy", cy::MESSAGES),
    ("da", da::MESSAGES),
    ("de", de::MESSAGES),
    ("el", el::MESSAGES),
    ("en-US", en_us::MESSAGES),
    ("es-419", es_419::MESSAGES),
    ("es-ES", es_es::MESSAGES),
    ("fa", fa::MESSAGES),
    ("fi", fi::MESSAGES),
    ("fr", fr::MESSAGES),
    ("gd", gd::MESSAGES),
    ("he", he::MESSAGES),
    ("hi", hi::MESSAGES),
    ("hu", hu::MESSAGES),
    ("id", id::MESSAGES),
    ("it", it::MESSAGES),
    ("ja", ja::MESSAGES),
    ("ko", ko::MESSAGES),
    ("nb", nb::MESSAGES),
    ("nl", nl::MESSAGES),
    ("pl", pl::MESSAGES),
    ("pt-BR", pt_br::MESSAGES),
    ("pt-PT", pt_pt::MESSAGES),
    ("ro", ro::MESSAGES),
    ("ru", ru::MESSAGES),
    ("sv", sv::MESSAGES),
    ("th", th::MESSAGES),
    ("tr", tr::MESSAGES),
    ("uk", uk::MESSAGES),
    ("vi", vi::MESSAGES),
    ("zh-Hans", zh_hans::MESSAGES),
    ("zh-Hant", zh_hant::MESSAGES),
];

#[cfg(test)]
mod tests;
