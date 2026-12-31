//! Integration: `sdd gate` runs one gate and lists the registry.

// Integration tests: assertion style is the point, so the production
// restrictions on unwrap/panic and string building do not apply here.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::format_collect,
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the panic is this suite's failure signal, not control flow"
)]

mod support;

use predicates::prelude::*;
use support::Fixture;

#[test]
fn list_names_every_gate() {
    let fixture = Fixture::new();
    let assert = fixture.cmd().args(["gate", "--list"]).assert().success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    for gate in spec_driven_docs::gates::GATES {
        assert!(
            stdout.contains(&format!("{}: {}", gate.id, gate.name)),
            "{} unlisted",
            gate.id
        );
    }
}

#[test]
fn a_files_scoped_gate_accepts_and_rejects() {
    let fixture = Fixture::new();
    // A gate judges an instance, so the target carries one.
    fixture.install("knowledge-base");
    fixture.write("_docs/decisions/ADR-use-slugs.md", "# Record\n");
    fixture
        .cmd()
        .args([
            "gate",
            "adr-filename-shape",
            "_docs/decisions/ADR-use-slugs.md",
        ])
        .current_dir(fixture.path())
        .assert()
        .success();

    fixture.write("_docs/decisions/ADR-use-v2.md", "# Record\n");
    fixture
        .cmd()
        .args([
            "gate",
            "adr-filename-shape",
            "_docs/decisions/ADR-use-v2.md",
        ])
        .current_dir(fixture.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "decision-records:filename-carries-no-digit",
        ));
}

#[test]
fn an_always_run_gate_reads_the_repository() {
    let fixture = Fixture::new();
    // A gate judges an instance, so the target carries one.
    fixture.install("knowledge-base");
    fixture.write("AGENTS.md", &"line\n".repeat(101));
    fixture
        .cmd()
        .args(["gate", "agents-digest-size"])
        .current_dir(fixture.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "FAIL docs-format:author-instructions-stay-within-budget ./AGENTS.md",
        ));
}

#[test]
fn an_unknown_gate_is_a_clap_error() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args(["gate", "nonexistent-gate"])
        .assert()
        .code(2);
}

