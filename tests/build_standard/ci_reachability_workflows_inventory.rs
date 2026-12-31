//! Reads the complete local workflow inventory through the capability root.
//!
//! The inventory is the scope boundary for every later check: a file that is
//! never listed here is never inspected, so an ambiguous directory entry fails
//! closed rather than being skipped.

use camino::Utf8PathBuf;

use super::{Workflow, Workspace, parser};

/// Reads every YAML workflow through the capability root; a missing inventory is not evidence.
///
/// `pub(crate)` rather than `pub(super)`: the caller re-exports this through
/// its own `pub(super)` re-export, and a narrower visibility would make that
/// re-export private.
pub(crate) fn read_inventory(workspace: &Workspace<'_>) -> Result<Vec<Workflow>, String> {
    let entries = workspace
        .directory
        .read_dir(".github/workflows")
        .map_err(|error| format!("reading workflow inventory: {error}"))?;
    let mut inventory = Vec::new();
    for entry_result in entries {
        let entry = entry_result.map_err(|error| format!("reading workflow entry: {error}"))?;
        let name = entry
            .file_name()
            .map_err(|error| format!("reading workflow entry name: {error}"))?;
        let has_yaml_extension = name
            .rsplit_once('.')
            .is_some_and(|(_, extension)| matches!(extension, "yml" | "yaml"));
        if !has_yaml_extension {
            continue;
        }
        if !entry
            .file_type()
            .map_err(|error| format!("workflow entry type: {error}"))?
            .is_file()
        {
            return Err(format!("workflow {name} is not a regular file"));
        }
        let path = Utf8PathBuf::from(".github/workflows").join(name);
        let source = workspace
            .directory
            .read_to_string(&path)
            .map_err(|error| format!("reading {path}: {error}"))?;
        let document = parser::parse(&source).map_err(|error| format!("{path}: {error}"))?;
        inventory.push(Workflow { path, document });
    }
    inventory.sort_by(|left, right| left.path.cmp(&right.path));
    if inventory.is_empty() {
        return Err("workflow inventory is empty".to_owned());
    }
    Ok(inventory)
}
