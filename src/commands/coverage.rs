//! `coverage` subcommand: runtime-shape.
//!
//! Resolves the target, asks the coverage service, and renders text. The
//! listing is a report, so a finding changes no exit code.

use crate::cli::coverage::CoverageArgs;
use crate::context::AppContext;
use crate::error::AppError;
use crate::output;
use crate::services::coverage::{Rule, coverage};

/// Run `sdd coverage`.
///
/// # Errors
///
/// [`AppError::Usage`] when the target is neither absolute nor `.`, and
/// [`AppError::Io`] when a file cannot be read.
pub fn run(ctx: &AppContext, args: CoverageArgs) -> Result<(), AppError> {
    let target = if args.target.is_absolute() {
        args.target
    } else if args.target == "." {
        ctx.cwd.clone()
    } else {
        return Err(AppError::Usage("target must be absolute or .".to_string()));
    };
    if !target.is_dir() {
        return Err(AppError::Usage(format!("no directory at {target}")));
    }
    let report = coverage(&target)?;
    output::line(format!("specs read: {}", report.specs));
    output::line(format!(
        "left out: {} rules that sdd ships",
        report.shipped_left_out
    ));
    rules(
        "rules with no VERIFIES marker, without the exceptions below",
        &report.untested,
    );
    rules(
        "exceptions, rules with no VERIFIES marker whose Verify command runs sdd, a delivered gate, or a shell check with `exit 1`",
        &report.checked,
    );
    output::line(format!(
        "markers whose rule no spec defines: {}",
        report.unknown.len()
    ));
    for marker in &report.unknown {
        output::line(format!(
            "  {}:{}  {} {}",
            marker.file, marker.line, marker.word, marker.rule
        ));
    }
    Ok(())
}

/// Print one group of rules, each with the text of its `Verify:` line.
fn rules(title: &str, group: &[Rule]) {
    output::line(format!("{title}: {}", group.len()));
    for rule in group {
        let verify = rule.verify.as_deref().unwrap_or("no Verify line");
        output::line(format!("  {}  {verify}", rule.id));
    }
}