/// A gate this binary no longer serves is unknown to the list and to the
/// argument parser both, so a hook line naming it fails loudly rather than
/// passing on nothing.
#[test]
fn a_retired_gate_is_neither_listed_nor_accepted() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args(["gate", "--list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("spec-change-is-typed").not());
    fixture
        .cmd()
        .args(["gate", "spec-change-is-typed"])
        .assert()
        .code(2);
}

/// A documentation root may carry directories the convention does not own.
/// Every delivered gate leaves them alone: a file there that would fail the
/// prose gates inside an owned zone is never a subject, and the instance
/// verifies clean.
#[test]
fn a_directory_the_convention_does_not_own_is_judged_by_no_gate() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let narrated_and_wrapped =
        "# A plan\n\nThis replaces the older plan, and\nwraps its lines by hand.\n";
    fixture.write("_docs/plans/2026-09-a-plan.md", narrated_and_wrapped);
    fixture.write("_docs/plans/README.md", narrated_and_wrapped);
    let foreign = ["_docs/plans/2026-09-a-plan.md", "_docs/plans/README.md"];

    // The same bytes inside an owned zone are a finding, so the pass below
    // is the selector's doing and not the content's.
    fixture.write("_docs/guides/held.md", narrated_and_wrapped);
    for gate in ["no-self-narration", "prose-stays-unwrapped"] {
        fixture
            .cmd()
            .args(["gate", gate, "_docs/guides/held.md"])
            .args(foreign)
            .current_dir(fixture.path())
            .assert()
            .code(1)
            .stdout(predicate::str::contains("_docs/guides/held.md"))
            .stdout(predicate::str::contains("_docs/plans/").not());
    }
    std::fs::remove_file(fixture.path().join("_docs/guides/held.md")).unwrap();

    for gate in ["no-self-narration", "prose-stays-unwrapped"] {
        fixture
            .cmd()
            .args(["gate", gate])
            .args(foreign)
            .current_dir(fixture.path())
            .assert()
            .success();
    }
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

// ---------------------------------------------------------------------
// Subject filters. A gate judges what its row declares and what the
// command line adds, and it judges nothing its filter excludes, by either
// route.
// ---------------------------------------------------------------------

/// The trap ruff carries `--force-exclude` for: pre-commit passes changed
/// files explicitly, so an exclude that only applied to a walk would be an
/// exclude that never applied at all.
///
/// VERIFIES release:a-delivered-gate-reads-what-the-convention-owns
#[test]
fn an_excluded_path_passed_on_the_command_line_is_not_judged() {
    let fixture = Fixture::new();
    // A gate judges an instance, so the target carries one.
    fixture.install("knowledge-base");
    fixture.write("_docs/decisions/ADR-bad name.md", "# Record\n");

    // Without the exclude, the gate judges it and fails.
    fixture
        .cmd()
        .args([
            "gate",
            "adr-filename-shape",
            "_docs/decisions/ADR-bad name.md",
        ])
        .current_dir(fixture.path())
        .assert()
        .code(1);

    // Excluded, the same path passed the same way reports nothing.
    fixture
        .cmd()
        .args([
            "gate",
            "adr-filename-shape",
            "--exclude",
            "_docs/decisions/ADR-bad name.md",
            "_docs/decisions/ADR-bad name.md",
        ])
        .current_dir(fixture.path())
        .assert()
        .success();
}

/// The same guarantee by the other route, where the gate finds the path
/// itself rather than being handed it.
///
/// VERIFIES release:a-delivered-gate-reads-what-the-convention-owns
#[test]
fn an_excluded_path_a_gate_walks_to_is_not_judged() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    // A digest far over its budget, which the walking gate would report.
    fixture.write("deep/AGENTS.md", &"line\n".repeat(200));

    fixture
        .cmd()
        .args(["gate", "agents-digest-size"])
        .current_dir(fixture.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains("deep/AGENTS.md"));

    fixture
        .cmd()
        .args(["gate", "agents-digest-size", "--exclude", "deep/**"])
        .current_dir(fixture.path())
        .assert()
        .success();
}

/// VERIFIES release:a-delivered-gate-reads-what-the-convention-owns
///
/// A filter bounds what a gate judges, never what it reads to know what to
/// judge. Excluding the records would otherwise be an off switch.
#[test]
fn a_gate_still_reads_its_support_files_under_a_filter() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write(
        "_docs/reference/known-issues/KI-a-case.md",
        "---\nupstream: https://example.invalid/i\nstate: open\nfiling: gathering\n---\n# A case\n",
    );
    // Exclude the records themselves. The gate that resolves a suppression
    // against them still resolves it, because they are support.
    fixture
        .cmd()
        .args([
            "gate",
            "suppression-names-its-case",
            "--exclude",
            "_docs/reference/known-issues/**",
        ])
        .current_dir(fixture.path())
        .assert()
        .success();
}

#[test]
fn a_path_climbing_out_of_the_repository_is_refused() {
    let fixture = Fixture::new();
    // A gate judges an instance, so the target carries one.
    fixture.install("knowledge-base");
    fixture
        .cmd()
        .args(["gate", "adr-filename-shape", "../outside.md"])
        .current_dir(fixture.path())
        .assert()
        .code(64);
}

/// Pre-commit hands the message file by absolute path at the `commit-msg`
/// stage, and it sits outside the working tree by design. Refusing every
/// absolute path broke that wiring once; this holds the repair.
#[test]
fn an_absolute_path_is_accepted_because_pre_commit_passes_one() {
    let fixture = Fixture::new();
    // A gate judges an instance, so the target carries one.
    fixture.install("knowledge-base");
    let message = fixture.path().join("COMMIT_EDITMSG");
    std::fs::write(&message, "chore: a subject\n").unwrap();
    fixture
        .cmd()
        .args(["gate", "no-personal-path", message.to_str().unwrap()])
        .current_dir(fixture.path())
        .assert()
        .success();
}

