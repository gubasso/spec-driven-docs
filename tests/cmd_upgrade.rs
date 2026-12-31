//! Integration: `sdd upgrade` walks guides, refuses conflicts atomically,
//! reinstalls, deletes each file the new version stopped landing that
//! nobody edited, and keeps each edited one as the project's.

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
use spec_driven_docs::landing::guidance::MOVED;
use support::Fixture;

/// Rewrite a fresh instance into the version-one shape the previous
/// distribution produced: schema 1, canon 0.1.6, a vendored verifier and
/// one hook recorded as managed.
fn downgrade_to_v1(fixture: &Fixture) {
    fixture.write(".spec-driven-docs/verify.sh", "#!/bin/sh\nexit 0\n");
    fixture.write(
        ".spec-driven-docs/hooks/sample-gate.sh",
        "#!/bin/sh\nexit 0\n",
    );
    let manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    let sha = |relative: &str| {
        use sha2::Digest;
        hex::encode(sha2::Sha256::digest(fixture.read(relative).as_bytes()))
    };
    let mut managed = manifest["managed_files"].as_array().unwrap().clone();
    managed.push(serde_json::json!({
        "source": "scripts/verify.sh",
        "destination": ".spec-driven-docs/verify.sh",
        "sha256": sha(".spec-driven-docs/verify.sh"),
    }));
    managed.push(serde_json::json!({
        "source": "gates/instance/sample-gate.sh",
        "destination": ".spec-driven-docs/hooks/sample-gate.sh",
        "sha256": sha(".spec-driven-docs/hooks/sample-gate.sh"),
    }));
    let v1 = serde_json::json!({
        "schema_version": 1,
        "canon_version": "0.1.6",
        "canon_source": manifest["canon_source"],
        "canon_ref": "v0.1.6",
        "profile": manifest["profile"],
        "docs_root": manifest["docs_root"],
        "installed_at": manifest["installed_at"],
        "managed_files": managed,
        "adopted_files": manifest["adopted_files"],
        "integration_blocks": manifest["integration_blocks"],
    });
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&v1).unwrap() + "\n"),
    );
}

fn v1_instance() -> Fixture {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    downgrade_to_v1(&fixture);
    fixture
}

#[test]
fn an_instance_at_the_current_version_is_already_done() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "OK already at {}",
            env!("CARGO_PKG_VERSION")
        )));
}

/// VERIFIES staging:the-manifest-attributes-every-refresh
///
/// An adopted edit at the binary's own version is work the upgrade still
/// has: one run records it, and the next finds nothing to do.
#[test]
fn one_upgrade_records_an_adopted_edit_at_the_current_version() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    let adopted = "docs/specs/SPEC-budget-debt.md";
    let edited = format!("{}- Local rule: keep it short.\n", fixture.read(adopted));
    fixture.write(adopted, &edited);
    let drift = |fixture: &Fixture| {
        let output = fixture
            .cmd()
            .args(["status", "--target", &fixture.target(), "--json"])
            .output()
            .unwrap();
        let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        (
            status["adopted_drift"].clone(),
            status["classification"].clone(),
        )
    };
    assert_eq!(drift(&fixture), (1.into(), "drift".into()));

    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "OK recorded the adopted edits at {}",
            env!("CARGO_PKG_VERSION")
        )));
    assert_eq!(fixture.read(adopted), edited, "the adopted edit was lost");
    assert_eq!(drift(&fixture), (0.into(), "current".into()));
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success()
        .stdout(predicate::str::contains("DRIFT").not());
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains("OK already at"));
}

#[test]
fn dry_run_reports_the_plan_and_changes_nothing() {
    let fixture = v1_instance();
    let digest = fixture.tree_digest();
    fixture
        .cmd()
        .args(["upgrade", "--target", &fixture.target(), "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("DRY RUN upgrade 0.1.6 to"));
    assert_eq!(digest, fixture.tree_digest(), "dry run changed bytes");
}

#[test]
fn conflicts_are_collected_and_abort_atomically() {
    let fixture = v1_instance();
    let lint = "_docs/.markdownlint-cli2.jsonc";
    let skill = ".claude/skills/sdd-setup/SKILL.md";
    fixture.write(lint, "// locally edited\n");
    std::fs::remove_file(fixture.path().join(skill)).unwrap();
    // A file this release stops landing is no conflict, edited or not.
    fixture.write(".spec-driven-docs/verify.sh", "#!/bin/sh\nlocally edited\n");
    let digest = fixture.tree_digest();
    fixture
        .upgrade()
        .assert()
        .code(1)
        .stdout(predicate::str::contains(format!(
            "CONFLICT locally edited managed file: {lint}"
        )))
        .stdout(predicate::str::contains(format!(
            "CONFLICT missing managed file: {skill}"
        )))
        .stdout(predicate::str::contains("verify.sh").not());
    assert_eq!(
        digest,
        fixture.tree_digest(),
        "a refused upgrade changed bytes"
    );
}

#[test]
fn an_upgrade_reinstalls_prunes_and_reports() {
    let fixture = v1_instance();
    let readonly_object = fixture.path().join(".git/objects/ab/cd");
    std::fs::create_dir_all(readonly_object.parent().unwrap()).unwrap();
    std::fs::write(&readonly_object, "loose object").unwrap();
    let mut permissions = std::fs::metadata(&readonly_object).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o444);
    std::fs::set_permissions(&readonly_object, permissions).unwrap();

    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "retired managed file, deleted: .spec-driven-docs/verify.sh",
        ))
        .stdout(predicate::str::contains(
            "retired managed file, deleted: .spec-driven-docs/hooks/sample-gate.sh",
        ))
        .stdout(predicate::str::contains(format!(
            "OK upgraded 0.1.6 to {}",
            env!("CARGO_PKG_VERSION")
        )));

    assert!(!fixture.path().join(".spec-driven-docs/verify.sh").exists());
    assert!(
        !fixture
            .path()
            .join(".spec-driven-docs/hooks")
            .join("sample-gate.sh")
            .exists()
    );
    assert_eq!(fixture.read(".git/objects/ab/cd"), "loose object");
    let manifest = fixture.read(".spec-driven-docs/manifest.json");
    assert!(manifest.contains("\"schema_version\": 3"));
    let config = fixture.read(".pre-commit-config.yaml");
    assert!(config.contains("entry: sdd verify"));
    assert!(!config.contains("verify.sh"));
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

