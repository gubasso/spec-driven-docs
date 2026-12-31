//! Integration: `sdd init` installs, previews, refuses, and rolls back.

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
fn installs_both_profiles_and_they_verify() {
    for (profile, root) in [("codebase", "docs"), ("knowledge-base", "_docs")] {
        let fixture = Fixture::new();
        fixture.install(profile);
        assert!(
            fixture
                .path()
                .join(root)
                .join("specs/SPEC-instance.md")
                .is_file()
        );
        assert!(
            fixture
                .path()
                .join(root)
                .join(".markdownlint-cli2.jsonc")
                .is_file()
        );
        assert!(
            !fixture
                .path()
                .join(".spec-driven-docs/markdownlint")
                .exists(),
            "the retired lint directory was landed"
        );
        assert!(!fixture.path().join(".spec-driven-docs/upstreams").exists());
        fixture
            .cmd()
            .args(["verify", "--target", &fixture.target()])
            .assert()
            .success()
            .stdout(predicate::str::contains("OK spec-driven-docs"));
    }
}

/// VERIFIES budget-debt:debt-is-created-by-an-explicit-act
#[test]
fn initialization_writes_no_debt_file() {
    let fixture = Fixture::new();
    // The corpus arrives after the landing: a settled corpus is a
    // migration, which this verb no longer serves. What is under test is
    // that no landing creates debt, and that holds either way.
    fixture.install("knowledge-base");
    fixture.write("method/legacy.md", &"line\n".repeat(400));
    fixture.write("_docs/specs/SPEC-legacy.md", &"line\n".repeat(400));
    assert!(
        !fixture.path().join(".spec-driven-docs/debt.yaml").exists(),
        "the install baselined the inherited corpus"
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

#[test]
fn installs_into_a_target_with_spaces() {
    let parent = tempfile::tempdir().unwrap();
    let spaced = parent.path().join("codebase with spaces");
    std::fs::create_dir_all(spaced.join(".git")).unwrap();
    let home = tempfile::tempdir().unwrap();
    let mut command = assert_cmd::Command::cargo_bin("sdd").unwrap();
    // A landing keeps its plan and its journal under the state root, so
    // this case gets its own rather than the invoking user's.
    command
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("XDG_CACHE_HOME", home.path().join("cache"))
        .env("SDD_OFFLINE", "1");
    command
        .args([
            "init",
            "--target",
            spaced.to_str().unwrap(),
            "--profile",
            "codebase",
            "--apply",
        ])
        .assert()
        .success();
    assert!(spaced.join("docs/specs").is_dir());
}

#[test]
fn reinstall_is_byte_stable() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let before = fixture.tree_digest();
    fixture.install("knowledge-base");
    assert_eq!(before, fixture.tree_digest(), "reinstall changed bytes");
}

#[test]
fn an_adopted_edit_survives_reinstall_and_reports_drift_until_rerecorded() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let spec = "_docs/specs/SPEC-instance.md";
    let edited = fixture.read(spec) + "\nLocal addition.\n";
    fixture.write(spec, &edited);

    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "DRIFT adopted file requires reconciliation",
        ));

    fixture.install("knowledge-base");
    assert_eq!(
        fixture.read(spec),
        edited,
        "reinstall rewrote an adopted file"
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success()
        .stdout(predicate::str::contains("DRIFT").not());
}

#[test]
fn a_non_empty_target_without_an_instance_defaults_to_dry_run() {
    let fixture = Fixture::new();
    fixture.write("README.md", "# Existing project\n");
    let digest = fixture.tree_digest();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("re-run with --apply"))
        .stdout(predicate::str::contains("DRY RUN: no files written"));
    assert_eq!(digest, fixture.tree_digest());
}

#[test]
fn an_explicit_dry_run_writes_nothing() {
    let fixture = Fixture::new();
    let digest = fixture.tree_digest();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
            "--dry-run",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("DRY RUN: no files written"));
    assert_eq!(digest, fixture.tree_digest());
}

#[test]
fn rejects_relative_and_root_targets() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args(["init", "--target", "relative/path", "--profile", "codebase"])
        .assert()
        .code(64)
        .stderr(predicate::str::contains("target must be absolute"));
    fixture
        .cmd()
        .args(["init", "--target", "/", "--profile", "codebase"])
        .assert()
        .code(64)
        .stderr(predicate::str::contains("refusing root target"));
}

