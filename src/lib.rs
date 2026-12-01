//! tacitype — offline simulator for engine-led implicit-commit Japanese input.

pub mod assets;
pub mod bench;
pub mod cli;
pub mod corpus;
pub use sekkai_rule as engine;
pub mod align;
pub mod sim;
pub mod eval;
pub mod learn;
pub mod import_log;
pub mod output;
