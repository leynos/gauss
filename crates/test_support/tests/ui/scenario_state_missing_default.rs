//! A state without a default cannot initialize or reset the scenario cell.

#[path = "../../../../tests/common/scenario_state.rs"]
mod scenario_state;

struct MissingDefault;

crate::scenario_state!(MissingDefault);

fn main() {}