/// VERIFIES release:the-canon-is-an-ordinary-instance
///
/// A checkout of this crate, and a repository nested inside one, land like
/// any target.
#[test]
fn init_lands_in_the_canon_checkout() {
    let canon = Fixture::new();
    canon.write("Cargo.toml", "[package]\nname = \"spec-driven-docs\"\n");
    canon.write("inner/.git/keep", "");
    for target in [canon.target(), format!("{}/inner", canon.target())] {
        canon
            .cmd()
            .args([
                "init",
                "--target",
                &target,
                "--profile",
                "knowledge-base",
                "--apply",
            ])
            .assert()
            .success();
        canon
            .cmd()
            .args(["verify", "--target", &target])
            .assert()
            .success();
    }
}

#[test]
fn an_unknown_profile_is_a_clap_error() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "strictest",
        ])
        .assert()
        .code(2);
}

#[test]
fn splicing_preserves_every_byte_outside_the_markers() {
    let fixture = Fixture::new();
    let config = "# above the sequence\nrepos:\n  # a hand comment\n  - repo: https://example.invalid/hooks\n    rev: v1 # trailing\nci:\n  autofix_prs: false\n";
    fixture.write(".pre-commit-config.yaml", config);
    fixture.install("knowledge-base");
    let spliced = fixture.read(".pre-commit-config.yaml");
    assert!(spliced.starts_with("# above the sequence\nrepos:\n  # a hand comment\n"));
    assert!(spliced.contains("    rev: v1 # trailing\n# BEGIN spec-driven-docs managed\n"));
    assert!(spliced.contains("# END spec-driven-docs managed\nci:\n  autofix_prs: false\n"));
    assert!(spliced.contains("entry: sdd gate adr-filename-shape"));
    assert!(spliced.contains("entry: sdd verify"));
}

/// VERIFIES release:the-delivered-gate-set-is-declared-once
#[test]
fn every_registered_gate_is_wired_into_the_block() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    let config = fixture.read(".pre-commit-config.yaml");
    for gate in spec_driven_docs::gates::GATES {
        assert!(
            config.contains(&format!("- id: {}\n", gate.id)),
            "{} is unwired",
            gate.id
        );
    }
    assert!(
        config.contains("files: '^docs/decisions/[^/]*\\.md$'"),
        "docs_root not substituted"
    );
}

#[test]
fn malformed_markers_are_refused_byte_untouched() {
    for config in [
        "repos:\n# BEGIN spec-driven-docs managed\n",
        "repos:\n# END spec-driven-docs managed\n",
        "repos:\n# END spec-driven-docs managed\n# BEGIN spec-driven-docs managed\n",
        "repos:\n# BEGIN spec-driven-docs managed\n# END spec-driven-docs managed\n# BEGIN spec-driven-docs managed\n# END spec-driven-docs managed\n",
    ] {
        let fixture = Fixture::new();
        fixture.write(".pre-commit-config.yaml", config);
        let digest = fixture.tree_digest();
        fixture
            .cmd()
            .args([
                "init",
                "--target",
                &fixture.target(),
                "--profile",
                "codebase",
                "--apply",
            ])
            .assert()
            .code(65);
        assert_eq!(
            digest,
            fixture.tree_digest(),
            "a refused install changed bytes"
        );
    }
}

#[test]
fn a_config_without_a_repos_key_is_refused() {
    let fixture = Fixture::new();
    fixture.write(".pre-commit-config.yaml", "ci:\n  autofix_prs: false\n");
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--apply",
        ])
        .assert()
        .code(65)
        .stderr(predicate::str::contains("no top-level repos: key"));
}

#[test]
fn a_symlinked_destination_is_refused_and_nothing_is_written() {
    let fixture = Fixture::new();
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), fixture.path().join("_docs")).unwrap();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
            "--apply",
        ])
        .assert()
        .code(73)
        .stderr(predicate::str::contains(
            "escapes the target through a symlink",
        ));
    assert!(
        !fixture.path().join(".spec-driven-docs").exists(),
        "refusal still wrote files"
    );
}

#[test]
fn a_directory_at_a_file_destination_is_refused() {
    let fixture = Fixture::new();
    std::fs::create_dir_all(fixture.path().join("_docs/specs/SPEC-instance.md")).unwrap();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
            "--apply",
        ])
        .assert()
        .code(73)
        .stderr(predicate::str::contains("not a regular file"));
}

#[test]
fn a_dangling_symlink_counts_as_content() {
    let fixture = Fixture::new();
    std::os::unix::fs::symlink("/nonexistent-target", fixture.path().join("dangling")).unwrap();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("DRY RUN"));
}