/// An `sdd` invocation with no inherited `GIT_*` variable and no global or
/// system git configuration.
///
/// The containment check asks git where the git folder is. Under a
/// pre-commit hook of this repository, an inherited `GIT_DIR` would answer
/// for this repository instead of the scratch one, and a developer's own
/// configuration could change what git discovers.
fn without_git_env(mut cmd: assert_cmd::Command) -> assert_cmd::Command {
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(name);
        }
    }
    cmd.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null");
    cmd
}

/// Land an instance in `dir`, where a gate under test runs: a gate judges
/// an instance.
fn land_at(fixture: &Fixture, dir: &std::path::Path) {
    without_git_env(fixture.cmd())
        .args([
            "init",
            "--target",
            dir.to_str().unwrap(),
            "--profile",
            "knowledge-base",
            "--apply",
        ])
        .assert()
        .success();
}

/// Run git in `dir` alone and require it to succeed.
fn git_ok(dir: &std::path::Path, args: &[&str]) {
    let status = support::git(dir).args(args).status().unwrap();
    assert!(status.success(), "git {args:?} failed in {}", dir.display());
}

/// prek hands the message file relative to the working tree. In a linked
/// worktree the git folder is `<main checkout>/.git/worktrees/<name>`, so
/// that path climbs out through `..` and still names the repository's own
/// git folder.
#[test]
fn a_relative_message_path_in_a_linked_worktree_is_accepted() {
    let fixture = Fixture::new();
    let parent = tempfile::tempdir().unwrap();
    let main = parent.path().join("main");
    std::fs::create_dir(&main).unwrap();
    git_ok(&main, &["init", "-q"]);
    std::fs::write(main.join("README.md"), "A readme.\n").unwrap();
    git_ok(&main, &["add", "-A"]);
    git_ok(&main, &["commit", "-q", "-m", "x"]);
    git_ok(&main, &["worktree", "add", "-q", "../linked"]);
    let linked = parent.path().join("linked");
    land_at(&fixture, &linked);
    std::fs::write(
        main.join(".git/worktrees/linked/COMMIT_EDITMSG"),
        "fix: a subject\n",
    )
    .unwrap();
    without_git_env(fixture.cmd())
        .args([
            "gate",
            "no-personal-path",
            "../main/.git/worktrees/linked/COMMIT_EDITMSG",
        ])
        .current_dir(&linked)
        .assert()
        .success();
}

/// The repository's own git folder is the one place a climbing path may
/// reach. Any other file outside the repository stays refused, though it
/// exists, and so does the git folder of another repository.
#[test]
fn a_relative_path_out_of_the_repository_is_still_refused() {
    let fixture = Fixture::new();
    let parent = tempfile::tempdir().unwrap();
    let repository = parent.path().join("repository");
    let other = parent.path().join("other");
    for dir in [&repository, &other] {
        std::fs::create_dir(dir).unwrap();
        git_ok(dir, &["init", "-q"]);
    }
    std::fs::write(parent.path().join("outside.txt"), "outside\n").unwrap();
    std::fs::write(other.join(".git/COMMIT_EDITMSG"), "fix: a subject\n").unwrap();
    land_at(&fixture, &repository);
    for path in ["../outside.txt", "../other/.git/COMMIT_EDITMSG"] {
        without_git_env(fixture.cmd())
            .args(["gate", "no-personal-path", path])
            .current_dir(&repository)
            .assert()
            .code(64)
            .stderr(predicate::str::contains("climbs out of the repository"));
    }
}

/// The absolute form pre-commit passes keeps working beside the relative
/// form prek passes, from a linked worktree as well.
#[test]
fn an_absolute_message_path_is_still_accepted() {
    let fixture = Fixture::new();
    let parent = tempfile::tempdir().unwrap();
    let main = parent.path().join("main");
    std::fs::create_dir(&main).unwrap();
    git_ok(&main, &["init", "-q"]);
    std::fs::write(main.join("README.md"), "A readme.\n").unwrap();
    git_ok(&main, &["add", "-A"]);
    git_ok(&main, &["commit", "-q", "-m", "x"]);
    git_ok(&main, &["worktree", "add", "-q", "../linked"]);
    let message = main.join(".git/worktrees/linked/COMMIT_EDITMSG");
    std::fs::write(&message, "fix: a subject\n").unwrap();
    land_at(&fixture, &parent.path().join("linked"));
    without_git_env(fixture.cmd())
        .args(["gate", "no-personal-path", message.to_str().unwrap()])
        .current_dir(parent.path().join("linked"))
        .assert()
        .success();
}