/// VERIFIES staging:a-landing-retires-or-drops-what-it-stops-landing
///
/// A departing file reached through a link is dropped: the upgrade never
/// deletes through it, leaves the link, and goes on.
#[test]
fn a_linked_departing_file_is_dropped_and_never_followed() {
    let fixture = v1_instance();
    let outside = tempfile::tempdir().unwrap();
    let outside_file = outside.path().join("verify.sh");
    std::fs::write(&outside_file, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::remove_file(fixture.path().join(".spec-driven-docs/verify.sh")).unwrap();
    std::os::unix::fs::symlink(
        &outside_file,
        fixture.path().join(".spec-driven-docs/verify.sh"),
    )
    .unwrap();

    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "dropped managed file, kept as the project's: .spec-driven-docs/verify.sh",
        ));
    assert!(
        outside_file.exists(),
        "the upgrade deleted through the symlink"
    );
    assert!(
        fixture
            .path()
            .join(".spec-driven-docs/verify.sh")
            .is_symlink()
    );
}

/// VERIFIES staging:a-landing-retires-or-drops-what-it-stops-landing
///
/// Wherever it lies: an unedited file this release stops landing is
/// deleted outside the roots this tool owns whole too, and an edited one
/// stays, leaves the record, and lets the upgrade finish. The dry run
/// names both first.
#[test]
fn a_departing_file_outside_the_owned_roots_is_retired_or_dropped() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    let retired = "docs/old-lint.jsonc";
    let dropped = "docs/old-guide.md";
    fixture.write(retired, "{}\n");
    fixture.write(dropped, "# Edited since\n");
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    for destination in [retired, dropped] {
        manifest["managed_files"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "source": destination,
                "destination": destination,
                "sha256": spec_driven_docs::domain::ownership::Sha256::of(b"{}\n").to_string(),
            }));
    }
    manifest["canon_version"] = serde_json::json!("0.1.6");
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&manifest).unwrap() + "\n"),
    );

    let before = fixture.tree_digest();
    let (code, report) = upgrade_json(&fixture, &["--dry-run"]);
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report["retired"], serde_json::json!([retired]));
    assert_eq!(report["dropped"], serde_json::json!([dropped]));
    assert!(
        report["conflicts"].as_array().unwrap().is_empty(),
        "{report}"
    );
    let lines = report["lines"].to_string();
    assert!(
        lines.contains(&format!("DRY RUN retired managed file, deleted: {retired}")),
        "{lines}"
    );
    assert!(
        lines.contains(&format!(
            "DRY RUN dropped managed file, kept as the project's: {dropped}"
        )),
        "{lines}"
    );
    assert_eq!(before, fixture.tree_digest(), "the dry run changed bytes");

    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "retired managed file, deleted: {retired}"
        )))
        .stdout(predicate::str::contains(format!(
            "dropped managed file, kept as the project's: {dropped}"
        )));
    assert!(!fixture.path().join(retired).exists());
    assert_eq!(fixture.read(dropped), "# Edited since\n");
    let record = fixture.read(".spec-driven-docs/manifest.json");
    assert!(
        !record.contains(retired) && !record.contains(dropped),
        "{record}"
    );
}

/// VERIFIES staging:a-landing-retires-or-drops-what-it-stops-landing
///
/// A dropped skill file still loads as a skill, and the landing that drops
/// it is the one moment this tool can say so.
#[test]
fn a_dropped_skill_is_named_as_still_loading() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let skill = ".claude/skills/old-skill/SKILL.md";
    fixture.write(skill, "edited\n");
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["managed_files"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "source": "skills/old-skill/SKILL.md",
            "destination": skill,
            "sha256": spec_driven_docs::domain::ownership::Sha256::of(b"stale\n").to_string(),
        }));
    manifest["canon_version"] = serde_json::json!("0.1.6");
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&manifest).unwrap() + "\n"),
    );
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "note: .claude/skills/old-skill/ still loads as a skill that this release no longer ships",
        ));
    assert_eq!(fixture.read(skill), "edited\n");
}

/// VERIFIES staging:the-operator-owns-acquisition
#[test]
fn any_older_version_upgrades_mechanically() {
    let fixture = v1_instance();
    let manifest = fixture
        .read(".spec-driven-docs/manifest.json")
        .replace("0.1.6", "0.0.1");
    fixture.write(".spec-driven-docs/manifest.json", &manifest);
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "OK upgraded 0.0.1 to {}",
            env!("CARGO_PKG_VERSION")
        )));
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

#[test]
fn a_stale_managed_skill_file_is_pruned() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write(".claude/skills/old-skill/SKILL.md", "stale\n");
    let manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    let sha = {
        use sha2::Digest;
        hex::encode(sha2::Sha256::digest(
            fixture.read(".claude/skills/old-skill/SKILL.md").as_bytes(),
        ))
    };
    let mut managed = manifest["managed_files"].as_array().unwrap().clone();
    managed.push(serde_json::json!({
        "source": "skills/old-skill/SKILL.md",
        "destination": ".claude/skills/old-skill/SKILL.md",
        "sha256": sha,
    }));
    let mut older = manifest;
    older["managed_files"] = serde_json::Value::Array(managed);
    older["canon_version"] = serde_json::json!("0.1.6");
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&older).unwrap() + "\n"),
    );
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "retired managed file, deleted: .claude/skills/old-skill/SKILL.md",
        ));
    assert!(
        !fixture
            .path()
            .join(".claude/skills/old-skill/SKILL.md")
            .exists()
    );
    // A skill is a directory holding one file, so pruning the file alone
    // would leave the old skill's name behind for an agent to offer.
    assert!(
        !fixture.path().join(".claude/skills/old-skill").exists(),
        "the pruned skill left its directory behind"
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

#[test]
fn a_locally_edited_agents_block_aborts_the_upgrade() {
    let fixture = v1_instance();
    // The v1 instance has no AGENTS block; a reinstall adds one. Give it a
    // current-shaped instance instead by reinstalling first, then editing.
    fixture.upgrade().assert().success();
    let agents = fixture.read("AGENTS.md").replace(
        "Run `sdd verify` before handoff.",
        "Run something else entirely.",
    );
    fixture.write("AGENTS.md", &agents);
    // Force a version behind so the upgrade runs its conflict scan again.
    let manifest = fixture
        .read(".spec-driven-docs/manifest.json")
        .replace(env!("CARGO_PKG_VERSION"), "0.0.1");
    fixture.write(".spec-driven-docs/manifest.json", &manifest);
    let digest = fixture.tree_digest();
    fixture
        .upgrade()
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "CONFLICT locally edited managed block: AGENTS.md",
        ));
    assert_eq!(
        digest,
        fixture.tree_digest(),
        "a refused upgrade changed bytes"
    );
}