/// VERIFIES staging:one-documentation-root-serves-the-run
#[test]
fn a_reinstall_under_another_profile_refuses_rather_than_moving_the_root() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let digest = fixture.tree_digest();

    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--apply",
        ])
        .assert()
        .code(73)
        .stderr(predicate::str::contains("knowledge-base"))
        .stderr(predicate::str::contains("migration"));
    assert_eq!(
        digest,
        fixture.tree_digest(),
        "a refused profile move changed bytes"
    );
}

/// VERIFIES staging:an-unattributed-collision-refuses-first
#[test]
fn a_managed_destination_nothing_accounts_for_refuses_before_the_first_write() {
    let fixture = Fixture::new();
    // A managed destination this tool did not write, in a target with no
    // record to vouch for it. The landing has no way to tell it from
    // somebody's own work, so it refuses rather than guessing.
    fixture.write(
        "_docs/.markdownlint-cli2.jsonc",
        "{ \"somebody\": \"else\" }\n",
    );
    let digest = fixture.tree_digest();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
            "--apply",
        ])
        .assert()
        .code(73)
        .stderr(predicate::str::contains("hold bytes no record vouches for"))
        .stderr(predicate::str::contains("_docs/.markdownlint-cli2.jsonc"));
    assert_eq!(
        digest,
        fixture.tree_digest(),
        "a refusal before the first write changed bytes"
    );
}

/// VERIFIES distribution:initialization-preserves-project-content
#[test]
fn a_local_spec_claiming_a_seeded_rule_id_is_reported_by_verify() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    // The landing writes what it renders. A second spec claiming a seeded
    // rule ID is the project's own state, and the verifier is what reports
    // it: a landing that refused here would be judging the corpus.
    fixture.write(
        "_docs/specs/SPEC-copy.md",
        "# Copy Specification\n\n### `instance:the-manifest-stays-readable` — Duplicated\n\nVerify: `true`\n",
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .failure()
        .stdout(predicate::str::contains("duplicate rule ID in local specs"));
}

#[test]
fn creates_a_root_agents_file_with_the_managed_block() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let agents = fixture.read("AGENTS.md");
    assert!(agents.contains("<!-- BEGIN spec-driven-docs docs -->"));
    assert!(agents.contains("<!-- END spec-driven-docs docs -->"));
    assert!(agents.contains(
        "Read the writing style before you author or edit prose: `sdd method writing-style`."
    ));
    assert!(agents.contains(
        "Name a document by a slug drawn from its subject, never by a number. Where its directory holds documents with no kind prefix, give that directory a `README.md`"
    ));
    assert!(!agents.contains("simple-english"));
}

/// A file the landing creates opens with a title, because the linter's
/// default refuses a Markdown file whose first line is not one. A file the
/// project already keeps is the project's, and its first line stays.
#[test]
fn a_created_agents_file_is_titled_and_an_existing_one_keeps_its_first_line() {
    let created = Fixture::new();
    created.install("codebase");
    assert!(
        created
            .read("AGENTS.md")
            .starts_with("# AGENTS\n\n<!-- BEGIN spec-driven-docs docs -->\n")
    );

    let kept = Fixture::new();
    kept.write("AGENTS.md", "Local policy, no heading.\n");
    kept.install("codebase");
    assert!(
        kept.read("AGENTS.md")
            .starts_with("Local policy, no heading.\n\n<!-- BEGIN")
    );
}

/// Gathering reads and never writes, so a preview leaves an absent host
/// absent, and the same choices applied write the titled candidate.
#[test]
fn a_preview_leaves_an_absent_agents_file_absent() {
    let fixture = Fixture::new();
    let digest = fixture.tree_digest();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--dry-run",
        ])
        .assert()
        .success();
    assert!(!fixture.path().join("AGENTS.md").exists());
    assert_eq!(digest, fixture.tree_digest());

    fixture.install("codebase");
    assert!(fixture.read("AGENTS.md").starts_with("# AGENTS\n\n"));
}

/// An empty file exists, so it is the project's and gets no title.
#[test]
fn an_existing_empty_agents_file_receives_the_block_without_a_title() {
    let fixture = Fixture::new();
    fixture.write("AGENTS.md", "");
    fixture.install("codebase");
    let agents = fixture.read("AGENTS.md");
    assert!(
        agents.starts_with("<!-- BEGIN spec-driven-docs docs -->\n"),
        "{agents}"
    );
    assert!(!agents.contains("# AGENTS"), "{agents}");
}