#[test]
fn a_malformed_pattern_is_a_usage_error() {
    let fixture = Fixture::new();
    // A gate judges an instance, so the target carries one.
    fixture.install("knowledge-base");
    fixture
        .cmd()
        .args(["gate", "adr-filename-shape", "--exclude", "!negated"])
        .current_dir(fixture.path())
        .assert()
        .code(64);
}

#[test]
fn a_repeated_flag_adds_each_pattern() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write("a/AGENTS.md", &"line\n".repeat(200));
    fixture.write("b/AGENTS.md", &"line\n".repeat(200));

    fixture
        .cmd()
        .args([
            "gate",
            "agents-digest-size",
            "--exclude",
            "a/**",
            "--exclude",
            "b/**",
        ])
        .current_dir(fixture.path())
        .assert()
        .success();
}

#[test]
fn explain_names_the_deciding_pattern_and_the_types_selector() {
    let fixture = Fixture::new();
    let assert = fixture
        .cmd()
        .args(["gate", "--explain", "_docs/decisions/ADR-a-choice.md"])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();

    assert!(
        stdout.contains("judges       adr-filename-shape"),
        "the row that judges it is missing:\n{stdout}"
    );
    assert!(
        stdout.contains("skipped      no-self-narration"),
        "the excluded row does not name its exclude:\n{stdout}"
    );
    assert!(
        stdout.contains("not included comparison-legend"),
        "an include miss is not reported as such:\n{stdout}"
    );
    assert!(
        stdout.contains("types: [markdown]"),
        "the second selector pre-commit applies is not shown:\n{stdout}"
    );
    assert!(
        stdout.contains("note: pre-commit also applies"),
        "the answer does not say what it is not:\n{stdout}"
    );
}

#[test]
fn explain_needs_no_gate_id_and_conflicts_with_list() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args(["gate", "--explain", "README.md"])
        .current_dir(fixture.path())
        .assert()
        .success();
    fixture
        .cmd()
        .args(["gate", "--explain", "README.md", "--list"])
        .current_dir(fixture.path())
        .assert()
        .failure();
}

/// The leak check judges the whole project again, which is what v0.6.5 took
/// and what the declaration makes safe to give back.
///
/// SATISFIES docs-foundations:a-document-carries-no-personal-path
#[test]
fn the_leak_check_reports_a_home_directory_in_a_root_readme() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    // Assembled rather than written out, so this source file carries no
    // personal path of its own. The gate judges it now.
    fixture.write(
        "README.md",
        &format!("Run it from {}/ada/projects.\n", "/ho".to_owned() + "me"),
    );

    // v0.6.5 anchored this row to the documentation root, so the path
    // below was outside what the gate would judge however it was reached.
    fixture
        .cmd()
        .args(["gate", "no-personal-path", "README.md"])
        .current_dir(fixture.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains("README.md"));

    // And pre-commit reaches it: the rendered row carries no `files:`, so
    // `types: [text]` alone selects, which is the breadth being restored.
    let assert = fixture
        .cmd()
        .args(["gate", "--explain", "README.md"])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("judges       no-personal-path"),
        "the leak check does not judge a root README:\n{stdout}"
    );
}

#[test]
fn a_reserved_path_still_stops_the_leak_check() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    // Assembled rather than written out, so this source file carries no
    // personal path of its own. The gate judges it now.
    fixture.write(
        "README.md",
        &format!("Run it from {}/ada/projects.\n", "/ho".to_owned() + "me"),
    );
    fixture.write(
        ".spec-driven-docs/config.yaml",
        "reserved:\n  - README.md\ngates: {}\n",
    );

    fixture
        .cmd()
        .args(["gate", "no-personal-path", "README.md"])
        .current_dir(fixture.path())
        .assert()
        .success();
}