/// Rewrite a fresh instance into the version-two shape: schema 2, an older
/// canon, and no declared location — version 2 had no field for one.
fn downgrade_to_v2(fixture: &Fixture) {
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["schema_version"] = 2.into();
    manifest["canon_version"] = "0.1.6".into();
    let object = manifest.as_object_mut().unwrap();
    object.remove("docs_scratch");
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&manifest).unwrap() + "\n"),
    );
}

/// A real version-2 record reaches version 3. It declared no location, so
/// the only honest outcome is the undeclared state, and nothing else in the
/// record moves.
#[test]
fn a_version_two_upgrade_reaches_the_current_schema() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let before: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    downgrade_to_v2(&fixture);

    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "OK upgraded 0.1.6 to {}",
            env!("CARGO_PKG_VERSION")
        )));

    let after: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    assert_eq!(after["schema_version"], 3);
    assert!(after.get("docs_scratch").is_none());
    assert_eq!(after["installed_at"], before["installed_at"]);
}

/// An instance written by an earlier release of the current schema may
/// carry a field this binary no longer reads. The upgrade reads past it and
/// writes a record without it, and no operator edit happens in between.
#[test]
fn an_upgrade_drops_a_retired_record_field() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["canon_version"] = "0.10.0".into();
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
    fixture.upgrade().assert().success();

    let after: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    assert!(after.get("plan_zone").is_none());
    assert_eq!(after["canon_version"], env!("CARGO_PKG_VERSION"));
}

/// A hook an earlier release rendered into the managed block is taken back
/// by the upgrade, because the block is rendered whole from this binary's
/// registry. Nothing is left pointing at a gate the binary no longer serves.
#[test]
fn an_upgrade_removes_a_hook_the_registry_no_longer_renders() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let retired = "\
      - id: spec-change-is-typed
        name: spec changes are typed
        entry: sdd gate spec-change-is-typed
        language: system
        always_run: true
        pass_filenames: false
";
    let hooks = fixture.read(".pre-commit-config.yaml");
    let end = hooks
        .find("# END spec-driven-docs managed")
        .expect("the managed block ends");
    let older = format!("{}{retired}{}", &hooks[..end], &hooks[end..]);
    fixture.write(".pre-commit-config.yaml", &older);
    // The older release recorded the block it wrote, so its hash matches.
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["canon_version"] = "0.10.0".into();
    let hash = spec_driven_docs::domain::marker::block_hash(&older)
        .expect("the block hashes")
        .to_string();
    for block in manifest["integration_blocks"].as_array_mut().unwrap() {
        if block["path"] == ".pre-commit-config.yaml" {
            block["marker_hash"] = hash.clone().into();
        }
    }
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&manifest).unwrap() + "\n"),
    );

    fixture.upgrade().assert().success();
    assert!(
        !fixture
            .read(".pre-commit-config.yaml")
            .contains("spec-change-is-typed"),
        "the retired hook survived the upgrade"
    );
}

/// A declared location survives a reinstall it did not name, whatever schema
/// version the record carries. This is the read-through the upgrade depends
/// on: `sdd upgrade` reinstalls with no flag at all.
#[test]
fn a_reinstall_over_an_older_record_carries_the_declarations_forward() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "knowledge-base",
            "--apply",
            "--docs-scratch",
            "staging",
        ])
        .assert()
        .success();
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["schema_version"] = 2.into();
    manifest["canon_version"] = "0.1.6".into();
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&manifest).unwrap() + "\n"),
    );

    fixture.upgrade().assert().success();

    let after: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    assert_eq!(after["schema_version"], 3);
    assert_eq!(after["docs_scratch"], "staging");
}

/// The two versions move independently, so an instance can carry this
/// binary's canon version and an older schema. Without a schema check the
/// "already at" shortcut returns before migrating, while every other verb
/// refuses the record and sends the operator back here.
#[test]
fn an_older_schema_at_the_current_version_still_migrates() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["schema_version"] = 2.into();
    let object = manifest.as_object_mut().unwrap();
    object.remove("docs_scratch");
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&manifest).unwrap() + "\n"),
    );

    // A read-only verb judges the record and warns that the upgrade moves it.
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "Run `sdd upgrade` to move the record.",
        ));

    fixture
        .cmd()
        .args(["upgrade", "--target", &fixture.target(), "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("DRY RUN migrate the record"));

    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains("OK migrated the record"));

    let after: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    assert_eq!(after["schema_version"], 3);
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

/// A version-2 record carries integration blocks, and the upgrade reads
/// them: without that the edited-block conflict check is skipped and the
/// operator's edits inside the markers are overwritten.
#[test]
fn a_version_two_instance_still_refuses_an_edited_managed_block() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    downgrade_to_v2(&fixture);
    let config = fixture
        .read(".pre-commit-config.yaml")
        .replace("entry: sdd verify", "entry: sdd verify --target .");
    fixture.write(".pre-commit-config.yaml", &config);

    fixture
        .upgrade()
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "CONFLICT locally edited managed block: .pre-commit-config.yaml",
        ));
}

/// An instance one version behind, with one adopted specification this
/// binary seeds absent from the tree and the record.
fn behind_without(spec: &str) -> Fixture {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    std::fs::remove_file(fixture.path().join(spec)).unwrap();
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["canon_version"] = "0.7.0".into();
    let adopted = manifest["adopted_files"].as_array_mut().unwrap();
    adopted.retain(|entry| entry["destination"].as_str().unwrap() != spec);
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &(serde_json::to_string_pretty(&manifest).unwrap() + "\n"),
    );
    fixture
}

/// A newly added adopted projection lands on the next upgrade: the seed is
/// written where the destination is absent.
#[test]
fn the_new_specification_seeds_into_an_existing_instance() {
    let spec = "_docs/specs/SPEC-budget-debt.md";
    let fixture = behind_without(spec);
    fixture.upgrade().assert().success();
    assert!(
        fixture
            .read(spec)
            .contains("budget-debt:a-recorded-dimension-only-shrinks")
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

/// A project that already holds a file at the new destination keeps it,
/// and the upgrade says so, because the seed it would have received is what
/// authorizes the declaration.
#[test]
fn project_content_at_the_new_destination_survives_and_notes() {
    let spec = "_docs/specs/SPEC-budget-debt.md";
    let fixture = behind_without(spec);
    let own = "# Budget Debt Specification\n\n## Purpose\n\nOurs.\n\n## Requirements\n\n### `budget-debt:our-own-rule` — Ours\n\nThe author MUST keep it.\n\n#### Scenario: Ours\n\n- GIVEN x\n- WHEN y\n- THEN z\n\nVerify: `true`\n";
    fixture.write(spec, own);
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "note: {spec} already exists and is kept"
        )));
    assert_eq!(
        fixture.read(spec),
        own,
        "the upgrade rewrote project content"
    );
}

