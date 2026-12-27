//! Bounded command-state checks independent of XML and decimal parsing.

use super::{Command, PathGeom, SvgImportError, Vec2, apply};

/// Decode an arbitrary two-bit operation with exact finite witness coordinates.
fn operation(bits: u8) -> Command {
    let point = Vec2::new(1.0, 2.0);
    match bits & 3 {
        0 => Command::Move(point),
        1 => Command::Line(point),
        2 => Command::Cubic(point, point, point),
        _ => Command::Close,
    }
}

/// Check progress on the mandatory prefix, including operand-free closure.
fn check_progress(command: Command) {
    let mut input = match command {
        Command::Move(_) => "M0",
        Command::Line(_) => "L0",
        Command::Cubic(..) => "C0",
        Command::Close => "Z",
    };
    let length = input.len();
    let letter = super::scanner::take_letter(&mut input);
    assert!(
        matches!(letter, Ok(Some(_))) && input.len() < length,
        "every step consumes its letter"
    );
}

/// Predict admission independently of geometry mutation.
const fn should_admit(command: Command, anchors: usize, admitted: bool) -> bool {
    match command {
        Command::Move(_) => anchors == 0 && admitted,
        Command::Close => anchors != 0,
        Command::Line(_) | Command::Cubic(..) => anchors != 0 && admitted,
    }
}

/// Check the full effect of one command against its pre-transition state.
fn check_transition(geom: &mut PathGeom, command: Command, admitted: bool) {
    let anchors = geom.anchors.len();
    let segments = geom.segments.len();
    let previous = geom.anchors.last().cloned();
    let closed = (geom.closed, geom.closing_segment);
    let mut charged = 0;
    let result = apply(geom, command, &mut |items| {
        if !admitted {
            return Err(SvgImportError::InvalidPathData);
        }
        charged = items;
        Ok(())
    });
    assert_eq!(
        result.is_ok(),
        should_admit(command, anchors, admitted),
        "predecessor and quota control admission"
    );
    if result.is_err() {
        assert_eq!(
            geom.anchors.len(),
            anchors,
            "a refusal must preserve all anchors"
        );
        assert_eq!(
            geom.segments.len(),
            segments,
            "a refusal must preserve all segments"
        );
        assert_eq!(
            geom.anchors.last(),
            previous.as_ref(),
            "a refusal must preserve handles"
        );
        assert_eq!(
            (geom.closed, geom.closing_segment),
            closed,
            "a refusal must preserve closure"
        );
        assert_eq!(charged, 0, "a refusal must commit no charge");
    } else {
        assert_eq!(
            geom.segments.len(),
            geom.anchors.len() - 1,
            "every edge has a predecessor"
        );
        assert_eq!(
            geom.anchors.len() + geom.segments.len(),
            anchors + segments + charged,
            "growth must equal admission"
        );
    }
}

/// Explore every pair of command kinds and every quota decision.
///
/// Decimal parsing and allocation failures are outside this property.
/// Each complete command has a mandatory one-byte prefix.
#[kani::proof]
#[kani::unwind(3)]
fn prove_path_transition() {
    let mut geom = PathGeom::new();
    geom.anchors.reserve(2);
    geom.segments.reserve(1);
    for _ in 0..2 {
        let command = operation(kani::any());
        check_progress(command);
        check_transition(&mut geom, command, kani::any());
    }
}