/// What `suppression-rule-without-a-parser` rests on. Its rewritten gate
/// sweeps every `KI-` token and resolves it against the records, and this
/// convention cannot tell a citation from a test fixture that builds a fake
/// record. The project can, and this proves the three things that item
/// needs: a reserved fixture leaves the subject set, a non-reserved source
/// path stays in it, and the records stay readable as support.
#[test]
fn a_reserved_fixture_is_absent_from_the_suppression_subject_set() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write(
        "_docs/reference/known-issues/KI-a-real-case.md",
        "---\nupstream: https://example.invalid/i\nstate: open\nfiling: gathering\n---\n# A case\n",
    );
    // A fixture naming a record that does not exist, and a source file
    // whose suppression names the record that does.
    fixture.write("tests/fixtures/build.rs", "// KI-a-fabricated-case\n");
    fixture.write("src/real.rs", "// masked for KI-a-real-case\n");
    fixture.write(
        ".spec-driven-docs/config.yaml",
        "reserved:\n  - tests/fixtures/**\ngates: {}\n",
    );

    let assert = fixture
        .cmd()
        .args(["gate", "--explain", "tests/fixtures/build.rs"])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("skipped      suppression-names-its-case"),
        "the reserved fixture is still in the gate's subject set:\n{stdout}"
    );

    let assert = fixture
        .cmd()
        .args(["gate", "--explain", "src/real.rs"])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("judges       suppression-names-its-case"),
        "a non-reserved source path left the subject set too:\n{stdout}"
    );

    // The records are support, so reserving a subject path does not stop the
    // gate resolving a case against them.
    fixture
        .cmd()
        .args(["gate", "suppression-names-its-case"])
        .current_dir(fixture.path())
        .assert()
        .success();
}

/// Both outcomes of the citation check, through the real binary.
///
/// The gate reads no language, so the fabricated citation below sits in a
/// file no suffix table ever named. The documentation root is excluded by
/// the registry row, which is why the record itself is not read as a
/// citation of its own name.
///
/// VERIFIES spec-to-code:a-suppression-names-its-case
#[test]
fn a_cited_case_fails_until_its_record_exists() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write("scripts/publish", "# masked for KI-a-real-case\n");

    fixture
        .cmd()
        .args(["gate", "suppression-names-its-case"])
        .current_dir(fixture.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "scripts/publish:1: KI-a-real-case resolves to no record",
        ));

    fixture.write(
        "_docs/reference/known-issues/KI-a-real-case.md",
        "---\nupstream: https://example.invalid/i\nstate: open\nfiling: gathering\n---\n# A case\n",
    );
    fixture
        .cmd()
        .args(["gate", "suppression-names-its-case"])
        .current_dir(fixture.path())
        .assert()
        .success();
}

/// The deliberate loss, asserted so a later reader sees it was chosen. A
/// suppression carrying neither a case nor a reason is the judgment of the
/// linter that owns the language.
#[test]
fn a_suppression_carrying_no_case_is_another_tools_business() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write("src/lib.rs", "#[allow(dead_code)]\nfn unused() {}\n");
    fixture.write("app.py", "import os  # noqa: F401\n");

    fixture
        .cmd()
        .args(["gate", "suppression-names-its-case"])
        .current_dir(fixture.path())
        .assert()
        .success();
}