/// An instance carrying only the legacy list upgrades green: no seed reaches
/// the debt file, so the two formats never meet, and the verifier names the
/// migration as a note.
#[test]
fn an_instance_carrying_only_the_legacy_list_stays_green_with_a_note() {
    let fixture = behind_without("_docs/specs/SPEC-budget-debt.md");
    fixture.write("method/carried.md", &"line\n".repeat(250));
    fixture.write(
        ".spec-driven-docs/chapter-size-debt.txt",
        "method/carried.md\n",
    );
    fixture.upgrade().assert().success();
    assert!(!fixture.path().join(".spec-driven-docs/debt.yaml").exists());
    fixture
        .cmd()
        .args(["gate", "chapter-size-cap"])
        .current_dir(fixture.path())
        .assert()
        .success();
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success()
        .stdout(predicate::str::contains("sdd debt migrate --apply"));
}

#[test]
fn the_writing_policy_specification_seeds_into_an_existing_instance() {
    let spec = "_docs/specs/SPEC-writing-policy.md";
    let fixture = behind_without(spec);
    fixture.upgrade().assert().success();
    assert!(
        fixture
            .read(spec)
            .contains("writing-policy:the-project-selects-one-source")
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

/// A declaration written before the key existed reads as `builtin`, so an
/// upgraded instance keeps the route it had.
#[test]
fn a_declaration_without_the_writing_style_key_upgrades_as_builtin() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write(".spec-driven-docs/config.yaml", "reserved: []\ngates: {}\n");
    let manifest = fixture
        .read(".spec-driven-docs/manifest.json")
        .replace(env!("CARGO_PKG_VERSION"), "0.7.0");
    fixture.write(".spec-driven-docs/manifest.json", &manifest);
    fixture.upgrade().assert().success();
    assert!(
        fixture
            .read("AGENTS.md")
            .contains("`sdd method writing-style`.")
    );
    assert_eq!(
        fixture.read(".spec-driven-docs/config.yaml"),
        "reserved: []\ngates: {}\n"
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

/// An upgrade never reconciles: an instance whose own specification lacks
/// the sentinel upgrades with that file unchanged, and still needs it.
#[test]
fn an_upgrade_never_reconciles() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write("method/legacy.md", &"line\n".repeat(250));
    fixture
        .cmd()
        .args(["debt", "baseline", "--target", &fixture.target(), "--apply"])
        .assert()
        .success();
    let spec = "_docs/specs/SPEC-budget-debt.md";
    let older = fixture.read(spec).replace(
        "budget-debt:a-recorded-dimension-only-shrinks",
        "budget-debt:an-older-sentence",
    );
    fixture.write(spec, &older);
    let manifest = fixture
        .read(".spec-driven-docs/manifest.json")
        .replace(env!("CARGO_PKG_VERSION"), "0.7.0");
    fixture.write(".spec-driven-docs/manifest.json", &manifest);

    fixture.upgrade().assert().success();
    assert_eq!(
        fixture.read(spec),
        older,
        "the upgrade rewrote an adopted file"
    );
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success()
        .stdout(predicate::str::contains("run 'sdd policy reconcile'"));
}

/// VERIFIES distribution:upgrade-conflicts-are-atomic
///
/// A dry run says which versions it would move between and writes nothing.
/// What a release asks of a person travels in the changelog and the setup
/// skill, so the preview does not carry a second copy of it.
/// VERIFIES distribution:upgrade-conflicts-are-atomic
///
/// The version shortcut must not come before the conflict scan. A managed
/// file edited in a current instance is the drift this verb serves, and
/// reporting success first would leave the one route to it unable to do
/// its job.
#[test]
fn a_current_instance_with_managed_drift_reports_the_conflict() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    fixture.write("_docs/.markdownlint-cli2.jsonc", "{ \"edited\": true }\n");

    fixture
        .upgrade()
        .assert()
        .failure()
        .stdout(predicate::str::contains("_docs/.markdownlint-cli2.jsonc"));
    assert_eq!(
        fixture.read("_docs/.markdownlint-cli2.jsonc"),
        "{ \"edited\": true }\n",
        "the conflict report changed the file it named"
    );
}

#[test]
fn a_dry_run_names_the_version_move_and_writes_nothing() {
    let fixture = v1_instance();
    let digest = fixture.tree_digest();
    fixture
        .cmd()
        .args(["upgrade", "--target", &fixture.target(), "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("DRY RUN upgrade 0.1.6 to"));
    assert_eq!(digest, fixture.tree_digest(), "a dry run changed bytes");
}

/// The three configurations the private-directory layout managed.
const RETIRED_LINT: [&str; 3] = [
    "adr.markdownlint-cli2.jsonc",
    "spec.markdownlint-cli2.jsonc",
    "relative-links.markdownlint-cli2.jsonc",
];

/// An instance as the private-directory layout left it: three managed
/// configurations under the instance directory, no documentation-root
/// configuration, and no root seed.
fn private_lint_layout_instance() -> Fixture {
    use spec_driven_docs::domain::ownership::Sha256;

    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    std::fs::remove_file(fixture.path().join("_docs/.markdownlint-cli2.jsonc")).unwrap();
    std::fs::remove_file(fixture.path().join(".markdownlint-cli2.jsonc")).unwrap();
    // A release of that layout landed no skill.
    for root in [".claude", ".agents"] {
        std::fs::remove_dir_all(fixture.path().join(root)).unwrap();
    }
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    let mut managed = Vec::new();
    for name in RETIRED_LINT {
        let destination = format!(".spec-driven-docs/markdownlint/{name}");
        let bytes = format!("{{ \"config\": {{ \"default\": false }}, \"name\": \"{name}\" }}\n");
        fixture.write(&destination, &bytes);
        managed.push(serde_json::json!({
            "source": format!(".markdownlint/{name}"),
            "destination": destination,
            "sha256": Sha256::of(bytes.as_bytes()).to_string(),
        }));
    }
    manifest["managed_files"] = serde_json::Value::Array(managed);
    manifest["adopted_files"]
        .as_array_mut()
        .unwrap()
        .retain(|entry| entry["destination"] != ".markdownlint-cli2.jsonc");
    manifest["canon_version"] = serde_json::json!("0.12.1");
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &format!("{}\n", serde_json::to_string_pretty(&manifest).unwrap()),
    );
    fixture
}

/// VERIFIES distribution:upgrade-conflicts-are-atomic
///
/// An upgrade retires the private directory the recorded bytes vouch for and
/// lands the documentation-root configuration and the root seed.
#[test]
fn an_upgrade_retires_the_private_lint_directory_and_lands_the_new_pair() {
    let fixture = private_lint_layout_instance();
    fixture.upgrade().assert().success();
    for name in RETIRED_LINT {
        assert!(
            !fixture
                .path()
                .join(".spec-driven-docs/markdownlint")
                .join(name)
                .exists(),
            "{name} survived the upgrade"
        );
    }
    assert!(
        !fixture
            .path()
            .join(".spec-driven-docs/markdownlint")
            .exists(),
        "the emptied directory was not pruned"
    );
    assert!(
        fixture
            .path()
            .join("_docs/.markdownlint-cli2.jsonc")
            .is_file()
    );
    assert!(fixture.path().join(".markdownlint-cli2.jsonc").is_file());
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

/// VERIFIES staging:a-landing-retires-or-drops-what-it-stops-landing
///
/// An edited file this release stops landing is no conflict: it stays as
/// the project's, the record forgets it, and the rest of the upgrade lands.
#[test]
fn an_edited_retired_lint_file_is_dropped_and_the_upgrade_goes_on() {
    let fixture = private_lint_layout_instance();
    let edited = ".spec-driven-docs/markdownlint/spec.markdownlint-cli2.jsonc";
    fixture.write(edited, "{ \"config\": { \"MD013\": true } }\n");
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "dropped managed file, kept as the project's: {edited}"
        )));
    assert_eq!(
        fixture.read(edited),
        "{ \"config\": { \"MD013\": true } }\n"
    );
    for name in RETIRED_LINT {
        let path = format!(".spec-driven-docs/markdownlint/{name}");
        if path != edited {
            assert!(!fixture.path().join(&path).exists(), "{path} survived");
        }
    }
    assert!(
        !fixture
            .read(".spec-driven-docs/manifest.json")
            .contains(edited)
    );
    assert!(
        fixture
            .path()
            .join("_docs/.markdownlint-cli2.jsonc")
            .is_file()
    );
}

