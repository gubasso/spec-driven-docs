//! `coverage` subcommand: parse-shape.
//!
//! Holds the clap derive struct only. No I/O, no business logic.

use camino::Utf8PathBuf;

/// List each rule with no test, and each marker whose rule no spec defines.
#[derive(Debug, clap::Args)]
pub struct CoverageArgs {
    /// The repository to read; absolute, or the working directory.
    #[arg(long, default_value = ".")]
    pub target: Utf8PathBuf,
}