/// Every gate that finds its own subjects by reading a directory honours the
/// declaration too.
///
/// The source-text inventory in `tests/canon.rs` cannot see a
/// `read_dir_utf8` route, and four gates took one. This asserts the
/// behaviour instead of the shape of the code.
///
/// SATISFIES instance:the-project-declares-what-its-gates-judge
#[test]
fn a_reserved_path_leaves_the_subject_set_of_a_self_discovering_gate() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");

    // A spec far past the size cap, a decision record past the word cap, and
    // a known-issue record with no state. Each is found by its gate reading
    // a directory, not by a path anyone passes.
    fixture.write(
        "_docs/specs/SPEC-oversized.md",
        &format!(
            "# SPEC oversized\n\n{}",
            "A line about a rule.\n".repeat(400)
        ),
    );
    fixture.write(
        "_docs/decisions/ADR-a-long-record.md",
        &format!("# A long record\n\n{}", "word ".repeat(600)),
    );
    fixture.write(
        "_docs/reference/known-issues/KI-a-shapeless-case.md",
        "# no front matter at all\n",
    );

    let cases = [
        ("spec-size-cap", "_docs/specs/SPEC-oversized.md"),
        ("adr-word-cap", "_docs/decisions/ADR-a-long-record.md"),
        (
            "ki-state",
            "_docs/reference/known-issues/KI-a-shapeless-case.md",
        ),
    ];

    for (gate, path) in cases {
        fixture.write(".spec-driven-docs/config.yaml", "reserved: []\ngates: {}\n");
        fixture
            .cmd()
            .args(["gate", gate])
            .current_dir(fixture.path())
            .assert()
            .code(1);

        fixture.write(
            ".spec-driven-docs/config.yaml",
            &format!("reserved:\n  - '{path}'\ngates: {{}}\n"),
        );
        fixture
            .cmd()
            .args(["gate", gate])
            .current_dir(fixture.path())
            .assert()
            .success();
    }
}

/// A `codebase` instance keeps its records under `docs/`, so a filter built
/// against a fixed `_docs` would drop every path pre-commit passes and the
/// gate would silently judge nothing.
#[test]
fn a_filename_selected_gate_judges_under_the_recorded_docs_root() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    fixture.write("docs/decisions/ADR-bad name.md", "# Record\n");

    fixture
        .cmd()
        .args([
            "gate",
            "adr-filename-shape",
            "docs/decisions/ADR-bad name.md",
        ])
        .current_dir(fixture.path())
        .assert()
        .code(1);
}

/// A positional value is a file to judge or a record root to resolve.
/// Filtering the root drops it, and the gate then falls back to the default
/// location and reports nothing about the records it was pointed at.
#[test]
fn an_extra_record_root_reaches_the_gate_unfiltered() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    // A record outside the docs root, in a directory the gate's include
    // pattern does not match.
    fixture.write(
        "fixtures/KI-a-shapeless-case.md",
        "# no front matter at all\n",
    );

    fixture
        .cmd()
        .args(["gate", "ki-state", "fixtures"])
        .current_dir(fixture.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains("fixtures/KI-a-shapeless-case.md"));
}

/// Reserving every spec is an answer, not a moved layout. Both layout
/// predicates read the unfiltered set.
#[test]
fn reserving_every_spec_is_not_a_layout_failure() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write(
        ".spec-driven-docs/config.yaml",
        "reserved:\n  - '_docs/specs/**'\ngates: {}\n",
    );

    for gate in [
        "spec-verify-hooks-exist",
        "spec-size-cap",
        "spec-rule-id-unique",
    ] {
        fixture
            .cmd()
            .args(["gate", gate])
            .current_dir(fixture.path())
            .assert()
            .success();
    }
}

/// A nested brace alternation renders as something matching nothing the
/// matcher judges, so the grammar refuses it rather than break the superset
/// contract.
#[test]
fn a_nested_brace_alternation_is_refused() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write(
        ".spec-driven-docs/config.yaml",
        "reserved:\n  - '{{a,b},{c,d}}.md'\ngates: {}\n",
    );

    fixture
        .cmd()
        .args(["gate", "ki-state"])
        .current_dir(fixture.path())
        .assert()
        .code(64);
}

/// An absolute name for a file inside the repository is the same file, and
/// a declaration only ever writes the relative one.
#[test]
fn a_reserved_path_stays_reserved_under_its_absolute_name() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write("_docs/private.md", "Nothing here.\n");
    fixture.write(
        ".spec-driven-docs/config.yaml",
        "reserved:\n  - '_docs/private.md'\ngates: {}\n",
    );
    let absolute = fixture.path().join("_docs/private.md");

    let assert = fixture
        .cmd()
        .args(["gate", "--explain", absolute.to_str().unwrap()])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("(reserved)"),
        "the absolute name walked past the reservation:\n{stdout}"
    );
}