/// A root seed the record attributes stays adopted across an upgrade: the
/// project's bytes, its entry, and the rendered baseline all survive, even
/// though the seed's own name is in the set it yields to.
#[test]
fn a_recorded_root_seed_stays_adopted_across_an_upgrade() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    let seed = fixture.read(".markdownlint-cli2.jsonc");
    let edited = seed.replace("\"ignores\": [", "\"ignores\": [\"vendor/**\", ");
    assert_ne!(seed, edited);
    fixture.write(".markdownlint-cli2.jsonc", &edited);
    let manifest = fixture
        .read(".spec-driven-docs/manifest.json")
        .replace(env!("CARGO_PKG_VERSION"), "0.12.1");
    fixture.write(".spec-driven-docs/manifest.json", &manifest);

    fixture.upgrade().assert().success();

    assert_eq!(fixture.read(".markdownlint-cli2.jsonc"), edited);
    let record: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    let entry = record["adopted_files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["destination"] == ".markdownlint-cli2.jsonc")
        .expect("the root seed is still recorded");
    let digest =
        |text: &str| spec_driven_docs::domain::ownership::Sha256::of(text.as_bytes()).to_string();
    assert_eq!(entry["baseline_sha256"], digest(&seed).as_str());
    assert_eq!(entry["sha256"], digest(&edited).as_str());
}

fn upgrade_json(fixture: &Fixture, extra: &[&str]) -> (Option<i32>, serde_json::Value) {
    let output = fixture
        .upgrade()
        .arg("--json")
        .args(extra)
        .output()
        .unwrap();
    let report = serde_json::from_slice(&output.stdout).unwrap_or(serde_json::Value::Null);
    (output.status.code(), report)
}

/// VERIFIES staging:a-landing-takes-the-choices-its-stage-recorded
#[test]
fn an_upgrade_from_a_stage_refuses_a_receipt_another_release_wrote() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let root = fixture.state_root().parent().unwrap().join("stage-upgrade");
    fixture
        .cmd()
        .args([
            "stage",
            "--target",
            &fixture.target(),
            "--output",
            root.to_str().unwrap(),
        ])
        .assert()
        .success();
    let receipt_path = root.join("stage.json");
    let held = std::fs::read_to_string(&receipt_path).unwrap();
    let mut receipt: serde_json::Value = serde_json::from_str(&held).unwrap();
    receipt["version"] = serde_json::Value::String("0.0.1".to_string());
    std::fs::write(&receipt_path, receipt.to_string()).unwrap();
    let before = fixture.tree_digest();
    fixture
        .upgrade()
        .args(["--stage", root.to_str().unwrap()])
        .assert()
        .code(73)
        .stderr(predicate::str::contains("0.0.1"));
    assert_eq!(fixture.tree_digest(), before);

    std::fs::write(&receipt_path, held).unwrap();
    fixture
        .upgrade()
        .args(["--stage", root.to_str().unwrap()])
        .assert()
        .success();
}

/// A stage records the resolved choices, and its landing writes only the
/// ones the declaration lacks: an implicit default stays implicit, a
/// comment inside a block stays where the operator wrote it, and a flag
/// naming what the declaration already holds changes no byte.
///
/// VERIFIES staging:a-landing-takes-the-choices-its-stage-recorded
#[test]
fn a_staged_upgrade_keeps_the_declaration_it_staged() {
    for (case, declaration, flags) in [
        ("implicit", "reserved: []\ngates: {}\n", &[][..]),
        (
            "explicit default",
            "reserved: []\ngates: {}\n",
            &["--writing-style", "builtin"][..],
        ),
        (
            "commented",
            "reserved: []\ngates: {}\nwriting_style:\n  # the house default\n  source: builtin\n  path: null\n",
            &[][..],
        ),
    ] {
        let fixture = Fixture::new();
        fixture.install("knowledge-base");
        fixture.write(".spec-driven-docs/config.yaml", declaration);
        let manifest = fixture
            .read(".spec-driven-docs/manifest.json")
            .replace(env!("CARGO_PKG_VERSION"), "0.7.0");
        fixture.write(".spec-driven-docs/manifest.json", &manifest);
        let root = fixture.state_root().parent().unwrap().join("stage-keep");
        fixture
            .cmd()
            .args([
                "stage",
                "--target",
                &fixture.target(),
                "--output",
                root.to_str().unwrap(),
            ])
            .args(flags)
            .assert()
            .success();
        let staged =
            std::fs::read_to_string(root.join("artifacts/.spec-driven-docs/config.yaml")).unwrap();
        assert_eq!(staged, declaration, "{case}: the stage");
        fixture
            .upgrade()
            .args(["--stage", root.to_str().unwrap()])
            .assert()
            .success();
        assert_eq!(
            fixture.read(".spec-driven-docs/config.yaml"),
            declaration,
            "{case}: the landing"
        );
    }
}