/// A root configuration is the project's to keep: the seed yields, the
/// landing says so, and the instance verifies without it.
#[test]
fn a_root_markdownlint_configuration_makes_the_seed_yield() {
    let fixture = Fixture::new();
    fixture.write(".markdownlint.yaml", "MD041: false\n");
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--apply",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            ".markdownlint-cli2.jsonc was not seeded, because the target root already holds .markdownlint.yaml",
        ));
    assert!(!fixture.path().join(".markdownlint-cli2.jsonc").exists());
    assert_eq!(fixture.read(".markdownlint.yaml"), "MD041: false\n");
    assert!(
        !fixture
            .read(".spec-driven-docs/manifest.json")
            .contains("\"destination\": \".markdownlint-cli2.jsonc\"")
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

#[test]
fn an_existing_agents_file_keeps_every_byte_outside_the_markers() {
    let fixture = Fixture::new();
    fixture.write("AGENTS.md", "# Project\n\nLocal policy the project owns.\n");
    fixture.install("codebase");
    let agents = fixture.read("AGENTS.md");
    assert!(agents.starts_with("# Project\n\nLocal policy the project owns.\n"));
    assert!(agents.contains("<!-- BEGIN spec-driven-docs docs -->"));
    // A reinstall is byte-stable.
    let before = fixture.tree_digest();
    fixture.install("codebase");
    assert_eq!(before, fixture.tree_digest(), "reinstall changed AGENTS.md");
}

#[test]
fn a_symlinked_agents_file_is_refused() {
    let fixture = Fixture::new();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("AGENTS.md"), "# elsewhere\n").unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("AGENTS.md"),
        fixture.path().join("AGENTS.md"),
    )
    .unwrap();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
            "--apply",
        ])
        .assert()
        .code(73)
        .stderr(predicate::str::contains("AGENTS.md is a symlink"));
    assert_eq!(
        std::fs::read_to_string(outside.path().join("AGENTS.md")).unwrap(),
        "# elsewhere\n",
        "the install wrote through the symlink"
    );
}

/// The declared location: the flag records its value, and an omitted flag
/// never clears it. `sdd upgrade` reinstalls with no flag at all, so
/// "absent means the default" would erase it on every upgrade.
#[test]
fn the_declared_location_is_recorded_and_preserved() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--apply",
            "--docs-scratch",
            "../beside-the-checkout",
        ])
        .assert()
        .success();

    let recorded = |fixture: &Fixture| -> serde_json::Value {
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap()
    };
    let manifest = recorded(&fixture);
    assert_eq!(manifest["docs_scratch"], "../beside-the-checkout");

    // A reinstall with no flag keeps it.
    fixture.install("codebase");
    let again = recorded(&fixture);
    assert_eq!(again["docs_scratch"], manifest["docs_scratch"]);

    // And a later flag replaces the value.
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--apply",
            "--docs-scratch",
            "staging",
        ])
        .assert()
        .success();
    let replaced = recorded(&fixture);
    assert_eq!(replaced["docs_scratch"], "staging");
}

/// An instance that declares nothing records no location at all.
#[test]
fn an_undeclared_instance_records_no_location() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    assert!(manifest.get("docs_scratch").is_none());
    assert!(manifest.get("plan_zone").is_none());
}

/// A flag this binary no longer carries is an argument error, not a value
/// it quietly ignores.
#[test]
fn a_retired_flag_is_an_unknown_argument() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--apply",
            "--plan-zone",
            "docs/plan",
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--plan-zone"));
}

/// A record written by an earlier release of this schema may carry a field
/// this binary no longer reads. The instance parses and verifies as it is,
/// and the next write omits the field, so no operator edits the record.
#[test]
fn a_retired_field_in_the_record_is_read_past_and_written_out() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["plan_zone"] = serde_json::json!({"kind": "tracked", "path": "docs/plan"});
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&manifest).unwrap() + "\n"),
    );

    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();

    fixture.install("knowledge-base");
    let after: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    assert!(after.get("plan_zone").is_none());
}

