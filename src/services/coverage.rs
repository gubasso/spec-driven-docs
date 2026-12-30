//! Which rules no test cites, and which markers cite no rule.
//!
//! The answer is derived on every call from two record sets, the specs and
//! the markers, and stored in neither. The service reads no test runner and
//! no language: a rule comes from a `SPEC-*.md` heading, a verification from
//! its `Verify:` line, and a citation from the marker grammar.
//!
//! SATISFIES setup:coverage-lists-each-rule-with-no-test
//!
//! A marker counts outside the documentation root and outside Markdown.
//! A spec, a chapter, and a skill write the marker while they teach it, and
//! a comment in Markdown marks no code.

use std::collections::BTreeSet;

use camino::Utf8Path;

use crate::domain::gate_id::GateId;
use crate::embedded::{payload_rule_ids, rule_ids_in};
use crate::error::AppError;
use crate::gates::paths::docs_root;
use crate::gates::spec_rule_id_unique::spec_files;
use crate::gates::spec_verify_hooks_exist::hook_names_in_verification;
use crate::gates::{GateCtx, GateError, read_text, walk_files};

/// The marker of a test that proves a rule.
const VERIFIES: &str = "VERIFIES";

/// The two words of the marker grammar.
const MARKERS: [&str; 2] = ["SATISFIES", VERIFIES];

/// One rule that the target's own specs define.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// The rule ID.
    pub id: String,
    /// The text of its `Verify:` line, where it carries one.
    pub verify: Option<String>,
}

/// One marker, and where a reader opens it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    /// `SATISFIES` or `VERIFIES`.
    pub word: &'static str,
    /// The rule ID it cites.
    pub rule: String,
    /// The file, relative to the target.
    pub file: String,
    /// The 1-based line.
    pub line: usize,
}

/// What `sdd coverage` reports.
#[derive(Debug, Default)]
pub struct Coverage {
    /// How many specs the target holds, so a wrong target is visible.
    pub specs: usize,
    /// Rules no test cites, whose `Verify:` command is of any other form.
    pub untested: Vec<Rule>,
    /// Rules no test cites, whose `Verify:` command runs sdd, a delivered
    /// gate, or a shell check that writes `exit 1`.
    pub checked: Vec<Rule>,
    /// Markers whose rule no spec defines.
    pub unknown: Vec<Marker>,
    /// How many rules of the target's specs sdd ships.
    pub shipped_left_out: usize,
}

/// Read the specs and the markers of the target.
///
/// # Errors
///
/// [`AppError::Io`] when a spec or a candidate file cannot be read.
pub fn coverage(target: &Utf8Path) -> Result<Coverage, AppError> {
    let ctx = GateCtx::new(target);
    let mut rules = Vec::new();
    // `spec_files` answers `None` for a folder it cannot read as well as for
    // an absent one, so an unreadable folder is raised here first.
    let folder = docs_root(&ctx).join("specs");
    match ctx.path(&folder).read_dir_utf8() {
        Err(source) if source.kind() != std::io::ErrorKind::NotFound => {
            return Err(GateError::io(folder, source).into());
        }
        _ => {}
    }
    let specs = spec_files(&ctx).unwrap_or_default();
    for file in &specs {
        rules.extend(rules_in(&read_text(&ctx, file)?));
    }
    let mut report = judge(rules, markers(&ctx)?, &payload_rule_ids());
    report.specs = specs.len();
    Ok(report)
}

/// Sort the rules and the markers into the groups of the report.
fn judge(rules: Vec<Rule>, markers: Vec<Marker>, shipped: &BTreeSet<String>) -> Coverage {
    let defined: BTreeSet<String> = rules.iter().map(|rule| rule.id.clone()).collect();
    let tested: BTreeSet<&str> = markers
        .iter()
        .filter(|marker| marker.word == VERIFIES)
        .map(|marker| marker.rule.as_str())
        .collect();

    let mut report = Coverage::default();
    for rule in rules {
        if shipped.contains(&rule.id) {
            report.shipped_left_out += 1;
            continue;
        }
        if tested.contains(rule.id.as_str()) {
            continue;
        }
        match rule.verify.as_deref().map_or(Proof::Command, proof) {
            Proof::Reviewer => {}
            Proof::Check => report.checked.push(rule),
            Proof::Command => report.untested.push(rule),
        }
    }
    report.unknown = markers
        .into_iter()
        .filter(|marker| !defined.contains(&marker.rule) && !shipped.contains(&marker.rule))
        .collect();
    report
}