/// VERIFIES staging:an-upgrade-lists-every-retired-citation-first
#[test]
fn a_dry_run_lists_every_citation_of_a_rule_this_binary_retired() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    fixture.write(
        "docs/guides/working.md",
        "# Working\n\nSee `staging:a-rule-no-release-defines` and `staging:a-stage-writes-only-the-stage`.\n\nA local `team:own-rule` is the project's.\n",
    );
    fixture.write(
        "docs/decisions/ADR-old-choice.md",
        "# Old\n\nThe prose names `staging:a-rule-no-release-defines`.\n\nEnforced by `staging:a-stage-writes-only-the-stage` and\n`staging:a-rule-no-release-defines`.\n",
    );
    fixture.write(
        "CHANGELOG.md",
        "- retired `staging:a-rule-no-release-defines`\n",
    );
    let before = fixture.tree_digest();
    let (code, report) = upgrade_json(&fixture, &["--dry-run"]);
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report["schema"], "sdd.upgrade/1");
    let cited: Vec<(String, u64)> = report["retired_citations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|citation| {
            assert_eq!(citation["id"], "staging:a-rule-no-release-defines");
            (
                citation["path"].as_str().unwrap().to_string(),
                citation["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        cited,
        [
            ("docs/decisions/ADR-old-choice.md".to_string(), 6),
            ("docs/guides/working.md".to_string(), 3),
        ]
    );
    assert_eq!(fixture.tree_digest(), before);
}

/// VERIFIES staging:an-upgrade-lists-every-retired-citation-first
///
/// A project that keeps its own spec domain under a name this binary also
/// uses defines live rules there, so a citation of one is not retired,
/// even where this binary once retired a rule of the same name.
#[test]
fn a_rule_the_instance_defines_is_never_a_retired_citation() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    fixture.write(
        "docs/specs/SPEC-own-staging.md",
        "# Own staging\n\n### `staging:x` — X\n\nThe project MUST hold x.\n",
    );
    fixture.write(
        "docs/guides/working.md",
        "# Working\n\nSee `staging:x` and `staging:a-rule-no-release-defines`.\n",
    );
    let (code, report) = upgrade_json(&fixture, &["--dry-run"]);
    assert_eq!(code, Some(0), "{report}");
    let cited: Vec<&str> = report["retired_citations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|citation| citation["id"].as_str().unwrap())
        .collect();
    assert_eq!(cited, ["staging:a-rule-no-release-defines"]);
}

/// VERIFIES staging:a-replacement-keeps-the-bytes-it-replaces
#[test]
fn a_named_conflict_is_saved_then_replaced_and_an_unnamed_one_still_refuses() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    let lint = "docs/.markdownlint-cli2.jsonc";
    let block = ".pre-commit-config.yaml";
    let pristine_lint = fixture.read(lint);
    fixture.write(lint, "// mine\n");
    let edited_block = fixture.read(block).replace("rev: ", "rev:  ");
    fixture.write(block, &edited_block);
    let before = fixture.tree_digest();

    // One named, one not: nothing is written.
    let (code, report) = upgrade_json(&fixture, &["--replace", lint]);
    assert_eq!(code, Some(1), "{report}");
    assert_eq!(report["ok"], false);
    assert_eq!(report["conflicts"].as_array().unwrap().len(), 2);
    assert_eq!(fixture.tree_digest(), before);

    // A name that is no conflict answers no question.
    fixture
        .upgrade()
        .args([
            "--replace",
            lint,
            "--replace",
            block,
            "--replace",
            "README.md",
        ])
        .assert()
        .code(64)
        .stderr(predicate::str::contains("names no conflict"));
    assert_eq!(fixture.tree_digest(), before);

    // Both named: each is saved first, then replaced.
    let (code, report) = upgrade_json(&fixture, &["--replace", lint, "--replace", block]);
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(fixture.read(lint), pristine_lint);
    assert!(!fixture.read(block).contains("rev:  "));
    let replaced = report["replaced"].as_array().unwrap();
    assert_eq!(replaced.len(), 2);
    let saved = |path: &str| {
        let entry = replaced.iter().find(|entry| entry["path"] == path).unwrap();
        std::path::PathBuf::from(entry["saved_to"].as_str().unwrap())
    };
    assert_eq!(std::fs::read_to_string(saved(lint)).unwrap(), "// mine\n");
    assert_eq!(std::fs::read_to_string(saved(block)).unwrap(), edited_block);
    let snapshots = fixture.state_root().join("spec-driven-docs/snapshots");
    assert!(
        saved(lint).starts_with(&snapshots),
        "{}",
        saved(lint).display()
    );
    assert!(saved(lint).to_str().unwrap().contains("/replaced/"));
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

#[test]
fn a_replacement_goes_under_the_declared_docs_scratch() {
    let fixture = Fixture::new();
    fixture
        .cmd()
        .args([
            "init",
            "--target",
            &fixture.target(),
            "--profile",
            "codebase",
            "--docs-scratch",
            ".docs-scratch",
            "--apply",
        ])
        .assert()
        .success();
    let lint = "docs/.markdownlint-cli2.jsonc";
    fixture.write(lint, "// mine\n");
    let (code, report) = upgrade_json(&fixture, &["--replace", lint, "--dry-run"]);
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(
        fixture.read(lint),
        "// mine\n",
        "a dry run replaced the file"
    );
    let (code, _) = upgrade_json(&fixture, &["--replace", lint]);
    assert_eq!(code, Some(0));
    assert_eq!(
        fixture.read(".docs-scratch/replaced/docs/.markdownlint-cli2.jsonc"),
        "// mine\n"
    );

    // A saved copy with other bytes is somebody's earlier answer.
    fixture.write(lint, "// mine again\n");
    fixture
        .upgrade()
        .args(["--replace", lint])
        .assert()
        .code(73)
        .stderr(predicate::str::contains("already keeps other bytes"));
    assert_eq!(fixture.read(lint), "// mine again\n");
}

/// VERIFIES distribution:an-instance-carries-the-skills
///
/// An instance an earlier release landed carries no skill. The upgrade lands
/// both packages under both roots, and the result verifies.
#[test]
fn an_upgrade_brings_the_skills_to_an_older_instance() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    for root in [".claude", ".agents"] {
        std::fs::remove_dir_all(fixture.path().join(root)).unwrap();
    }
    let mut manifest: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    manifest["managed_files"]
        .as_array_mut()
        .unwrap()
        .retain(|entry| !entry["destination"].as_str().unwrap().contains("/skills/"));
    manifest["canon_version"] = "0.16.0".into();
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &format!("{}\n", serde_json::to_string_pretty(&manifest).unwrap()),
    );
    fixture.upgrade().assert().success();
    for file in spec_driven_docs::embedded::skill_inventory().unwrap() {
        assert_eq!(
            std::fs::read(fixture.path().join(&file.destination)).unwrap(),
            file.bytes,
            "{}",
            file.destination
        );
    }
    fixture
        .cmd()
        .args(["verify", "--target", &fixture.target()])
        .assert()
        .success();
}

