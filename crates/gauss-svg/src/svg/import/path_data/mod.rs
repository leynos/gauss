//! Build one path incrementally from complete absolute SVG commands.

use super::SvgImportError;
use crate::model::{Anchor, PathGeom, SegmentKind, Vec2};

mod scanner;

#[cfg(kani)]
mod proof;
#[cfg(test)]
mod tests;

/// A complete command. A cubic stores both handles and the endpoint in SVG order.
#[derive(Clone, Copy, Debug)]
enum Command {
    /// Start a path at an anchor.
    Move(Vec2),
    /// Connect the previous anchor to the supplied endpoint.
    Line(Vec2),
    /// Connect anchors through an outgoing and an incoming handle.
    Cubic(Vec2, Vec2, Vec2),
    /// Retain the last segment kind for the closing edge.
    Close,
}

/// Parse a path without a document-wide geometry quota.
///
/// For example, `M0 0L10+5` produces two anchors and a line.
pub(super) fn parse_path_data(d: &str) -> Result<PathGeom, SvgImportError> {
    parse_path_data_with(d, |_| Ok(()))
}

/// Reserve retained items in the importing document's ledger before each edit.
///
/// For example, `M0 0L1 1Z` reserves one anchor, then a segment and anchor.
/// A refused command returns its original error and publishes no path.
pub(super) fn parse_path_data_with(
    d: &str,
    mut charge: impl FnMut(usize) -> Result<(), SvgImportError>,
) -> Result<PathGeom, SvgImportError> {
    let mut geom = PathGeom::new();
    let mut remaining = d;
    while let Some(command) = scanner::next_command(&mut remaining)? {
        apply(&mut geom, command, &mut charge)?;
    }
    Ok(geom)
}

/// Apply one fully decoded command. Each fallible operation precedes all writes.
///
/// A cubic, for example, requires a previous anchor and two available items
/// before changing even the previous anchor's outgoing handle.
fn apply(
    geom: &mut PathGeom,
    command: Command,
    charge: &mut impl FnMut(usize) -> Result<(), SvgImportError>,
) -> Result<(), SvgImportError> {
    match command {
        Command::Move(pos) if geom.anchors.is_empty() => {
            charge(1)?;
            geom.anchors.push(Anchor::new(pos));
        }
        Command::Line(pos) if !geom.anchors.is_empty() => {
            charge(2)?;
            geom.segments.push(SegmentKind::Line);
            geom.anchors.push(Anchor::new(pos));
        }
        Command::Cubic(outgoing, incoming, pos) => {
            let previous = geom
                .anchors
                .last_mut()
                .ok_or(SvgImportError::InvalidPathData)?;
            charge(2)?;
            previous.handle_out = Some(outgoing);
            geom.segments.push(SegmentKind::Cubic);
            geom.anchors.push(Anchor {
                pos,
                handle_in: Some(incoming),
                handle_out: None,
            });
        }
        Command::Close if !geom.anchors.is_empty() => {
            geom.closed = true;
            geom.closing_segment = geom.segments.last().copied().unwrap_or(SegmentKind::Line);
        }
        _ => return Err(SvgImportError::InvalidPathData),
    }
    Ok(())
}