/// What decides a rule, read from the text of its `Verify:` line.
#[derive(Debug, PartialEq, Eq)]
enum Proof {
    /// A person: the line opens with prose, not with a command.
    Reviewer,
    /// A gate that sdd delivers, or a check that spells its own failure.
    Check,
    /// Any other command, a test command among them.
    Command,
}

/// Classify one `Verify:` text by its own form, and by no list of runners.
///
/// A line that opens with inline code is a command, also where a reviewer
/// part follows it. A command is a check where it runs sdd or a delivered
/// gate, or where it writes `exit 1` itself, which a test runner never
/// needs. Every other command stays in the first group, so a doubtful rule
/// is reported and not hidden.
fn proof(verify: &str) -> Proof {
    if !verify.starts_with('`') {
        return Proof::Reviewer;
    }
    let command = verify.trim_start_matches('`').trim_start();
    let runs_a_gate = hook_names_in_verification(verify)
        .iter()
        .any(|hook| hook.parse::<GateId>().is_ok());
    if command.starts_with("sdd ") || runs_a_gate || verify.contains("exit 1") {
        Proof::Check
    } else {
        Proof::Command
    }
}

/// Every rule one spec defines, each with its own `Verify:` line.
fn rules_in(text: &str) -> Vec<Rule> {
    let mut rules: Vec<Rule> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        if let Some(id) = rule_ids_in(line).next() {
            rules.push(Rule { id, verify: None });
            open = true;
        } else if line.starts_with("## ") || line.starts_with("### ") {
            open = false;
        } else if open
            && let Some(verify) = line.strip_prefix("Verify:")
            && let Some(rule) = rules.last_mut()
        {
            rule.verify = Some(verify.trim().to_string());
        }
    }
    rules
}

/// Every marker in the files that can hold code.
fn markers(ctx: &GateCtx) -> Result<Vec<Marker>, GateError> {
    let docs = docs_root(ctx);
    let mut found = Vec::new();
    for file in walk_files(ctx) {
        let name = file.as_str().trim_start_matches("./");
        if Utf8Path::new(name).starts_with(&docs) || file.extension() == Some("md") {
            continue;
        }
        let bytes =
            std::fs::read(ctx.path(&file)).map_err(|source| GateError::io(file.clone(), source))?;
        // The marker is ASCII, so a stray byte elsewhere must not hide it.
        let text = String::from_utf8_lossy(&bytes);
        for (index, line) in text.lines().enumerate() {
            found.extend(markers_in(line).map(|(word, rule)| Marker {
                word,
                rule,
                file: name.to_string(),
                line: index + 1,
            }));
        }
    }
    Ok(found)
}