/// Rewrite the version the instance record names.
fn record_at(fixture: &Fixture, version: &str) {
    let mut record: serde_json::Value =
        serde_json::from_str(&fixture.read(".spec-driven-docs/manifest.json")).unwrap();
    record["canon_version"] = version.into();
    fixture.write(
        ".spec-driven-docs/manifest.json",
        &format!("{}\n", serde_json::to_string_pretty(&record).unwrap()),
    );
}

/// VERIFIES staging:an-upgrade-from-an-older-release-names-the-skill-route
#[test]
fn an_upgrade_from_an_older_record_names_the_skill_route_first() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    record_at(&fixture, "0.16.0");
    let (code, report) = upgrade_json(&fixture, &["--dry-run"]);
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report["next"], MOVED);
    assert_eq!(report["lines"][0], MOVED, "{report}");
    let text = String::from_utf8(
        fixture
            .upgrade()
            .assert()
            .success()
            .get_output()
            .stdout
            .clone(),
    )
    .unwrap();
    assert_eq!(text.lines().next(), Some(MOVED), "{text}");
}

/// VERIFIES staging:an-upgrade-from-an-older-release-names-the-skill-route
#[test]
fn an_upgrade_at_the_same_version_names_no_skill_route() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let (code, report) = upgrade_json(&fixture, &["--dry-run"]);
    assert_eq!(code, Some(0), "{report}");
    assert!(report.get("next").is_none(), "{report}");
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains(MOVED).not());
}

/// The bullet the managed documentation block carries for a pin move.
const PIN_MOVE_BULLET: &str = "- After an sdd pin move, run the upgrade through the sdd-setup skill of the sdd in the devshell (`sdd skill show sdd-setup` before `sdd upgrade`), never a host copy.";

/// VERIFIES instance:the-agents-block-stays-managed
#[test]
fn a_landed_agents_block_carries_the_pin_move_bullet_once() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    record_at(&fixture, "0.16.0");
    fixture.upgrade().assert().success();
    let agents = fixture.read("AGENTS.md");
    assert_eq!(agents.matches(PIN_MOVE_BULLET).count(), 1, "{agents}");
}

/// Every file under the target outside `.git/`, by path relative to it.
fn files(fixture: &Fixture) -> std::collections::BTreeMap<String, Vec<u8>> {
    walkdir::WalkDir::new(fixture.path())
        .into_iter()
        .filter_entry(|entry| entry.file_name() != ".git")
        .map(Result::unwrap)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            let path = entry.path().strip_prefix(fixture.path()).unwrap();
            (
                path.to_str().unwrap().to_string(),
                std::fs::read(entry.path()).unwrap(),
            )
        })
        .collect()
}

/// The paths a stopped landing lists after `label`, up to the next clause.
fn listed(report: &str, label: &str) -> std::collections::BTreeSet<String> {
    let Some((_, rest)) = report.split_once(label) else {
        return std::collections::BTreeSet::new();
    };
    let end = rest
        .find("; ")
        .or_else(|| rest.find(", the previous record"));
    rest[..end.unwrap()]
        .split(", ")
        .map(str::to_string)
        .collect()
}

const RECORD: &str = ".spec-driven-docs/manifest.json";
const PACKAGE: &str = ".claude/skills/sdd-write-docs";
const RETIRED: [&str; 2] = [
    ".claude/skills/old-a/SKILL.md",
    ".claude/skills/old-b/SKILL.md",
];

/// An instance of an older release: every managed file holds older bytes the
/// record vouches for, and two of them are retired since. Where `shipped` is
/// false, that release did not ship [`PACKAGE`] yet.
fn older_instance(shipped: bool) -> Fixture {
    use sha2::Digest;
    let fixture = Fixture::new();
    fixture.install("codebase");
    let mut record: serde_json::Value = serde_json::from_str(&fixture.read(RECORD)).unwrap();
    let managed = record["managed_files"].as_array_mut().unwrap();
    for path in RETIRED {
        managed.push(serde_json::json!({ "source": path, "destination": path, "sha256": "" }));
    }
    if !shipped {
        managed.retain(|entry| !entry["destination"].as_str().unwrap().starts_with(PACKAGE));
        std::fs::remove_dir_all(fixture.path().join(PACKAGE)).unwrap();
    }
    for entry in managed {
        fixture.write(entry["destination"].as_str().unwrap(), "older\n");
        entry["sha256"] = hex::encode(sha2::Sha256::digest("older\n")).into();
    }
    record["canon_version"] = "0.16.0".into();
    fixture.write(RECORD, &serde_json::to_string_pretty(&record).unwrap());
    fixture
}

/// Run the upgrade while `folder` denies writes, so it stops there.
fn stopped_upgrade(fixture: &Fixture, folder: &str) -> std::process::Output {
    use std::os::unix::fs::PermissionsExt;
    let folder = fixture.path().join(folder);
    let mode = |bits| {
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(bits)).unwrap();
    };
    mode(0o500);
    let output = fixture.upgrade().output().unwrap();
    mode(0o700);
    output
}

/// VERIFIES staging:the-manifest-is-written-last
/// VERIFIES staging:a-partial-failure-reports-what-it-completed
///
/// The landing stops at a folder it cannot create, at a write into a folder
/// that denies it, and at a deletion. Each time, the report equals what
/// changed on disk.
#[test]
fn an_upgrade_that_stops_partway_reports_what_it_completed() {
    let [gone_first, gone_last] = RETIRED;
    // The folder that denies writes, whether the older release shipped the
    // package, and the path the landing cannot finish.
    let cases = [
        (".claude/skills", false, PACKAGE),
        (PACKAGE, true, PACKAGE),
        (".claude/skills/old-b", true, gone_last),
    ];
    for (denied, shipped, failing) in cases {
        let fixture = older_instance(shipped);
        let before = files(&fixture);
        let output = stopped_upgrade(&fixture, denied);

        let report = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(73), "{denied}: {report}");
        let after = files(&fixture);
        let written: std::collections::BTreeSet<String> = after
            .iter()
            .filter(|(path, bytes)| before.get(*path) != Some(*bytes))
            .map(|(path, _)| path.clone())
            .collect();
        let removed: std::collections::BTreeSet<String> = before
            .keys()
            .filter(|path| !after.contains_key(*path))
            .cloned()
            .collect();
        assert!(!written.is_empty(), "{denied}: nothing landed first");
        assert_eq!(
            listed(&report, "hold candidate bytes: "),
            written,
            "{denied}: the report and the disk disagree"
        );
        assert_eq!(
            listed(&report, "were removed: "),
            removed,
            "{denied}: the report and the disk disagree"
        );
        assert_eq!(removed.contains(gone_first), failing == gone_last);
        assert!(
            report.contains(&format!("the landing stopped at {failing}")),
            "{denied}: the failing path is not named: {report}"
        );
        assert_eq!(after[RECORD], before[RECORD], "{denied}: the record moved");
        assert!(
            report.contains(
                "the previous record still stands, and running this again finishes the rest"
            ),
            "{denied}: {report}"
        );

        fixture.upgrade().assert().success();
        fixture
            .cmd()
            .args(["verify", "--target", &fixture.target()])
            .assert()
            .success();
    }
}

