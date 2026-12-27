//! Property coverage for temporary-file cleanup and SVG file lifecycles.

#[path = "common/temp_file.rs"]
mod common;
#[path = "common/temp_svg.rs"]
mod temp_svg;
#[path = "common/temp_svg_exists.rs"]
mod temp_svg_exists;
#[path = "common/temp_svg_read.rs"]
mod temp_svg_read;
#[path = "common/temp_svg_write.rs"]
mod temp_svg_write;

use std::fmt::Display;

use common::temp_guard;
use proptest::{prelude::*, test_runner::TestCaseError};
use temp_svg::TempSvgFile;
use test_support::TestSupportError;

fn test_case<T, E: Display>(result: Result<T, E>) -> Result<T, TestCaseError> {
    result.map_err(|error| TestCaseError::fail(error.to_string()))
}

proptest! {
    #[test]
    fn cleanup_remains_successful_after_repeated_removal(repetitions in 1usize..8) {
        let guard = test_case(temp_guard("gauss-test-property-present"))?;
        prop_assert_eq!(guard.path().file_name(), guard.file_name.file_name());
        test_case(guard.dir.write(guard.file_name.as_path(), b"temporary"))?;

        for _ in 0..repetitions {
            test_case(guard.cleanup())?;
        }

        let is_absent = matches!(
            guard.dir.metadata(guard.file_name.as_path()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound
        );
        prop_assert!(is_absent);
    }

    #[test]
    fn cleanup_accepts_absent_files(repetitions in 1usize..8) {
        let guard = test_case(temp_guard("gauss-test-property-absent"))?;

        for _ in 0..repetitions {
            test_case(guard.cleanup())?;
        }
    }

    #[test]
    fn cleanup_reports_repeated_directory_removal_errors(repetitions in 1usize..8) {
        let guard = test_case(temp_guard("gauss-test-property-directory"))?;
        test_case(guard.dir.create_dir(guard.file_name.as_path()))?;

        let all_are_io_errors = (0..repetitions).all(|_| {
            matches!(guard.cleanup(), Err(TestSupportError::Io { .. }))
        });
        test_case(guard.dir.remove_dir(guard.file_name.as_path()))?;

        prop_assert!(all_are_io_errors);
    }
}

#[derive(Clone, Debug)]
enum Operation {
    Read,
    Exists,
    Write(String),
}

fn operations() -> impl Strategy<Value = Vec<Operation>> {
    let contents = prop_oneof![
        Just(String::new()),
        Just("£\0雪".to_owned()),
        any::<String>()
    ];
    let operation = prop_oneof![
        Just(Operation::Read),
        Just(Operation::Exists),
        contents.prop_map(Operation::Write),
    ];
    prop::collection::vec(operation, 1..24)
}

fn check_read(file: &TempSvgFile, expected: Option<&str>) -> Result<(), TestCaseError> {
    if let Some(contents) = expected {
        prop_assert_eq!(test_case(file.read_to_string())?, contents);
    } else {
        let missing = matches!(
            file.read_to_string(),
            Err(TestSupportError::Io { source, .. })
                if source.kind() == std::io::ErrorKind::NotFound
        );
        prop_assert!(
            missing,
            "reading before writing should report a missing file"
        );
    }
    Ok(())
}

fn exercise_operations(file: &TempSvgFile, actions: Vec<Operation>) -> Result<(), TestCaseError> {
    let mut expected = None;
    for action in actions {
        match action {
            Operation::Read => check_read(file, expected.as_deref())?,
            Operation::Exists => prop_assert_eq!(test_case(file.exists())?, expected.is_some()),
            Operation::Write(contents) => {
                test_case(file.write(&contents))?;
                expected = Some(contents);
            }
        }
    }
    check_read(file, expected.as_deref())
}

proptest! {
    #[test]
    fn temporary_svg_tracks_writes_and_drops_only_its_file(
        actions in operations(),
        final_contents in any::<String>(),
    ) {
        let prefix = "gauss-test-svg-lifecycle";
        let peer = test_case(TempSvgFile::create(prefix))?;
        let file = test_case(TempSvgFile::create(prefix))?;
        prop_assert_ne!(file.path(), peer.path());
        test_case(peer.write("peer"))?;
        prop_assert!(!test_case(file.exists())?);
        check_read(&file, None)?;

        exercise_operations(&file, actions)?;

        // Even a read-only sequence must leave a real file for the drop check.
        test_case(file.write(&final_contents))?;
        prop_assert!(test_case(file.exists())?);
        check_read(&file, Some(&final_contents))?;
        let name = file.file_name.clone();
        drop(file);
        let absent = matches!(
            peer.cleanup.dir.metadata(name.as_path()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound
        );
        prop_assert!(absent, "dropping the guard should remove the written SVG");
        check_read(&peer, Some("peer"))?;
    }
}
