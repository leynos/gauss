//! Phase 0 support helpers.
//!
//! Phase 0 deliberately keeps the UI surface area small, but it still needs a
//! few helpers for:
//!
//! - writing SVG files selected via platform dialogs, and
//! - creating a deterministic demo document to render and export.
//!
//! These helpers are split out to keep `src/ui/phase0_shell.rs` under the
//! repository’s file-size limit.

use std::path::Path;

use camino::Utf8Path;
use cap_std::{ambient_authority, fs_utf8::Dir};

use crate::{
    model::{
        Anchor,
        Document,
        FileError,
        PaintStyle,
        PathGeom,
        Rgba,
        SaveDocument,
        SegmentKind,
        Shape,
        ShapeId,
        Vec2,
    },
    svg::{
        export::{
            CanvasSize,
            ExportOptions,
            export_svg_with_metadata_checked,
            export_svg_with_resources_web_ready_checked,
        },
        import::{ImportedSvg, import_svg_with_resources},
    },
};

/// Which SVG export variant a save request should produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SaveIntent {
    /// Export preserving Gauss metadata for later reload.
    PreserveMetadata,
    /// Export a web-ready SVG with resources inlined.
    WebReady,
}

impl SaveIntent {
    /// Default file name offered for this export variant.
    pub(super) const fn suggested_name(self) -> &'static str {
        match self {
            Self::PreserveMetadata => "gauss.svg",
            Self::WebReady => "gauss.web.svg",
        }
    }
}

/// Render completely before handing any output to the destination.
fn render_document(drawing: SaveDocument<'_>, intent: SaveIntent) -> Result<String, FileError> {
    // FIXME: derive canvas size from document bounds or viewport state -
    // TRACKER-WEB-CANVAS-SIZE.
    let canvas_size = CanvasSize::new(100.0, 100.0);
    match intent {
        SaveIntent::PreserveMetadata => {
            let mut options = ExportOptions::new(drawing.document, drawing.resources, canvas_size);
            if let Some(metadata_block) = drawing.gauss_metadata_block {
                options = options.with_metadata_block(metadata_block);
            }
            export_svg_with_metadata_checked(options)
        }
        SaveIntent::WebReady => export_svg_with_resources_web_ready_checked(
            drawing.document,
            drawing.resources,
            canvas_size,
        ),
    }
    .map_err(|error| FileError::Encode(error.to_string()))
}

/// Map validation and destination failures to separate editor outcomes.
pub(super) fn save_document_to_path(
    path: &Path,
    drawing: SaveDocument<'_>,
    intent: SaveIntent,
) -> Result<(), FileError> {
    let svg = render_document(drawing, intent)?;
    write_svg_to_path(path, &svg).map_err(FileError::Write)
}

/// Keep the same UTF-8 and file-name requirements for reads and writes.
fn split_path(path: &Path) -> Result<(&Utf8Path, &Utf8Path), String> {
    let utf8_path =
        Utf8Path::from_path(path).ok_or_else(|| "path is not valid UTF-8".to_owned())?;
    let directory = utf8_path.parent().unwrap_or_else(|| Utf8Path::new("."));
    let file_name = utf8_path
        .file_name()
        .ok_or_else(|| "path does not include a file name".to_owned())?;
    Ok((directory, Utf8Path::new(file_name)))
}

/// Write an SVG string to the provided filesystem path.
///
/// Phase 0 treats non-UTF-8 paths as unsupported and returns a string error.
fn write_svg_to_path(path: &Path, svg: &str) -> Result<(), String> {
    let (directory, file_name) = split_path(path)?;
    Dir::create_ambient_dir_all(directory, ambient_authority())
        .map_err(|err| err.kind().to_string())?;
    let dir = Dir::open_ambient_dir(directory, ambient_authority())
        .map_err(|err| err.kind().to_string())?;

    dir.write(file_name, svg.as_bytes())
        .map_err(|err| err.kind().to_string())
}

/// Load a document from the provided SVG file path.
///
/// Phase 0 supports only a limited SVG subset (see `crate::svg::import`).
pub(super) fn load_document_from_path(path: &Path) -> Result<ImportedSvg, FileError> {
    let svg = read_svg_from_path(path).map_err(FileError::Read)?;
    decode_document(&svg)
}

/// Keep parsing failures distinct from unavailable input.
fn decode_document(svg: &str) -> Result<ImportedSvg, FileError> {
    import_svg_with_resources(svg).map_err(|error| FileError::Decode(error.to_string()))
}

/// Read only from the chosen parent directory.
fn read_svg_from_path(path: &Path) -> Result<String, String> {
    let (directory, file_name) = split_path(path)?;
    let dir = Dir::open_ambient_dir(directory, ambient_authority())
        .map_err(|err| err.kind().to_string())?;
    dir.read_to_string(file_name)
        .map_err(|err| err.kind().to_string())
}

/// Build a deterministic document for Phase 0 rendering and export.
pub(super) fn demo_document() -> Document {
    let shape = Shape {
        id: ShapeId::default(),
        z: 0,
        style: PaintStyle::new(
            Some(Rgba::new(0, 0, 0, 255)),
            2.0,
            Some(Rgba::new(0, 0, 255, 96)),
        ),
        path: PathGeom {
            anchors: vec![
                Anchor::new(Vec2::new(10.0, 10.0)),
                Anchor::new(Vec2::new(90.0, 10.0)),
                Anchor::new(Vec2::new(90.0, 90.0)),
                Anchor::new(Vec2::new(10.0, 90.0)),
            ],
            segments: vec![SegmentKind::Line, SegmentKind::Line, SegmentKind::Line],
            closed: true,
            closing_segment: SegmentKind::Line,
        },
        name: None,
        locked: false,
        hidden: false,
        gauss_metadata: Vec::new(),
    };

    let mut doc = Document::new();
    doc.append_shape(shape);
    doc
}

#[cfg(test)]
mod tests {
    //! Round-trip the production codecs through an in-memory destination.

    use rstest::rstest;

    use super::{SaveIntent, decode_document, demo_document, render_document};
    use crate::model::{EngineState, FileError, FileOutcome};

    #[rstest]
    #[case::native(SaveIntent::PreserveMetadata, Some("drawing\n"))]
    #[case::web(SaveIntent::WebReady, None)]
    fn save_and_reopen_in_memory(
        #[case] intent: SaveIntent,
        #[case] expected_metadata: Option<&str>,
    ) {
        let mut source = EngineState::with_document(demo_document());
        source.gauss_metadata_block = Some("drawing\n".to_owned());
        let mut destination = String::new();
        let result = source.save_with(Ok(Some(&mut destination)), |slot, drawing| {
            *slot = render_document(drawing, intent)?;
            Ok(())
        });
        assert_eq!(result, Ok(FileOutcome::Completed), "save must succeed");
        let mut target = EngineState::new();
        let opened = target.complete_open(decode_document(&destination).map(Some));
        assert_eq!(opened, Ok(FileOutcome::Completed), "saved SVG must reopen");
        let shape = target.document.shape_at(0).expect("reopened shape");
        let original = source.document.shape_at(0).expect("demo shape");
        assert_eq!(
            shape.path, original.path,
            "geometry must survive the round trip"
        );
        assert_eq!(
            target.gauss_metadata_block.as_deref(),
            expected_metadata,
            "wrong metadata for {intent:?}"
        );
    }

    #[rstest]
    fn malformed_drawing_reports_decode_failure() {
        let result = decode_document("<svg><path/></svg>");
        assert!(
            matches!(result, Err(FileError::Decode(_))),
            "expected a decode failure, got {result:?}"
        );
    }
}