/// Every marker of one line, as its word and its rule ID.
fn markers_in(line: &str) -> impl Iterator<Item = (&'static str, String)> + '_ {
    MARKERS.into_iter().flat_map(move |word| {
        line.match_indices(word)
            .filter(|(at, _)| {
                !line[..*at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            })
            .filter_map(move |(at, _)| {
                let rest = line[at + word.len()..].strip_prefix(' ')?;
                let id: String = rest
                    .chars()
                    .take_while(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | ':')
                    })
                    .collect();
                let (domain, rule) = id.trim_end_matches(':').split_once(':')?;
                (!domain.is_empty() && !rule.is_empty() && !rule.contains(':'))
                    .then(|| (word, format!("{domain}:{rule}")))
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A marker line built from its parts, so this file carries no marker
    /// that a report over this repository reads.
    fn cite(word: &str, rule: &str) -> String {
        format!("# {word} {rule}\n")
    }

    fn requirement(id: &str, verify: &str) -> String {
        format!("### `{id}` — Title\n\nThe program MUST act.\n\nVerify: {verify}\n\n")
    }

    fn report(files: &[(&str, String)]) -> Coverage {
        let dir = tempfile::tempdir().unwrap();
        for (path, text) in files {
            let full = dir.path().join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        coverage(Utf8Path::from_path(dir.path()).unwrap()).unwrap()
    }

    fn ids(rules: &[Rule]) -> Vec<&str> {
        rules.iter().map(|rule| rule.id.as_str()).collect()
    }

    const SPEC: &str = "docs/specs/SPEC-app.md";

    #[test]
    fn a_rule_with_no_test_is_listed_and_a_tested_one_is_not() {
        let found = report(&[
            (
                SPEC,
                requirement("app:bare", "`run-tests bare`")
                    + &requirement("app:built", "`run-tests built`")
                    + &requirement("app:tested", "`run-tests tested`"),
            ),
            ("src/app.x", cite(MARKERS[0], "app:built")),
            ("tests/app.x", cite(VERIFIES, "app:tested")),
        ]);
        assert_eq!(found.specs, 1);
        assert_eq!(ids(&found.untested), ["app:bare", "app:built"]);
        assert!(found.checked.is_empty() && found.unknown.is_empty());
    }

    #[test]
    fn an_absent_specs_folder_is_empty_and_an_unreadable_one_is_an_error() {
        assert_eq!(report(&[("src/app.x", String::new())]).specs, 0);

        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("_docs")).unwrap();
        std::fs::write(dir.path().join("_docs/specs"), "a file\n").unwrap();
        assert!(coverage(Utf8Path::from_path(dir.path()).unwrap()).is_err());
    }

    #[test]
    fn a_marker_of_either_word_with_an_unknown_rule_is_listed() {
        let found = report(&[
            (SPEC, requirement("app:known", "`run-tests`")),
            (
                "src/app.x",
                format!("\n{}", cite(MARKERS[0], "app:gone")) + &cite(VERIFIES, "app:absent"),
            ),
        ]);
        let sites: Vec<_> = found
            .unknown
            .iter()
            .map(|m| (m.word, m.rule.as_str(), m.file.as_str(), m.line))
            .collect();
        assert_eq!(
            sites,
            [
                (MARKERS[0], "app:gone", "src/app.x", 2),
                (VERIFIES, "app:absent", "src/app.x", 3),
            ]
        );
    }

    #[test]
    fn a_marker_in_the_docs_root_or_in_markdown_is_teaching() {
        let found = report(&[
            (
                SPEC,
                requirement("app:one", "`run-tests`") + &cite(VERIFIES, "app:one"),
            ),
            ("guide/README.md", cite(VERIFIES, "app:absent")),
        ]);
        assert_eq!(ids(&found.untested), ["app:one"]);
        assert!(found.unknown.is_empty());
    }

    #[test]
    fn a_reviewer_rule_is_no_gap_and_a_command_with_a_reviewer_part_is() {
        let found = report(&[(
            SPEC,
            requirement("app:judged", "reviewer confirms that `app` reads well")
                + &requirement("app:mixed", "`run-tests`, and a reviewer confirms the rest"),
        )]);
        assert_eq!(ids(&found.untested), ["app:mixed"]);
        assert!(found.checked.is_empty());
    }

    #[test]
    fn a_shipped_rule_is_left_out_and_its_marker_is_known() {
        let shipped = payload_rule_ids();
        let id = shipped.first().unwrap();
        let absent = shipped.last().unwrap();
        let found = report(&[
            (SPEC, requirement(id, "`run-tests`")),
            ("src/app.x", cite(MARKERS[0], absent)),
        ]);
        assert_eq!(found.shipped_left_out, 1);
        assert!(found.untested.is_empty() && found.unknown.is_empty());
    }

    #[test]
    fn a_rule_only_this_repository_holds_is_not_shipped() {
        let shipped = payload_rule_ids();
        assert!(!shipped.contains("setup:every-command-has-a-gate-class"));
        assert!(shipped.contains("spec-to-code:a-comment-cites-the-rule"));
    }

    #[test]
    fn the_form_of_the_verify_line_names_the_group() {
        for check in [
            "`prek run chapter-size-cap --all-files`",
            "`sdd verify --target .`",
            "`rg -n TODO src && exit 1 || exit 0`",
        ] {
            assert_eq!(proof(check), Proof::Check, "{check}");
        }
        for command in [
            "`any-runner tests/one`",
            "`prek run acceptance-tests --all-files`",
            "`./scripts/prove.sh`",
        ] {
            assert_eq!(proof(command), Proof::Command, "{command}");
        }
    }

    #[test]
    fn a_marker_reads_only_in_its_own_grammar() {
        let all = |line: &str| markers_in(line).collect::<Vec<_>>();
        assert_eq!(all(&cite(VERIFIES, "a:b-c.")).len(), 1);
        assert!(all(&cite(VERIFIES, "the rule")).is_empty());
        assert!(all(&cite(VERIFIES, "a:")).is_empty());
        assert!(all(&cite("XVERIFIES", "a:b")).is_empty());
    }

    #[test]
    fn a_rule_with_no_verify_line_takes_none_from_its_neighbour() {
        let text = "### `app:one` — One\n\n### Other\n\nVerify: `x`\n";
        assert_eq!(rules_in(text)[0].verify, None);
    }
}