/// A project's own include is a whitelist it wrote against this gate
/// knowingly, so it binds even where the gate discovered the set itself.
#[test]
fn a_project_include_narrows_a_self_discovering_gate() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write(
        "_docs/specs/SPEC-oversized.md",
        &format!(
            "# SPEC oversized\n\n{}",
            "A line about a rule.\n".repeat(400)
        ),
    );

    // Undeclared, the gate discovers and reports it.
    fixture
        .cmd()
        .args(["gate", "spec-size-cap"])
        .current_dir(fixture.path())
        .assert()
        .code(1);

    // Narrowed to another spec, it does not.
    fixture.write(
        ".spec-driven-docs/config.yaml",
        "reserved: []\ngates:\n  spec-size-cap:\n    include:\n      - '_docs/specs/SPEC-instance.md'\n",
    );
    fixture
        .cmd()
        .args(["gate", "spec-size-cap"])
        .current_dir(fixture.path())
        .assert()
        .success();
}

/// A reservation is written against a name, so it binds that name however
/// it is spelled. Resolving the path instead would rewrite a link to its
/// target and let the absolute spelling walk past.
#[test]
fn a_reserved_symlink_stays_reserved_under_its_absolute_name() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write("real.md", "Nothing here.\n");
    std::os::unix::fs::symlink("real.md", fixture.path().join("alias.md")).unwrap();
    fixture.write(
        ".spec-driven-docs/config.yaml",
        "reserved:\n  - 'alias.md'\ngates: {}\n",
    );

    for spelling in [
        "alias.md".to_string(),
        fixture
            .path()
            .join("alias.md")
            .to_str()
            .unwrap()
            .to_string(),
    ] {
        let assert = fixture
            .cmd()
            .args(["gate", "--explain", &spelling])
            .current_dir(fixture.path())
            .assert()
            .success();
        let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
        assert!(
            stdout.contains("(reserved)"),
            "the reservation did not bind {spelling}:\n{stdout}"
        );
    }
}

/// `--explain` answers with the rule the gate actually applies. An
/// always-run gate discovers its own subjects, so the registry include does
/// not narrow them.
#[test]
fn explain_answers_with_the_rule_a_self_discovering_gate_applies() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write(
        "fixtures/KI-a-shapeless-case.md",
        "# no front matter at all\n",
    );

    // The gate judges it when pointed at the root.
    fixture
        .cmd()
        .args(["gate", "ki-state", "fixtures"])
        .current_dir(fixture.path())
        .assert()
        .code(1);

    let assert = fixture
        .cmd()
        .args(["gate", "--explain", "fixtures/KI-a-shapeless-case.md"])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("not discovered ki-state"),
        "explain does not say the gate reaches this path only when pointed at it:\n{stdout}"
    );
}

/// An always-run gate is not necessarily one that discovers its own
/// subjects. `agents-digest-size` runs always and still judges what the
/// walk hands it, which the registry include narrows, so `--explain` must
/// not answer for it with the retained rule.
#[test]
fn explain_answers_with_the_rule_a_walking_gate_applies() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");

    let assert = fixture
        .cmd()
        .args(["gate", "--explain", "README.md"])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("not included agents-digest-size"),
        "explain claims a walking gate ignores its include:\n{stdout}"
    );
}

/// An operator who entered through a symlinked checkout types that
/// spelling, and a reservation must still bind.
#[test]
fn a_reservation_binds_through_a_symlinked_checkout_root() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write("_docs/private.md", "Nothing here.\n");
    fixture.write(
        ".spec-driven-docs/config.yaml",
        "reserved:\n  - '_docs/private.md'\ngates: {}\n",
    );

    let link = std::env::temp_dir().join(format!("sdd-link-{}", std::process::id()));
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(fixture.path(), &link).unwrap();

    let through_link = link.join("_docs/private.md");
    let assert = fixture
        .cmd()
        .args(["gate", "--explain", through_link.to_str().unwrap()])
        .current_dir(&link)
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    let _ = std::fs::remove_file(&link);
    assert!(
        stdout.contains("(reserved)"),
        "the symlinked checkout spelling walked past the reservation:\n{stdout}"
    );
}