#[test]
fn a_declared_location_the_arguments_cannot_mean_is_refused() {
    {
        let (flag, value) = ("--docs-scratch", "/tmp/scratch");
        let fixture = Fixture::new();
        fixture
            .cmd()
            .args([
                "init",
                "--target",
                &fixture.target(),
                "--profile",
                "codebase",
                "--apply",
                flag,
                value,
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains(flag));
    }
}

/// A recorded declaration this binary cannot decode refuses rather than
/// defaults. Writing the default over it would erase a declaration in
/// silence, which is the failure the preservation exists to prevent.
#[test]
fn an_undecodable_recorded_location_refuses_the_install() {
    {
        let (key, value) = ("docs_scratch", serde_json::json!(["a", "list"]));
        let fixture = Fixture::new();
        fixture.install("codebase");
        let mut manifest: serde_json::Value =
            serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
        manifest[key] = value;
        let before = serde_json::to_string_pretty(&manifest).unwrap() + "\n";
        fixture.write(".spec-driven-docs/manifest.json", &before);

        fixture
            .cmd()
            .args([
                "init",
                "--target",
                &fixture.target(),
                "--profile",
                "codebase",
                "--apply",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains(key));
        assert_eq!(
            fixture.read(".spec-driven-docs/manifest.json"),
            before,
            "{key}: the refused install still rewrote the record"
        );
    }
}

/// The declared location has a clearing word, so a typo can be undone
/// without hand-editing the record.
#[test]
fn a_declared_location_can_be_cleared() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--apply",
            "--docs-scratch",
            "scrtach",
        ])
        .assert()
        .success();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--apply",
            "--docs-scratch",
            "none",
        ])
        .assert()
        .success();
    let manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    assert!(manifest.get("docs_scratch").is_none());
}

