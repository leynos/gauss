//! Exercise the file-reader assumptions separately from the scalar proof.

use std::io::{self, ErrorKind, Read};

use proptest::prelude::*;
use rstest::rstest;

use super::{MAX_SOURCE_BYTES, SourceError, read_bounded};
use crate::svg::import::{SvgImportError, import_svg, import_svg_with_resources};

/// A short reader that interrupts the first request and tracks consumption.
struct Chunks<'a> {
    remaining: &'a [u8],
    width: usize,
    interrupt: bool,
}

impl Read for Chunks<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if std::mem::take(&mut self.interrupt) {
            return Err(ErrorKind::Interrupted.into());
        }
        let length = buf.len().min(self.width);
        self.remaining.read(buf.split_at_mut(length).0)
    }
}

proptest! {
    #[test]
    fn short_reads_match_complete_input(
        padding in 0usize..256,
        width in 1usize..32,
        limit in 0usize..280,
        invalid in any::<bool>(),
        interrupt in any::<bool>(),
    ) {
        let mut bytes = format!("<svg>{}</svg>", " ".repeat(padding)).into_bytes();
        if invalid {
            bytes.push(0xff);
        }
        let mut reader = Chunks { remaining: &bytes, width, interrupt };
        let result = read_bounded(&mut reader, limit);
        prop_assert_eq!(reader.remaining.len(), bytes.len().saturating_sub(limit + 1));
        if bytes.len() > limit {
            prop_assert!(matches!(result, Err(SourceError::Admission(SvgImportError::SourceTooLarge))));
        } else if invalid {
            prop_assert!(matches!(result, Err(SourceError::Encoding(_))));
        } else {
            prop_assert_eq!(result.as_deref().map(str::as_bytes).ok(), Some(bytes.as_slice()));
        }
    }

    #[test]
    fn scalar_limit_never_wraps(limit in any::<usize>(), size in any::<usize>()) {
        prop_assert_eq!(super::policy::admits(size, limit), size <= limit);
        prop_assert_eq!(super::policy::lookahead(limit).map(|cap| cap - 1),
                        (limit != usize::MAX).then_some(limit));
    }
}

#[rstest]
#[case(MAX_SOURCE_BYTES - 1)]
#[case(MAX_SOURCE_BYTES)]
#[case(MAX_SOURCE_BYTES + 1)]
fn both_imports_admit_the_same_padded_xml(#[case] size: usize) {
    let xml = format!("<svg/>{}", " ".repeat(size - 6));
    let expected = if size > MAX_SOURCE_BYTES {
        Err(SvgImportError::SourceTooLarge)
    } else {
        Ok(())
    };
    assert_eq!(
        import_svg(&xml).map(drop),
        expected,
        "geometry import at {size}"
    );
    assert_eq!(
        import_svg_with_resources(&xml).map(drop),
        expected,
        "resource import at {size}"
    );
}

#[test]
fn rejects_before_decoding_or_parsing() {
    let malformed = "é".repeat((MAX_SOURCE_BYTES >> 1) + 1);
    assert_eq!(
        import_svg(&malformed),
        Err(SvgImportError::SourceTooLarge),
        "count bytes before XML validation"
    );
    assert!(
        matches!(
            read_bounded(io::empty(), usize::MAX),
            Err(SourceError::Admission(_))
        ),
        "a saturated lookahead cannot establish EOF"
    );
}

#[test]
fn read_errors_retain_the_underlying_kind() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(ErrorKind::PermissionDenied.into())
        }
    }
    assert!(
        matches!(super::read_source(Broken), Err(SourceError::Read(error))
                      if error.kind() == ErrorKind::PermissionDenied),
        "preserve the reader error rather than parsing a prefix"
    );
}