/// A gate whose subject set is one fixed file must not claim every path it
/// does not exclude. The answer for a discovering gate is three-valued:
/// what it discovers, what it excludes, and what it reaches only when
/// pointed at it.
#[test]
fn explain_does_not_overclaim_for_a_fixed_subject_gate() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");

    let assert = fixture
        .cmd()
        .args(["gate", "--explain", "README.md"])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();

    for gate in ["instance-manifest", "spec-size-cap", "tracking-registry"] {
        assert!(
            !stdout.contains(&format!("judges       {gate}")),
            "{gate} cannot judge README.md and explain says it does:\n{stdout}"
        );
        assert!(
            stdout.contains(&format!("not discovered {gate}")),
            "{gate} is missing its three-valued answer:\n{stdout}"
        );
    }

    // And the answer stays right where the gate really does judge.
    let assert = fixture
        .cmd()
        .args(["gate", "--explain", ".spec-driven-docs/manifest.json"])
        .current_dir(fixture.path())
        .assert()
        .success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("judges       instance-manifest"),
        "explain lost the true answer:\n{stdout}"
    );
    assert!(
        stdout.contains("`not discovered` means outside the gate's own set"),
        "the answer does not say what `not discovered` means:\n{stdout}"
    );
    assert!(
        stdout.contains("others read one fixed location and never will"),
        "the answer claims every discovering gate can be redirected:\n{stdout}"
    );
}

const TRAILING_SPEC: &str = "# Sample Specification\n\n## Purpose\n\nRules.\n\n## Requirements\n\n### `sample:works` — Sample works\n\nThe sample MUST work.\n\n#### Scenario: Run\n\n- GIVEN input\n- WHEN run\n- THEN output\n\nVerify: reviewer confirms it works\n\n## Unenforced rules\n\n| Rule | Why no command |\n| --- | --- |\n| `sample:works` | judgment |\n";

/// VERIFIES docs-specs:a-spec-follows-the-heading-shape
///
/// A heading after the requirements other than `## Unenforced` fails the
/// gate, which names the heading and where it moves.
#[test]
fn a_trailing_section_fails_the_gate() {
    let fixture = Fixture::new();
    // A gate judges an instance, so the target carries one.
    fixture.install("knowledge-base");
    fixture.write("_docs/specs/SPEC-sample.md", TRAILING_SPEC);
    fixture
        .cmd()
        .args([
            "gate",
            "spec-trailing-section",
            "_docs/specs/SPEC-sample.md",
        ])
        .current_dir(fixture.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "FAIL docs-specs:a-spec-follows-the-heading-shape _docs/specs/SPEC-sample.md:21: `## Unenforced rules` follows the requirements; rename it to `## Unenforced`",
        ))
        .stdout(predicate::str::contains("WARN").not());
}

/// VERIFIES release:a-delivered-gate-reads-what-the-convention-owns
///
/// Every gate of the registry, over a tree many of them refuse: with every
/// path excluded, none judges anything.
#[test]
fn no_gate_judges_a_path_its_filter_excludes() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let long = format!("# T\n\n{}", "A line,\nwrapped by hand.\n\n".repeat(200));
    for path in [
        "deep/AGENTS.md",
        "method/long.md",
        "_docs/specs/SPEC-broken.md",
        "_docs/decisions/ADR-bad name.md",
        "_docs/reference/known-issues/KI-broken.md",
        "_docs/guides/long.md",
    ] {
        fixture.write(path, &long);
    }
    fixture.write("_docs/reference/tracking.yaml", "no registry\n");

    let run = |gate: &str, extra: &[&str]| {
        fixture
            .cmd()
            .args(["gate", gate])
            .args(extra)
            .current_dir(fixture.path())
            .output()
            .unwrap()
    };
    let mut refused = 0;
    for gate in spec_driven_docs::gates::GATES {
        let id = gate.id.to_string();
        refused += usize::from(!run(&id, &[]).status.success());
        let output = run(&id, &["--exclude", "**"]);
        assert!(
            output.status.success(),
            "{id} judged an excluded path: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    assert!(refused > 5, "only {refused} gates refuse the tree");
}