/// A recorded path the arguments would refuse is caught before any byte is
/// written. Carried forward, it fails the post-write verification instead,
/// which rolls the whole target back and names no repair.
#[test]
fn a_recorded_location_the_arguments_would_refuse_stops_the_install_early() {
    {
        let (key, value) = ("docs_scratch", serde_json::json!("/tmp/scratch"));
        let fixture = Fixture::new();
        fixture.install("codebase");
        let mut manifest: serde_json::Value =
            serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
        manifest[key] = value;
        let before = serde_json::to_string_pretty(&manifest).unwrap() + "\n";
        fixture.write(".spec-driven-docs/manifest.json", &before);
        let tree = fixture.tree_digest();

        fixture
            .cmd()
            .args([
                "init",
                "--target",
                &fixture.target(),
                "--profile",
                "codebase",
                "--apply",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("re-declare it"));
        assert_eq!(
            fixture.tree_digest(),
            tree,
            "{key}: the refused install wrote into the target"
        );
    }
}

/// VERIFIES writing-policy:the-project-selects-one-source
/// VERIFIES writing-policy:none-imposes-no-obligation
#[test]
fn the_managed_route_matches_each_selection() {
    let route = "Read the writing style before you author or edit prose:";
    for (selection, expected) in [
        ("builtin", Some("`sdd method writing-style`.")),
        ("project:docs/STYLE.md", Some("`docs/STYLE.md`.")),
        ("none", None),
    ] {
        let fixture = Fixture::new();
        fixture
            .cmd()
            .args([
                "init",
                "--target",
                &fixture.target(),
                "--profile",
                "codebase",
                "--apply",
                "--writing-style",
                selection,
            ])
            .assert()
            .success();
        let agents = fixture.read("AGENTS.md");
        match expected {
            Some(target) => assert!(
                agents.contains(&format!("{route} {target}")),
                "{selection}: the route is missing from:\n{agents}"
            ),
            None => assert!(
                !agents.contains(route) && !agents.contains("writing-style"),
                "{selection}: a route was installed:\n{agents}"
            ),
        }
        assert!(
            !agents.contains("{writing_style}"),
            "{selection}: the placeholder leaked"
        );
        let declaration = fixture.read(".spec-driven-docs/config.yaml");
        assert!(
            declaration.contains("writing_style:"),
            "{selection}: the declaration does not carry the key"
        );
        fixture
            .cmd()
            .args(["verify", "--target", &fixture.target()])
            .assert()
            .success();
        // A reinstall with no flag keeps the selection.
        fixture.install("codebase");
        assert_eq!(
            fixture.read("AGENTS.md"),
            agents,
            "{selection}: a reinstall changed the route"
        );
    }
}

#[test]
fn a_writing_style_selection_the_arguments_cannot_mean_is_a_usage_error() {
    let fixture = Fixture::new();
    for bad in [
        "house",
        "project:",
        "project:/etc/style.md",
        "project:../style.md",
    ] {
        fixture
            .cmd()
            .args([
                "init",
                "--target",
                &fixture.target(),
                "--profile",
                "codebase",
                "--apply",
                "--writing-style",
                bad,
            ])
            .assert()
            .code(64)
            .stderr(predicate::str::contains("--writing-style"));
    }
    assert!(!fixture.path().join("AGENTS.md").exists());
}

/// Render a stage for `fixture` with extra flags, and return its root.
fn staged(fixture: &Fixture, name: &str, extra: &[&str]) -> std::path::PathBuf {
    let root = fixture.state_root().parent().unwrap().join(name);
    fixture
        .cmd()
        .args([
            "stage",
            "--target",
            &fixture.target(),
            "--output",
            root.to_str().unwrap(),
        ])
        .args(extra)
        .assert()
        .success();
    root
}

/// Rewrite one receipt field, as another release or another target would
/// have written it.
fn receipt_field(root: &std::path::Path, key: &str, value: &str) {
    let path = root.join("stage.json");
    let mut receipt: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    receipt[key] = serde_json::Value::String(value.to_string());
    std::fs::write(&path, serde_json::to_string_pretty(&receipt).unwrap()).unwrap();
}

/// VERIFIES staging:a-landing-takes-the-choices-its-stage-recorded
#[test]
fn init_from_a_stage_lands_the_choices_the_receipt_records() {
    let fixture = Fixture::new();
    let root = staged(
        &fixture,
        "stage-choices",
        &[
            "--profile",
            "knowledge-base",
            "--docs-scratch",
            ".notes",
            "--reserve",
            "vendor/**",
            "--writing-style",
            "none",
        ],
    );
    fixture
        .cmd()
        .current_dir(fixture.path())
        .args(["init", "--stage", root.to_str().unwrap(), "--apply"])
        .assert()
        .success();
    let record: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    assert_eq!(record["profile"], "knowledge-base");
    assert_eq!(record["docs_scratch"], ".notes");
    let declaration = fixture.read(".spec-driven-docs/config.yaml");
    assert!(declaration.contains("'vendor/**'"), "{declaration}");
    assert!(declaration.contains("source: none"), "{declaration}");
    // The landing wrote what the stage showed.
    for artifact in [
        "_docs/.markdownlint-cli2.jsonc",
        ".spec-driven-docs/config.yaml",
    ] {
        assert_eq!(
            fixture.read(artifact),
            std::fs::read_to_string(root.join("artifacts").join(artifact)).unwrap(),
            "{artifact}"
        );
    }
}

#[test]
fn init_from_a_stage_refuses_another_release_another_target_and_a_choice_flag() {
    let fixture = Fixture::new();
    let root = staged(&fixture, "stage-refusals", &[]);
    let stage = root.to_str().unwrap();

    receipt_field(&root, "version", "0.0.1");
    fixture
        .cmd()
        .current_dir(fixture.path())
        .args(["init", "--stage", stage, "--apply"])
        .assert()
        .code(73)
        .stderr(predicate::str::contains("0.0.1"));
    receipt_field(&root, "version", env!("CARGO_PKG_VERSION"));

    let other = Fixture::new();
    fixture
        .cmd()
        .args([
            "init",
            "--stage",
            stage,
            "--target",
            &other.target(),
            "--apply",
        ])
        .assert()
        .code(73)
        .stderr(predicate::str::contains("rendered for"));

    fixture
        .cmd()
        .current_dir(fixture.path())
        .args(["init", "--stage", stage, "--profile", "codebase", "--apply"])
        .assert()
        .code(2);
    assert!(!fixture.path().join(".spec-driven-docs").exists());
    assert!(!other.path().join(".spec-driven-docs").exists());
}

/// Every file a landing writes for the skills, target-relative, with the
/// package bytes it must hold.
fn landed_skill_files() -> Vec<(String, Vec<u8>)> {
    spec_driven_docs::embedded::skill_inventory()
        .unwrap()
        .into_iter()
        .map(|file| (file.destination, file.bytes.to_vec()))
        .collect()
}

/// VERIFIES distribution:a-skill-has-one-owner
/// VERIFIES distribution:an-instance-carries-the-skills
#[test]
fn init_lands_both_skills_into_both_roots() {
    for profile in ["codebase", "knowledge-base"] {
        let fixture = Fixture::new();
        fixture.install(profile);
        let manifest = fixture.read(".spec-driven-docs/manifest.json");
        for root in [".claude/skills", ".agents/skills"] {
            for skill in ["sdd-setup", "sdd-write-docs"] {
                let manual = format!("{root}/{skill}/SKILL.md");
                assert!(
                    fixture.path().join(&manual).is_file(),
                    "{profile}: {manual}"
                );
                assert!(
                    manifest.contains(&format!("\"{manual}\"")),
                    "{profile}: the record omits {manual}"
                );
            }
        }
        let record: serde_json::Value = serde_json::from_str(&manifest).unwrap();
        let managed = record["managed_files"].as_array().unwrap();
        for (destination, _) in landed_skill_files() {
            assert!(
                managed
                    .iter()
                    .any(|entry| entry["destination"] == destination),
                "{profile}: the record omits {destination}"
            );
        }
        fixture
            .cmd()
            .args(["verify", "--target", &fixture.target()])
            .assert()
            .success();
    }
}

/// VERIFIES distribution:an-instance-carries-the-skills
#[test]
fn a_landed_skill_is_byte_equal_to_the_package() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    for (destination, bytes) in landed_skill_files() {
        assert_eq!(
            std::fs::read(fixture.path().join(&destination)).unwrap(),
            bytes,
            "{destination}"
        );
    }
    let shown = fixture
        .cmd()
        .args(["skill", "show", "sdd-setup"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(
        shown,
        std::fs::read(fixture.path().join(".claude/skills/sdd-setup/SKILL.md")).unwrap()
    );
}

/// The three ways a folder can hold a package no record attributes.
fn unattributed_folders() -> Vec<(&'static str, Fixture)> {
    let full = Fixture::new();
    full.write(
        ".claude/skills/sdd-setup/SKILL.md",
        "somebody else's manual\n",
    );
    full.write(".claude/skills/sdd-setup/references/notes.md", "notes\n");
    let extra = Fixture::new();
    // Not Markdown: a Markdown file outside a documentation home makes the
    // target need a decision before any landing, so this case reaches the
    // package check through a bare `init`.
    extra.write(".agents/skills/sdd-write-docs/extra.txt", "an extra file\n");
    let identical = Fixture::new();
    for (destination, bytes) in landed_skill_files() {
        if destination.starts_with(".claude/skills/sdd-setup/") {
            let path = identical.path().join(&destination);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
    }
    vec![
        (".claude/skills/sdd-setup/", full),
        (".agents/skills/sdd-write-docs/", extra),
        (".claude/skills/sdd-setup/", identical),
    ]
}

/// A bare `sdd init --apply` against a fixture.
fn init_apply(fixture: &Fixture) -> assert_cmd::assert::Assert {
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
            "--apply",
        ])
        .assert()
}

/// VERIFIES distribution:an-unattributed-skill-folder-is-never-replaced
///
/// Every case refuses with nothing written. A folder holding Markdown makes
/// the target need a decision first, so the bare landing refuses on that
/// ground; the package check itself is proved for all three cases by the
/// landing's own unit test and by the stage comparison below.
#[test]
fn a_landing_refuses_an_unattributed_skill_folder() {
    for (folder, fixture) in unattributed_folders() {
        let before = fixture.tree_digest();
        let refused = init_apply(&fixture).code(73);
        if folder.starts_with(".agents/") {
            refused
                .stderr(predicate::str::contains(folder))
                .stderr(predicate::str::contains("sdd lands its own copy there"));
        }
        assert_eq!(before, fixture.tree_digest(), "{folder}: the refusal wrote");
    }
}

/// VERIFIES distribution:an-unattributed-skill-folder-is-never-replaced
#[test]
fn preview_and_apply_agree_on_a_refused_package() {
    for (folder, fixture) in unattributed_folders().into_iter().skip(1) {
        let stage = staged(&fixture, "stage-skills", &["--profile", "knowledge-base"]);
        let output = fixture
            .cmd()
            .args([
                "stage",
                "compare",
                stage.to_str().unwrap(),
                "--target",
                &fixture.target(),
                "--json",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let report: serde_json::Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(report["refused_packages"], serde_json::json!([folder]));
        if folder.starts_with(".agents/") {
            init_apply(&fixture)
                .code(73)
                .stderr(predicate::str::contains(folder));
        }

        // The same folder in an instance whose record attributes no skill,
        // as a record an earlier release wrote: the upgrade preview names it.
        let instance = Fixture::new();
        instance.install("knowledge-base");
        let mut record: serde_json::Value =
            serde_json::from_str(&instance.read(".spec-driven-docs/manifest.json")).unwrap();
        record["managed_files"]
            .as_array_mut()
            .unwrap()
            .retain(|entry| !entry["destination"].as_str().unwrap().contains("/skills/"));
        instance.write(
            ".spec-driven-docs/manifest.json",
            &format!("{}\n", serde_json::to_string_pretty(&record).unwrap()),
        );
        for root in [".claude", ".agents"] {
            std::fs::remove_dir_all(instance.path().join(root)).unwrap();
        }
        let source = fixture.path().join(folder);
        let copy = instance.path().join(folder);
        std::fs::create_dir_all(&copy).unwrap();
        for entry in walkdir::WalkDir::new(&source) {
            let entry = entry.unwrap();
            let relative = entry.path().strip_prefix(&source).unwrap();
            if entry.file_type().is_dir() {
                std::fs::create_dir_all(copy.join(relative)).unwrap();
            } else {
                std::fs::copy(entry.path(), copy.join(relative)).unwrap();
            }
        }
        instance
            .upgrade()
            .arg("--dry-run")
            .assert()
            .stdout(predicate::str::contains(format!("CONFLICT {folder}")));
    }
}

/// VERIFIES distribution:manifest-identifies-every-owned-file
/// VERIFIES staging:the-manifest-is-written-last
///
/// The record names every file the landing left on disk, each once, under
/// its class and with the digest of its bytes, beside the version and the
/// configuration that produced it.
#[test]
fn the_record_identifies_every_landed_file() {
    use sha2::Digest;
    use spec_driven_docs::domain::marker;

    const RECORD: &str = ".spec-driven-docs/manifest.json";
    for (profile, root) in [("codebase", "docs"), ("knowledge-base", "_docs")] {
        let fixture = Fixture::new();
        fixture.install(profile);
        let record: serde_json::Value = serde_json::from_str(&fixture.read(RECORD)).unwrap();
        assert_eq!(record["canon_version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(record["profile"], profile);
        assert_eq!(record["docs_root"], root);

        let mut named = vec![RECORD.to_string()];
        for class in ["managed_files", "adopted_files"] {
            for entry in record[class].as_array().unwrap() {
                let path = entry["destination"].as_str().unwrap();
                let digest = hex::encode(sha2::Sha256::digest(fixture.read(path)));
                assert_eq!(entry["sha256"], digest, "{path}");
                named.push(path.to_string());
            }
        }
        for block in record["integration_blocks"].as_array().unwrap() {
            let path = block["path"].as_str().unwrap();
            let host = fixture.read(path);
            let digest = marker::block_hash(&host)
                .or_else(|| {
                    marker::block_hash_with(&host, marker::AGENTS_BEGIN, marker::AGENTS_END)
                })
                .unwrap();
            assert_eq!(block["marker_hash"], digest.to_string(), "{path}");
            named.push(path.to_string());
        }
        named.sort();
        let mut landed: Vec<String> = walkdir::WalkDir::new(fixture.path())
            .into_iter()
            .map(Result::unwrap)
            .filter(|entry| entry.file_type().is_file())
            .map(|entry| {
                let path = entry.path().strip_prefix(fixture.path()).unwrap();
                path.to_str().unwrap().to_string()
            })
            .collect();
        landed.sort();
        assert_eq!(named, landed, "{profile}: the record and the disk disagree");
    }
}

/// VERIFIES staging:the-operator-owns-acquisition
#[test]
fn no_landing_verb_offers_a_release_selector() {
    let fixture = Fixture::new();
    for verb in ["init", "upgrade"] {
        for flag in ["--to", "--release", "--ref", "--canon-version"] {
            fixture
                .cmd()
                .args([verb, "--target", &fixture.target(), flag, "0.8.0"])
                .assert()
                .code(2)
                .stderr(predicate::str::contains(flag));
        }
    }
}

/// VERIFIES distribution:the-declaration-is-seeded-once-and-then-owned
///
/// A landing seeds the declaration as an adopted file. A second landing and
/// an upgrade keep the project's bytes and render the block from them.
#[test]
fn an_edited_declaration_survives_every_landing_and_shapes_the_block() {
    const DECLARATION: &str = ".spec-driven-docs/config.yaml";
    const RECORD: &str = ".spec-driven-docs/manifest.json";
    let fixture = Fixture::new();
    fixture.install("codebase");
    let record: serde_json::Value = serde_json::from_str(&fixture.read(RECORD)).unwrap();
    assert!(
        record["adopted_files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["destination"] == DECLARATION)
    );

    for (reserved, upgrade) in [("first-party", false), ("third-party", true)] {
        let edited = format!("reserved:\n  - {reserved}/**\ngates: {{}}\n");
        fixture.write(DECLARATION, &edited);
        assert!(!fixture.read(".pre-commit-config.yaml").contains(reserved));
        if upgrade {
            let older = fixture
                .read(RECORD)
                .replace(env!("CARGO_PKG_VERSION"), "0.16.0");
            fixture.write(RECORD, &older);
            fixture.upgrade().assert().success();
        } else {
            fixture.install("codebase");
        }
        assert_eq!(fixture.read(DECLARATION), edited);
        assert!(fixture.read(".pre-commit-config.yaml").contains(reserved));
    }
}