/// VERIFIES staging:a-partial-failure-reports-what-it-completed
///
/// A first landing has no record, so the rerun refuses the skill folder the
/// stopped run began. The message names that folder beside the rerun.
#[test]
fn a_first_landing_that_stops_partway_names_the_folder_the_rerun_refuses() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let init = || {
        let mut command = fixture.cmd();
        command.args(["init", "--target", &fixture.target()]);
        command.args(["--profile", "codebase", "--apply"]);
        command
    };
    let folder = fixture.path().join(".agents");
    std::fs::create_dir(&folder).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
    let output = init().output().unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();

    let report = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(73), "{report}");
    assert!(
        report.contains("the landing stopped at .agents/skills/"),
        "{report}"
    );
    let written: std::collections::BTreeSet<String> = files(&fixture).into_keys().collect();
    assert_eq!(listed(&report, "hold candidate bytes: "), written);
    let (_, aside) = report.split_once("after you move aside ").unwrap();
    let (aside, _) = aside
        .split_once(", which no record attributes yet")
        .unwrap();
    for name in aside.split(", ") {
        std::fs::remove_dir_all(fixture.path().join(name)).unwrap();
    }
    init().assert().success();
}

/// VERIFIES distribution:upgrade-conflicts-are-atomic
///
/// A managed file that holds the candidate's bytes under an older digest is
/// a record to write, not a conflict and not a finished upgrade.
#[test]
fn candidate_bytes_under_a_stale_digest_are_recorded_at_the_current_version() {
    let fixture = Fixture::new();
    fixture.install("codebase");
    let landed = fixture.read(RECORD);
    let record: serde_json::Value = serde_json::from_str(&landed).unwrap();
    let digest = record["managed_files"][0]["sha256"].as_str().unwrap();
    fixture.write(RECORD, &landed.replace(digest, &"0".repeat(64)));
    fixture.upgrade().assert().success();
    assert!(fixture.read(RECORD).contains(digest));
    fixture
        .upgrade()
        .assert()
        .success()
        .stdout(predicate::str::contains("OK already at"));
}

/// VERIFIES distribution:upgrade-conflicts-are-atomic
///
/// After a stopped run, the rerun accepts exactly the candidate's bytes. An
/// edit to a file that run wrote, to one it did not reach, and to a managed
/// block is a conflict each, and the rerun changes nothing.
#[test]
fn an_edit_after_a_stopped_upgrade_is_still_a_conflict() {
    let fixture = older_instance(true);
    let written = ".claude/skills/sdd-setup/SKILL.md";
    let unreached = ".claude/skills/sdd-write-docs/SKILL.md";
    let output = stopped_upgrade(&fixture, PACKAGE);
    assert_eq!(output.status.code(), Some(73));
    assert_ne!(fixture.read(written), "older\n", "the run wrote nothing");
    assert_eq!(fixture.read(unreached), "older\n", "the run reached it");

    fixture.write(written, &format!("{}edited\n", fixture.read(written)));
    fixture.write(unreached, "edited\n");
    let agents = fixture.read("AGENTS.md");
    let line = "- Run `sdd verify` before handoff.";
    assert!(agents.contains(line));
    fixture.write("AGENTS.md", &agents.replace(line, "- Edited."));
    let before = files(&fixture);

    let output = fixture.upgrade().output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report = String::from_utf8(output.stdout).unwrap();
    let conflicts: Vec<&str> = report
        .lines()
        .filter(|line| line.starts_with("CONFLICT "))
        .collect();
    assert_eq!(
        conflicts,
        [
            format!("CONFLICT locally edited managed file: {written}"),
            format!("CONFLICT locally edited managed file: {unreached}"),
            "CONFLICT locally edited managed block: AGENTS.md".to_string(),
        ]
    );
    assert!(files(&fixture) == before, "the refused rerun wrote");
}

/// VERIFIES staging:one-writer-holds-the-target
#[test]
fn a_landing_refuses_a_target_another_process_holds() {
    use sha2::Digest;
    use spec_driven_docs::transaction::lock::Lock;

    let fixture = Fixture::new();
    fixture.install("codebase");
    let target = std::fs::canonicalize(fixture.path()).unwrap();
    let key = hex::encode(sha2::Sha256::digest(target.to_str().unwrap()));
    let lock = fixture
        .state_root()
        .join(format!("spec-driven-docs/locks/{key}.lock"));
    let held = Lock::exclusive(camino::Utf8Path::from_path(&lock).unwrap(), "landing").unwrap();
    let before = files(&fixture);
    let init = ["init", "--profile", "codebase", "--apply"];
    for args in [&init[..], &["upgrade"]] {
        fixture
            .cmd()
            .args(args)
            .args(["--target", &fixture.target()])
            .assert()
            .code(73)
            .stderr(predicate::str::contains(format!(
                "is held by process {} (landing)",
                std::process::id()
            )));
    }
    assert!(files(&fixture) == before, "a refused landing wrote");
    drop(held);
    fixture.upgrade().assert().success();
}

/// VERIFIES distribution:instances-operate-offline
///
/// No program is on the `PATH`, so no verb can hand a request to another
/// tool, and nothing tells the binary to stay offline.
#[test]
fn every_instance_verb_runs_alone() {
    let fixture = older_instance(true);
    let empty = tempfile::tempdir().unwrap();
    let target = fixture.target();
    for args in [
        &["upgrade", "--target", &target][..],
        &["verify", "--target", &target],
        &["docs"],
        &["method", "glossary"],
        &["spec", "distribution"],
        &["template", "adr"],
    ] {
        fixture
            .cmd()
            .args(args)
            .env("PATH", empty.path())
            .env_remove(support::OFFLINE.0)
            .assert()
            .success();
    }
}
