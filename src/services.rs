//! Orchestration services: the work behind the lifecycle commands.
//!
//! Services compose domain types, embedded assets, and filesystem adapters
//! into the install, verify, upgrade, and rendering operations. Argument
//! parsing stays in `cli`, printing in `output`; nothing here reads argv or
//! writes a terminal.

pub mod agents_render;
pub mod assess;
pub mod budget;
pub mod coverage;
pub mod env;
pub mod hooks_render;
pub mod installer;
pub mod known_issues;
pub mod lint;
pub mod migration;
pub mod policy;
pub mod reader;
pub mod self_manifest;
pub mod skill_installer;
pub mod status;
pub mod tracking;
pub mod upgrader;
pub mod verifier;
