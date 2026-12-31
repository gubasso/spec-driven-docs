//! Canon invariants: checks only this repository has.
//!
//! These never reach an instance — an instance holding them would be gated
//! on a release process it does not run. The delivered-set wiring check
//! lives in `cmd_hooks.rs`; here live the license split, the version
//! alignment, the boundary keeping a canon check out of the delivery, and
//! the two obligations this repository carries because it is an instance of
//! itself: its record is regenerated rather than owned, and its managed
//! block is the render applied with this checkout's entry prefix rather
//! than installed.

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

use std::path::{Path, PathBuf};

fn canon() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(canon().join(relative))
        .unwrap_or_else(|_| panic!("{relative} is missing"))
}

/// VERIFIES release:license-declares-both-halves
#[test]
fn the_license_declares_both_halves_and_the_crate_agrees() {
    let license = read("LICENSE");
    for half in ["LICENSE-MIT", "LICENSE-CC-BY-4.0"] {
        assert!(license.contains(half), "LICENSE does not name {half}");
        assert!(!read(half).is_empty(), "{half} is empty");
    }
    assert!(
        license.contains("MIT AND CC-BY-4.0"),
        "LICENSE lost its SPDX expression"
    );
    assert!(
        read("Cargo.toml").contains("license = \"MIT AND CC-BY-4.0\""),
        "Cargo.toml license disagrees with LICENSE"
    );
}

/// VERIFIES release:versions-are-semantic-and-aligned
#[test]
fn the_payload_record_carries_this_crate_version() {
    let record: serde_json::Value =
        serde_json::from_str(&read("instance/payload-manifest.json")).unwrap();
    assert_eq!(
        record["schema"], "sdd.payload-manifest/1",
        "regenerate with 'just manifest'"
    );
    assert_eq!(
        record["version"],
        env!("CARGO_PKG_VERSION"),
        "Cargo.toml states the version; regenerate with 'just manifest'"
    );
}

/// VERIFIES release:versions-are-semantic-and-aligned
#[test]
fn the_lock_file_carries_this_crate_version() {
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        version
            .parse::<spec_driven_docs::domain::version::CanonVersion>()
            .is_ok(),
        "Cargo.toml states {version}, which is no semantic version"
    );
    let lock: toml::Value = toml::from_str(&read("Cargo.lock")).unwrap();
    let held = lock["package"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"].as_str() == Some(env!("CARGO_PKG_NAME")))
        .expect("Cargo.lock does not name this crate");
    assert_eq!(
        held["version"].as_str(),
        Some(version),
        "Cargo.toml states the version; let cargo rewrite Cargo.lock"
    );
}

/// VERIFIES release:a-canon-gate-is-not-delivered
///
/// The block an instance receives is rendered at install time and committed
/// nowhere, so the render itself is what this reads.
#[test]
fn the_delivered_block_carries_no_canon_check() {
    use spec_driven_docs::services::hooks_render::{RenderOptions, render_block};

    let delivered = render_block(&RenderOptions::default());
    for canon_only in [
        "cargo-nextest",
        "cargo-clippy",
        "cargo-fmt",
        "self-manifest",
    ] {
        assert!(
            !delivered.contains(&format!("- id: {canon_only}")),
            "{canon_only} is a canon-side check and must not be delivered"
        );
    }
}

fn recorded_manifest() -> serde_json::Value {
    serde_json::from_str(&read(".spec-driven-docs/manifest.json")).unwrap()
}

fn recorded_destinations(manifest: &serde_json::Value, class: &str) -> Vec<String> {
    manifest[class]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["destination"].as_str().unwrap().to_string())
        .collect()
}

/// VERIFIES release:the-payload-record-describes-its-tree
///
/// The committed record is what the tree describes now, at the tree's own
/// crate version, whatever sdd the devshell pins: the pinned sdd never
/// writes it. A payload source edited without `just manifest` fails here.
#[test]
fn the_payload_record_describes_its_tree() {
    use spec_driven_docs::services::self_manifest::{PayloadRecord, describe};

    let root = camino::Utf8PathBuf::from_path_buf(canon()).unwrap();
    let committed: PayloadRecord =
        serde_json::from_str(&read("instance/payload-manifest.json")).unwrap();
    let described = describe(&root).unwrap();
    assert_eq!(described.version.to_string(), env!("CARGO_PKG_VERSION"));
    for file in &described.files {
        let recorded = committed.files.iter().find(|held| held.path == file.path);
        assert_eq!(
            recorded.map(|held| &held.sha256),
            Some(&file.sha256),
            "{} differs from the payload record; run 'just manifest'",
            file.path
        );
    }
    assert_eq!(
        committed, described,
        "the payload record does not describe this tree; run 'just manifest'"
    );

    // Negative control: one edited payload source, and the description of
    // the copy no longer equals the record.
    let copy = tempfile::tempdir().unwrap();
    let copy_root = camino::Utf8PathBuf::from_path_buf(copy.path().to_path_buf()).unwrap();
    for file in &described.files {
        let to = copy_root.join(&file.path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(root.join(&file.path), &to).unwrap();
    }
    assert_eq!(describe(&copy_root).unwrap(), described);
    let edited = copy_root.join("instance/payload/_docs/specs/SPEC-docs-specs.md");
    let mut text = std::fs::read_to_string(&edited).unwrap();
    text.push_str("\nAn edit nobody recorded.\n");
    std::fs::write(&edited, text).unwrap();
    assert_ne!(describe(&copy_root).unwrap(), committed);
}

/// VERIFIES release:the-canon-runs-its-previous-release
///
/// The managed region is the render of the pinned sdd, which `just hooks`
/// applies, so every entry runs `sdd` from the devshell and none runs the
/// sdd built from this tree. The gates under development judge the canon
/// through `the_tree_gates_pass_on_the_canon` instead.
#[test]
fn the_managed_hooks_run_the_pinned_sdd() {
    let config = read(".pre-commit-config.yaml");
    let (begin, end) = (
        config
            .find("BEGIN spec-driven-docs")
            .expect("no managed region"),
        config
            .find("END spec-driven-docs")
            .expect("no managed region"),
    );
    let region = &config[begin..end];
    let entries: Vec<&str> = region
        .lines()
        .filter_map(|line| line.trim().strip_prefix("entry: "))
        .collect();
    assert!(!entries.is_empty(), "the managed region holds no entry");
    for entry in entries {
        assert!(
            entry.starts_with("sdd "),
            "{entry}: a managed hook runs the sdd of the tree; run 'just hooks'"
        );
    }
}

/// VERIFIES release:the-canon-runs-its-previous-release
///
/// The recipes that operate an instance run the pinned sdd, the payload
/// record and the scratch round trip run the sdd of the tree, and no recipe
/// installs a project tool on the host.
#[test]
fn the_instance_recipes_use_the_pinned_sdd() {
    let justfile = read("justfile");
    let recipe = |name: &str| -> Vec<String> {
        let mut lines = justfile.lines().skip_while(|line| {
            !(line.starts_with(&format!("{name}:")) || line.starts_with(&format!("{name} ")))
        });
        assert!(lines.next().is_some(), "the recipe {name} is missing");
        lines
            .take_while(|line| line.starts_with("    "))
            .map(|line| line.trim().to_string())
            .collect()
    };
    for name in [
        "hooks",
        "instantiate",
        "verify-instance",
        "upgrade-instance",
    ] {
        let body = recipe(name);
        assert!(
            body.iter().all(|line| line.starts_with("sdd ")),
            "{name} must run the pinned sdd: {body:?}"
        );
    }
    for name in ["manifest", "build"] {
        assert!(
            recipe(name)
                .iter()
                .any(|line| line.contains("cargo run -q --")),
            "{name} tests or builds the tree, so it runs the sdd of the tree"
        );
    }
    assert!(
        !justfile.lines().any(|line| line.starts_with("install:")),
        "a project tool is never installed on the host"
    );
}

/// The form of a pin write that a command line carries, if any: a command
/// that moves a flake input, or a write whose target is `flake.nix` or
/// `flake.lock`. A read of either file, such as `jq` or `nix flake check`,
/// is no write.
fn pin_write(line: &str) -> Option<&'static str> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    for form in ["nix flake update", "nix flake lock", "flake-edit"] {
        if line.contains(form) {
            return Some(form);
        }
    }
    let words: Vec<&str> = line
        .split(|c: char| c.is_whitespace() || c == ';' || c == '|' || c == '&')
        .filter(|word| !word.is_empty())
        .collect();
    let is_pin = |word: &str| {
        let word = word.trim_matches(|c| c == '"' || c == '\'');
        word.ends_with("flake.nix") || word.ends_with("flake.lock")
    };
    if !words
        .iter()
        .any(|word| is_pin(word.trim_start_matches('>')))
    {
        return None;
    }
    for (index, word) in words.iter().enumerate() {
        let redirect = word.starts_with('>')
            && (is_pin(word.trim_start_matches('>'))
                || words.get(index + 1).is_some_and(|next| is_pin(next)));
        if redirect {
            return Some("a redirect into the pin");
        }
    }
    let editors = [
        "sed -i",
        "perl -i",
        "tee ",
        "cp ",
        "mv ",
        "truncate ",
        "install ",
    ];
    editors
        .iter()
        .any(|editor| line.starts_with(editor) || line.contains(&format!(" {editor}")))
        .then_some("an edit of the pin")
}

/// VERIFIES release:the-rk-pin-has-two-facts-and-one-mover
///
/// The operator is the one mover of the pins: no recipe, script, or local
/// hook of this repository moves a flake input or writes `flake.nix` or
/// `flake.lock`. The negative cases hold each form to a rejection.
#[test]
fn no_recipe_script_or_hook_writes_the_pin() {
    for rejected in [
        "nix flake update spec-driven-docs",
        "nix flake lock --update-input release-kit",
        "flake-edit change release-kit github:gubasso/release-kit/v1.0.0",
        "sed -i 's/v0.1.0/v0.2.0/' flake.nix",
        "echo '{}' > flake.lock",
        "jq . new.json >flake.lock",
        "cat new | tee flake.nix",
        "cp /tmp/lock flake.lock",
    ] {
        assert!(
            pin_write(rejected).is_some(),
            "the check misses a pin write: {rejected}"
        );
    }
    for accepted in [
        "nix flake check",
        "jq '.nodes' flake.lock",
        "nixfmt flake.nix",
        "# the operator runs nix flake update",
    ] {
        assert!(
            pin_write(accepted).is_none(),
            "the check rejects a read: {accepted}"
        );
    }

    let mut found = Vec::new();
    let mut judge = |source: &str, text: &str| {
        for line in text.lines() {
            if let Some(form) = pin_write(line) {
                found.push(format!("{source}: {form}: {}", line.trim()));
            }
        }
    };
    judge("justfile", &read("justfile"));
    for entry in walkdir::WalkDir::new(canon().join("scripts"))
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        let source = entry
            .path()
            .strip_prefix(canon())
            .unwrap()
            .display()
            .to_string();
        judge(&source, &std::fs::read_to_string(entry.path()).unwrap());
    }
    let config: yaml_serde::Value = yaml_serde::from_str(&read(".pre-commit-config.yaml")).unwrap();
    let repos = config["repos"].as_sequence().expect("no repos");
    let local = repos
        .iter()
        .filter(|repo| repo["repo"].as_str() == Some("local"));
    for hook in local.flat_map(|repo| repo["hooks"].as_sequence().into_iter().flatten()) {
        if let Some(entry) = hook["entry"].as_str() {
            let id = hook["id"].as_str().unwrap_or("?");
            judge(&format!("hook {id}"), entry);
        }
    }
    assert!(
        found.is_empty(),
        "release:the-rk-pin-has-two-facts-and-one-mover: the operator alone moves the pin, and these write it: {found:#?}"
    );
}

/// VERIFIES release:the-canon-runs-its-previous-release
///
/// The devshell carries the release the `spec-driven-docs` input pins, and
/// that release is not newer than this tree. Inside the devshell, the `sdd`
/// on PATH answers with that version.
#[test]
fn the_devshell_sdd_is_the_pinned_release() {
    let lock: serde_json::Value = serde_json::from_str(&read("flake.lock")).unwrap();
    let tag = lock["nodes"]["spec-driven-docs"]["original"]["ref"]
        .as_str()
        .expect("flake.lock pins no spec-driven-docs tag");
    let pinned = tag.strip_prefix('v').expect("the pin is a release tag");
    let flake = read("flake.nix");
    assert!(
        flake.contains(&format!("url = \"github:gubasso/spec-driven-docs/{tag}\";")),
        "flake.nix and flake.lock name different releases"
    );
    assert!(
        flake.contains("spec-driven-docs.packages.${system}.default"),
        "the devshell does not carry the pinned sdd"
    );
    let parse = |version: &str| -> Vec<u64> {
        version
            .split('.')
            .map(|part| part.parse().unwrap())
            .collect()
    };
    assert!(
        parse(pinned) <= parse(env!("CARGO_PKG_VERSION")),
        "the pin {tag} is newer than this tree"
    );
    let on_path = std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|dir| dir.join("sdd"))
            .find(|candidate| candidate.is_file())
    });
    if let Some(sdd) = on_path.filter(|sdd| sdd.starts_with("/nix/store")) {
        let output = std::process::Command::new(&sdd)
            .arg("--version")
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            format!("sdd {pinned}"),
            "the devshell's sdd is not the pinned release"
        );
    }
}

/// Every file under `root` a hook can receive, relative to it.
fn hook_files(root: &std::path::Path) -> Vec<String> {
    let mut files: Vec<String> = walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            !(entry.depth() == 1
                && [".git", ".direnv", "target", "node_modules"].contains(&name.as_ref()))
        })
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            entry
                .path()
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    files.sort();
    files
}

/// Run one gate of the tree's sdd at `root` with the arguments its rendered
/// hook receives: no path for a gate that runs always, else every file its
/// `types` admit, which the gate narrows by its own declared patterns.
fn tree_gate(
    root: &std::path::Path,
    gate: &spec_driven_docs::gates::GateSpec,
    files: &[String],
) -> std::process::Output {
    let admitted: Vec<&String> = if gate.always_run {
        Vec::new()
    } else {
        files
            .iter()
            .filter(|file| match gate.types {
                Some("markdown") => file.ends_with(".md") || file.ends_with(".markdown"),
                Some("text") => std::fs::read(root.join(file))
                    .is_ok_and(|bytes| std::str::from_utf8(&bytes).is_ok()),
                _ => true,
            })
            .collect()
    };
    std::process::Command::new(env!("CARGO_BIN_EXE_sdd"))
        .arg("gate")
        .arg(gate.id.as_str())
        .args(admitted)
        .current_dir(root)
        .output()
        .expect("sdd runs")
}

/// The date the canon's tracking registry is judged as of: its newest
/// `last_checked`.
///
/// The wall clock would fail a tree that passed once an entry ages past its
/// cadence, and that failure breaks every later build of a released tag.
/// The newest check is the earliest day the tree can have passed the hook,
/// so the judgment holds on every day after it.
fn canon_registry_date() -> jiff::civil::Date {
    let registry =
        spec_driven_docs::domain::tracking::parse(&read("_docs/reference/tracking.yaml"))
            .expect("the canon's tracking registry parses");
    registry
        .tracked
        .iter()
        .map(|entry| {
            entry
                .last_checked
                .parse::<jiff::civil::Date>()
                .expect("last_checked is an ISO date")
        })
        .max()
        .expect("the canon's tracking registry tracks an entry")
}

/// VERIFIES release:the-canon-runs-its-previous-release
///
/// The hooks run the previous release, so the gates under development judge
/// the canon's documents here: every gate of the tree, over the canon, with
/// its declaration. The tracking registry gate reads the clock, so it judges
/// the canon in process as of [`canon_registry_date`], and the result does
/// not depend on the day the suite runs. The negative control copies the
/// canon, plants one known violation per gate family, and proves each
/// planted gate fails.
#[test]
fn the_tree_gates_pass_on_the_canon() {
    let gates = spec_driven_docs::gates::GATES;
    let files = hook_files(&canon());
    for gate in gates {
        if gate.id.as_str() == "tracking-registry" {
            let ctx = spec_driven_docs::gates::GateCtx::new(canon().to_str().unwrap());
            let violations =
                spec_driven_docs::gates::tracking_registry::judge(&ctx, canon_registry_date())
                    .expect("the tracking registry reads");
            assert!(
                violations.is_empty(),
                "tracking-registry fails on the canon:\n{}",
                violations
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            continue;
        }
        let output = tree_gate(&canon(), gate, &files);
        assert!(
            output.status.success(),
            "{} fails on the canon:\n{}{}",
            gate.id.as_str(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let copy = tempfile::tempdir().unwrap();
    for entry in walkdir::WalkDir::new(canon())
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            !(entry.depth() == 1
                && [".git", ".direnv", "target", "node_modules"].contains(&name.as_ref()))
        })
        .filter_map(Result::ok)
    {
        let relative = entry.path().strip_prefix(canon()).unwrap();
        let to = copy.path().join(relative);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&to).unwrap();
        } else if entry.file_type().is_file() {
            std::fs::copy(entry.path(), &to).unwrap();
        }
    }
    let append = |relative: &str, text: &str| {
        let path = copy.path().join(relative);
        let mut held = std::fs::read_to_string(&path).unwrap_or_default();
        held.push_str(text);
        std::fs::write(path, held).unwrap();
    };
    let personal = format!("\nThe log sits at /{}/alice/notes.\n", "home");
    let planted: [(&str, &str, &str); 5] = [
        (
            "adr-cites-a-live-rule",
            "_docs/decisions/ADR-land-the-skills-into-each-instance-at-its-pin.md",
            "\nEnforced by `release:a-rule-no-spec-defines`.\n",
        ),
        (
            "spec-requirement-parts",
            "_docs/specs/SPEC-release.md",
            "\n### `release:a-planted-rule` — A planted rule\n\nThe author MUST plant it.\n",
        ),
        (
            "prose-stays-unwrapped",
            "_docs/guides/release.md",
            "\nA paragraph that a writer wrapped\nonto a second source line.\n",
        ),
        ("no-personal-path", "_docs/guides/release.md", &personal),
        (
            "tracking-registry",
            "_docs/reference/tracking.yaml",
            "  - id: planted\n",
        ),
    ];
    for (_, path, text) in planted {
        append(path, text);
    }
    let copied = hook_files(copy.path());
    for (id, path, _) in planted {
        let gate = gates
            .iter()
            .find(|gate| gate.id.as_str() == id)
            .unwrap_or_else(|| panic!("{id} is no gate"));
        let output = tree_gate(copy.path(), gate, &copied);
        assert!(
            !output.status.success(),
            "{id} passed over a planted violation in {path}"
        );
    }
}

/// The spec names `sdd spec` served at the change that moved the adoptable
/// specs under `instance/payload/`, written here so the move cannot change
/// the served set unnoticed.
const SERVED_SPECS: [&str; 19] = [
    "budget-debt",
    "comparison-docs",
    "decision-records",
    "distribution",
    "docs-discovery",
    "docs-format",
    "docs-foundations",
    "docs-specs",
    "guides",
    "instance",
    "known-issues",
    "release",
    "setup",
    "skill-format",
    "spec-to-code",
    "staging",
    "tracking",
    "writing-policy",
    "writing-style",
];

/// SATISFIES release:the-canon-is-an-ordinary-instance
///
/// The binary serves the payload specs, and the canon-only specs fill the
/// rest. Every spec copy in the canon's own documentation root is a landed
/// copy of a payload spec, and no canon-only name is also a payload name, so
/// the served set is a function of the payload and the canon-only specs.
#[test]
fn the_served_specs_are_the_payload_and_the_canon_only_specs() {
    let names = |dir: &str| -> Vec<String> {
        let mut found: Vec<String> = std::fs::read_dir(canon().join(dir))
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with("SPEC-") && name.ends_with(".md"))
            .collect();
        found.sort();
        found
    };
    let payload = names("instance/payload/_docs/specs");
    let declared: Vec<String> = spec_driven_docs::domain::profile::DECLARATION
        .adopted
        .iter()
        .filter_map(|projection| {
            projection
                .source
                .strip_prefix("instance/payload/_docs/specs/")
        })
        .filter(|name| name.starts_with("SPEC-") && name.ends_with(".md"))
        .map(String::from)
        .collect();
    for name in &payload {
        assert!(
            declared.contains(name),
            "{name} is a payload spec no projection lands"
        );
    }
    let record = recorded_manifest();
    let adopted = recorded_destinations(&record, "adopted_files");
    for name in names("_docs/specs") {
        let landed = adopted.contains(&format!("_docs/specs/{name}"));
        assert_eq!(
            landed,
            payload.contains(&name),
            "_docs/specs/{name}: a spec in both folders must be a landed copy, and a landed copy must name a payload spec"
        );
    }
    let served =
        spec_driven_docs::services::reader::list(&spec_driven_docs::services::reader::SPECS);
    assert_eq!(served, SERVED_SPECS.map(String::from).to_vec());
}

/// The gates that judge known-issue records, which this repository holds
/// to its fixture records because it keeps no record zone of its own.
const RECORD_GATES: [&str; 8] = [
    "suppression-names-its-case",
    "ki-filing",
    "ki-mechanism-walkthrough",
    "ki-report-body",
    "ki-retire-when",
    "ki-state",
    "ki-bugzilla-report-width",
    "ki-checked-date",
];

/// The fixture records pass every gate that judges a record, run with the
/// fixture directory as their record root. This is the coverage a hook
/// argument once gave; the managed region is now the render, which passes
/// no argument, so a repository-only test carries it.
#[test]
fn the_record_gates_pass_over_the_fixture_records() {
    for gate in RECORD_GATES {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_sdd"))
            .args(["gate", gate, "tests/fixtures"])
            .current_dir(canon())
            .output()
            .expect("sdd runs");
        assert!(
            output.status.success(),
            "{gate} fails over tests/fixtures:\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// The worked examples cite a case the way a project would, and the case
/// they cite is a fixture record. The declaration keeps `examples/` out of
/// the suppression gate, so this holds each token to a record instead.
#[test]
fn every_known_issue_token_under_the_examples_names_a_fixture_record() {
    let token = regex::Regex::new(r"(?:^|[^A-Za-z0-9-])(KI-[a-z0-9]+(?:-[a-z0-9]+)*)\b").unwrap();
    let mut cited = 0;
    for entry in walkdir::WalkDir::new(canon().join("examples"))
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        for found in token.captures_iter(&text) {
            let case = &found[1];
            cited += 1;
            assert!(
                canon()
                    .join("tests/fixtures")
                    .join(format!("{case}.md"))
                    .is_file(),
                "{} cites {case}, and tests/fixtures holds no such record",
                entry.path().display()
            );
        }
    }
    assert!(
        cited > 0,
        "the examples cite no case, so this proves nothing"
    );
}

/// The relative-links rule is pinned in two languages: the Rust constant the
/// rendered hook reads, and the Nix derivation the devshell and the check
/// phase run. Nix cannot read the constant, so this holds the three equal.
#[test]
fn the_relative_links_pin_is_one_version_everywhere() {
    use spec_driven_docs::domain::markdownlint::{RELATIVE_LINKS_PACKAGE, RELATIVE_LINKS_VERSION};
    use spec_driven_docs::services::hooks_render::{RenderOptions, render_block};

    let derivation = read("nix/markdownlint.nix");
    let bundled = derivation
        .lines()
        .find_map(|line| line.trim().strip_prefix("ruleVersion = \""))
        .and_then(|rest| rest.split('"').next())
        .expect("nix/markdownlint.nix names ruleVersion");
    assert_eq!(
        bundled, RELATIVE_LINKS_VERSION,
        "the devshell bundles another version"
    );
    assert!(
        render_block(&RenderOptions::default()).contains(&format!(
            "'{RELATIVE_LINKS_PACKAGE}@{RELATIVE_LINKS_VERSION}'"
        )),
        "the rendered hook pins another version"
    );
}

/// VERIFIES release:a-delivered-gate-reads-what-the-convention-owns
///
/// Every row states the subject paths it judges. The v0.6.5 rule exempted any
/// row resolving its own scope, which was 19 of the 30, so it constrained 3.
#[test]
fn every_gate_declares_what_it_judges() {
    // A row with no include judges everything its excludes leave, and four
    // do. What a row may not do is leave the question unanswered, which is
    // what the v0.6.5 rule's third clause permitted for 19 of the 30 rows.
    const JUDGES_WHAT_ITS_EXCLUDES_LEAVE: &[&str] = &[
        "gate-message-cites-a-rule",
        "no-personal-path",
        "suppression-names-its-case",
    ];

    for gate in spec_driven_docs::gates::GATES {
        let id = gate.id.to_string();
        // Every declared pattern is held to the filter grammar, on a row
        // that states an include and on one that states only excludes.
        // Branching before this check let an empty-include row ship a
        // pattern nothing validated.
        for pattern in gate.include.iter().chain(gate.exclude) {
            assert!(
                !pattern.starts_with('/') && !pattern.starts_with('!'),
                "{id} states the pattern {pattern}, which the filter grammar refuses"
            );
        }
        assert!(
            !gate.include.is_empty() || JUDGES_WHAT_ITS_EXCLUDES_LEAVE.contains(&id.as_str()),
            "{id} states no include patterns, so it judges every file its excludes \
             leave. A row that means that says so in JUDGES_WHAT_ITS_EXCLUDES_LEAVE \
             here and in a comment on its row; a row that does not states its scope."
        );
    }
}

/// Every route by which a subject path reaches a gate passes through the
/// filter, so a gate cannot judge a path the project excluded.
///
/// The inventory is the proof behind
/// `release:a-delivered-gate-reads-what-the-convention-owns`. A fourth route
/// added without a filter is a hole this test names.
///
/// VERIFIES release:a-delivered-gate-reads-what-the-convention-owns
#[test]
fn every_subject_producer_is_filter_aware() {
    let gates_rs = std::fs::read_to_string(canon().join("src/gates.rs")).unwrap();
    assert!(
        gates_rs.contains("ctx.subjects(files)"),
        "walk_files stopped filtering its result"
    );

    let command = std::fs::read_to_string(canon().join("src/commands/gate.rs")).unwrap();
    assert!(
        command.contains("subjects("),
        "the command path stopped filtering the paths pre-commit passes"
    );

    // Every gate that discovers its own subjects passes them through
    // `retained`, where the discovery is the include and the declaration's
    // exclusions still bind. This list is the inventory; a gate added to it
    // without a filtering call is the hole the source-text check cannot see,
    // which is why `cmd_gate` also asserts the behaviour per gate.
    for (file, verb) in [
        ("src/gates/paths.rs", "ctx.retained("),
        ("src/gates/spec_rule_id_unique.rs", "ctx.retained("),
        ("src/gates/spec_verify_hooks_exist.rs", "ctx.retained("),
        ("src/gates/adr_cites_a_live_rule.rs", "ctx.retained("),
        ("src/gates/adr_word_cap.rs", ".retained("),
        ("src/gates/instance_manifest.rs", "ctx.retained("),
        ("src/gates/tracking_registry.rs", ".retained("),
    ] {
        let text = std::fs::read_to_string(canon().join(file)).unwrap();
        assert!(
            text.contains(verb),
            "{file} discovers its own subjects and stopped filtering them"
        );
    }

    // No gate reaches `walkdir` directly: the one traversal is `walk_files`,
    // and it filters.
    let mut unfiltered = Vec::new();
    for entry in std::fs::read_dir(canon().join("src/gates"))
        .unwrap()
        .flatten()
    {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        if text.contains("walkdir::") {
            unfiltered.push(path.file_name().unwrap().to_string_lossy().to_string());
        }
    }
    assert!(
        unfiltered.is_empty(),
        "these gates walk the tree outside walk_files, so their subjects are \
         unfiltered: {unfiltered:?}"
    );
}

/// A row's `discovers` matches the route its implementation takes.
///
/// `--explain` reads the field, so a wrong value makes the public
/// diagnostic contradict the gate it describes.
#[test]
fn every_row_declaring_discovery_takes_the_retained_route() {
    // Every row that declares `discovers` uses the retained route, and no
    // row that does not. `--explain` reads the field, so a wrong value
    // makes the diagnostic contradict the gate it describes.
    let retained_route: &[(&str, &[&str])] = &[
        (
            "src/gates/paths.rs",
            &[
                "ki-bugzilla-report-width",
                "ki-checked-date",
                "ki-mechanism-walkthrough",
                "ki-report-body",
                "ki-retire-when",
                "ki-filing",
                "ki-state",
            ],
        ),
        (
            "src/gates/spec_rule_id_unique.rs",
            &[
                "spec-rule-id-unique",
                "spec-size-cap",
                "spec-verify-hooks-exist",
            ],
        ),
        (
            "src/gates/adr_cites_a_live_rule.rs",
            &["adr-cites-a-live-rule"],
        ),
        ("src/gates/adr_word_cap.rs", &["adr-word-cap"]),
        ("src/gates/instance_manifest.rs", &["instance-manifest"]),
        ("src/gates/tracking_registry.rs", &["tracking-registry"]),
    ];
    let declared: std::collections::BTreeSet<String> = spec_driven_docs::gates::GATES
        .iter()
        .filter(|row| row.discovers)
        .map(|row| row.id.to_string())
        .collect();
    let routed: std::collections::BTreeSet<String> = retained_route
        .iter()
        .flat_map(|(_, ids)| ids.iter().map(ToString::to_string))
        .collect();
    assert_eq!(
        declared, routed,
        "a row's `discovers` disagrees with the route its implementation takes"
    );
    for (file, _) in retained_route {
        let text = std::fs::read_to_string(canon().join(file)).unwrap();
        assert!(
            text.contains("retained("),
            "{file} serves a row declaring `discovers` and stopped using the retained route"
        );
    }
}

fn walk_markdown(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name != "target" && name != ".git" && name != "node_modules" {
                walk_markdown(&path, files);
            }
        } else if path.extension().is_some_and(|ext| ext == "md") {
            files.push(path);
        }
    }
}

/// The documentation subtrees this repository authors. A numbered document
/// in any of them is the merge collision the naming rule exists to prevent.
const DOCUMENT_SUBTREES: &[&str] = &[
    "method",
    "comparison-docs",
    "templates",
    "reference",
    "_docs",
    "instance",
    "skills",
    "skill-shared",
];

/// SATISFIES docs-foundations:a-kind-prefix-carries-a-slug
///
/// The chapter shelves are canon subtrees no instance edits, so this is a
/// canon check and not a delivered gate.
#[test]
fn no_authored_document_carries_an_ordinal_prefix() {
    let mut markdown = Vec::new();
    for subtree in DOCUMENT_SUBTREES {
        walk_markdown(&canon().join(subtree), &mut markdown);
    }
    assert!(
        !markdown.is_empty(),
        "the document subtrees hold no Markdown"
    );
    for path in markdown {
        let name = path.file_name().unwrap().to_string_lossy();
        // A digit run followed by a hyphen at the front of the slug, after
        // any uppercase kind prefix, is the allocated form. A digit inside a
        // slug, as in `2fa-setup.md`, names a subject and passes.
        let slug = match name.split_once('-') {
            Some((prefix, rest))
                if !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_uppercase()) =>
            {
                rest
            }
            _ => name.as_ref(),
        };
        let bytes = slug.as_bytes();
        let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
        let numbered = digits > 0 && bytes.get(digits) == Some(&b'-');
        assert!(
            !numbered,
            "{}: a document is named by a slug, not by a number; the reading order belongs in the directory's README.md",
            path.strip_prefix(canon()).unwrap().display()
        );
    }
}

/// SATISFIES docs-foundations:a-document-directory-explains-itself
///
/// The file exists and nothing more. Reading inside it would make the prose
/// a contract, which defeats the reason the rule asks for prose.
#[test]
fn every_directory_of_slug_named_documents_has_a_readme() {
    for directory in [
        "method",
        "comparison-docs",
        "reference/prior-art",
        "reference/tracker-markup",
    ] {
        assert!(
            canon().join(directory).join("README.md").is_file(),
            "{directory}/ holds slug-named documents and no README.md explains them"
        );
    }
}

/// The RFC 2119 spellings `method/rules.md` declines to declare. Each is a
/// synonym of a declared keyword, and `ADR-declare-one-spelling-per-requirement-level`
/// states why a synonym costs a reader a decision.
const RETIRED_KEYWORDS: &[&str] = &["SHALL", "REQUIRED", "RECOMMENDED", "OPTIONAL"];

/// Files quoting another project's terms, which keep their own words.
const QUOTED_TERMS: &[&str] = &[
    "THIRD_PARTY_NOTICES.md",
    "LICENSE",
    "LICENSE-MIT",
    "LICENSE-CC-BY-4.0",
];

/// Whether `line` carries `word` as a whole uppercase word.
fn names_uppercase_word(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + word.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
            && !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// SATISFIES docs-specs:statement-uses-an-ears-pattern
///
/// The chapter declares the set, the gate snippets and the spec's `Verify:`
/// commands run it, and this holds the authored tree to the declaration so
/// the three copies cannot drift apart in silence.
#[test]
fn no_authored_document_uses_a_retired_keyword() {
    let mut markdown = Vec::new();
    for subtree in DOCUMENT_SUBTREES {
        walk_markdown(&canon().join(subtree), &mut markdown);
    }
    for root_file in ["README.md", "AGENTS.md"] {
        markdown.push(canon().join(root_file));
    }
    for path in markdown {
        let relative = path.strip_prefix(canon()).unwrap().display().to_string();
        if QUOTED_TERMS.contains(&path.file_name().unwrap().to_str().unwrap()) {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (index, line) in text.lines().enumerate() {
            for word in RETIRED_KEYWORDS {
                assert!(
                    !names_uppercase_word(line, word),
                    "{relative}:{}: '{word}' is a synonym of a declared keyword; method/rules.md declares one spelling per level",
                    index + 1
                );
            }
        }
    }
}

#[test]
fn a_retired_keyword_is_matched_as_an_uppercase_word() {
    assert!(names_uppercase_word("The author SHALL cite it.", "SHALL"));
    assert!(names_uppercase_word("(SHALL)", "SHALL"));
    assert!(!names_uppercase_word("the author shall cite it", "SHALL"));
    assert!(!names_uppercase_word("MARSHALL", "SHALL"));
    assert!(!names_uppercase_word("OPTIONAL_FLAG", "OPTIONAL"));
}

/// SATISFIES spec-to-code:a-gate-message-cites-the-rule
#[test]
fn every_spec_defined_rule_cited_by_the_registry_resolves() {
    let mut markdown = Vec::new();
    walk_markdown(&canon().join("_docs/specs"), &mut markdown);
    let mut defined = std::collections::BTreeSet::new();
    for path in markdown {
        let text = std::fs::read_to_string(path).unwrap();
        defined.extend(spec_driven_docs::embedded::rule_ids_in(&text));
    }
    for gate in spec_driven_docs::gates::GATES {
        for rule in gate.cites {
            assert!(
                defined.contains(rule.as_str()),
                "{rule} resolves to no requirement on disk"
            );
        }
    }
}

fn skill_dirs() -> Vec<(String, String)> {
    let mut skills = Vec::new();
    for entry in std::fs::read_dir(canon().join("skills")).unwrap() {
        let entry = entry.unwrap();
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_str().unwrap().to_string();
        let text = read(&format!("skills/{name}/SKILL.md"));
        skills.push((name, text));
    }
    assert!(!skills.is_empty(), "no skills authored under skills/");
    skills
}

fn split_frontmatter(text: &str) -> (Vec<&str>, Vec<&str>) {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("---"), "SKILL.md opens with frontmatter");
    let mut frontmatter = Vec::new();
    for line in lines.by_ref() {
        if line == "---" {
            return (frontmatter, lines.collect());
        }
        frontmatter.push(line);
    }
    panic!("frontmatter never closes");
}

/// VERIFIES distribution:a-skill-obeys-the-portable-format
#[test]
fn every_skill_carries_the_portable_frontmatter() {
    let allowed = [
        "name",
        "description",
        "license",
        "compatibility",
        "metadata",
        "allowed-tools",
    ];
    for (dir, text) in skill_dirs() {
        let (frontmatter, _) = split_frontmatter(&text);
        let mut fields = std::collections::BTreeMap::new();
        for line in &frontmatter {
            if line.starts_with([' ', '\t']) {
                continue;
            }
            let (key, value) = line
                .split_once(':')
                .unwrap_or_else(|| panic!("{dir}: not a key line: {line}"));
            assert!(
                allowed.contains(&key),
                "{dir}: field '{key}' is not in the portable Agent Skills format"
            );
            let value = value.trim();
            // A YAML plain scalar never opens with '|' or '>', so this
            // rejects every block-scalar header form and nothing valid.
            assert!(
                !value.starts_with(['|', '>']),
                "{dir}: '{key}' uses a block scalar; keep portable values on one plain line"
            );
            assert!(
                fields.insert(key, value).is_none(),
                "{dir}: '{key}' appears twice in the frontmatter"
            );
        }
        assert_eq!(
            fields.get("name"),
            Some(&dir.as_str()),
            "{dir}: name differs"
        );
        assert!(
            dir.len() <= 64
                && !dir.starts_with('-')
                && !dir.ends_with('-')
                && !dir.contains("--")
                && dir
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "{dir}: name breaks the spec grammar"
        );
        let description = fields.get("description").copied().unwrap_or_default();
        assert!(
            !description.is_empty() && description.len() <= 1024,
            "{dir}: description is empty or over 1024 characters"
        );
        if let Some(compatibility) = fields.get("compatibility") {
            assert!(
                !compatibility.is_empty() && compatibility.len() <= 500,
                "{dir}: compatibility is empty or over 500 characters"
            );
        }
    }
}

/// Every skill package the payload carries, file by file, as the installer
/// composes it: the manual, the skill's own references, and the shared ones.
fn skill_packages() -> Vec<(String, Vec<(String, String)>)> {
    spec_driven_docs::embedded::skill_names()
        .into_iter()
        .map(|name| {
            let files = spec_driven_docs::embedded::skill_package(name)
                .unwrap_or_else(|error| panic!("{error}"))
                .into_iter()
                .map(|(path, bytes)| (path, String::from_utf8(bytes.to_vec()).unwrap()))
                .collect();
            (name.to_string(), files)
        })
        .collect()
}

/// SATISFIES skill-format:a-package-holds-the-manual-and-its-references
#[test]
fn every_skill_directory_holds_the_manual_and_its_references() {
    use spec_driven_docs::domain::paths::{SKILL_FILE, SKILL_REFERENCES_DIR};

    for (dir, _) in skill_dirs() {
        let root = canon().join("skills").join(&dir);
        for entry in walkdir::WalkDir::new(&root).min_depth(1) {
            let entry = entry.unwrap();
            let relative = entry.path().strip_prefix(&root).unwrap();
            let relative = relative.to_str().unwrap();
            let allowed = if entry.file_type().is_dir() {
                relative == SKILL_REFERENCES_DIR
            } else {
                relative == SKILL_FILE
                    || relative
                        .strip_prefix(&format!("{SKILL_REFERENCES_DIR}/"))
                        .is_some_and(|file| !file.contains('/') && file.ends_with(".md"))
            };
            assert!(
                allowed,
                "skills/{dir}/{relative}: a package holds SKILL.md and Markdown under references/ only (skill-format:a-package-holds-the-manual-and-its-references)"
            );
        }
    }
}

/// SATISFIES skill-format:shared-content-is-authored-once
#[test]
fn every_skill_package_composes() {
    for name in spec_driven_docs::embedded::skill_names() {
        if let Err(error) = spec_driven_docs::embedded::skill_package(name) {
            panic!("{error}");
        }
    }
}

/// VERIFIES skill-format:the-manual-links-every-reference-directly
#[test]
fn every_reference_file_is_linked_from_its_manual() {
    use spec_driven_docs::domain::paths::SKILL_FILE;

    for (dir, files) in skill_packages() {
        let manual = &files
            .iter()
            .find(|(path, _)| path == SKILL_FILE)
            .expect("every package carries its manual")
            .1;
        for (path, _) in &files {
            if path == SKILL_FILE {
                continue;
            }
            assert!(
                manual.contains(&format!("`{path}`")),
                "{dir}: SKILL.md does not link {path}, which its package carries (skill-format:the-manual-links-every-reference-directly)"
            );
        }
    }
}

/// The acronyms a skill may write in capitals. Every other word in
/// capitals is emphasis.
const ACRONYMS: &[&str] = &[
    "API", "CI", "CLI", "EARS", "HTTP", "HTTPS", "ID", "JSON", "OIDC", "PATH", "SSH", "TOML",
    "URL", "UTF", "YAML",
];

/// Drop the frontmatter, every fenced block, indented ones included, every
/// code span, and every link target, which quote rather than instruct.
fn prose_only(text: &str) -> String {
    let text = text.strip_prefix("---\n").map_or(text, |rest| {
        rest.split_once("\n---\n").map_or(rest, |(_, body)| body)
    });
    let mut kept = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let spans: Vec<&str> = line.split('`').collect();
        let mut prose = spans
            .iter()
            .step_by(2)
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        for (open, close) in [("](", ')'), ("<http", '>')] {
            while let Some(at) = prose.find(open) {
                let end = prose[at..]
                    .find(close)
                    .map_or(prose.len(), |end| at + end + 1);
                prose.replace_range(at..end, " ");
            }
        }
        kept.push(prose);
    }
    kept.join("\n")
}

/// Every word in capitals of `line`: a maximal run of ASCII letters and
/// digits holding two letters or more, every one of them uppercase.
fn words_in_capitals(line: &str) -> Vec<&str> {
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| {
            word.chars().filter(char::is_ascii_alphabetic).count() >= 2
                && !word.chars().any(|c| c.is_ascii_lowercase())
        })
        .collect()
}

/// VERIFIES skill-format:a-hard-rule-is-a-check-not-capitals
///
/// The capitals contract, case by case: each input and the words the check
/// rejects in it.
#[test]
fn the_capitals_contract_holds_its_cases() {
    let cases: [(&str, &[&str]); 6] = [
        ("Never write MUST-NOT here.", &["MUST", "NOT"]),
        ("Step A1 runs first.", &[]),
        ("Read [the gate](#NEVER) first.", &[]),
        ("Run it:\n\n  ```text\n  NEVER\n  ```\n", &[]),
        ("Write the JSON report.", &[]),
        ("Stage the candidate, then Compare it.", &[]),
    ];
    for (input, rejected) in cases {
        let prose = prose_only(input);
        let found: Vec<&str> = prose
            .lines()
            .flat_map(words_in_capitals)
            .filter(|word| !ACRONYMS.contains(word))
            .collect();
        assert_eq!(found, rejected, "{input}");
    }
}

/// VERIFIES skill-format:a-hard-rule-is-a-check-not-capitals
#[test]
fn no_skill_file_uses_capitals_for_emphasis() {
    for (dir, files) in skill_packages() {
        for (path, text) in files {
            for (index, line) in prose_only(&text).lines().enumerate() {
                for word in words_in_capitals(line) {
                    assert!(
                        ACRONYMS.contains(&word),
                        "{dir}/{path}:{}: '{word}' is written in capitals; write it as a word, or make the rule a check (skill-format:a-hard-rule-is-a-check-not-capitals)",
                        index + 1
                    );
                }
            }
        }
    }
}

#[test]
fn prose_only_drops_code_and_keeps_the_sentence() {
    let kept = prose_only(
        "---\nlicense: CC-BY-4.0\n---\nRun `NEVER` once.\n```text\nMUST\n```\nThen NOT [a](https://x/README.md).",
    );
    assert!(!kept.contains("CC") && !kept.contains("NEVER") && !kept.contains("MUST"));
    assert!(!kept.contains("README"));
    assert_eq!(words_in_capitals(&kept), ["NOT"]);
    assert!(
        words_in_capitals("UTF-8 and JSON, not Json")
            .iter()
            .all(|word| ACRONYMS.contains(word))
    );
}

/// VERIFIES skill-format:the-description-says-what-then-when
#[test]
fn every_skill_description_says_what_then_when() {
    for (dir, text) in skill_dirs() {
        let (frontmatter, _) = split_frontmatter(&text);
        let description = frontmatter
            .iter()
            .find_map(|line| line.strip_prefix("description:"))
            .unwrap_or_else(|| panic!("{dir}: no description"))
            .trim();
        let rule = "skill-format:the-description-says-what-then-when";
        assert!(
            description.chars().count() <= 1024,
            "{dir}: the description is over 1,024 characters ({rule})"
        );
        assert!(
            !description.contains(['<', '>']),
            "{dir}: the description carries an angle bracket ({rule})"
        );
        let first = description
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .trim_end_matches(',');
        assert!(
            first != "Use" && first.ends_with('s'),
            "{dir}: the description opens with '{first}', not with what the skill does in the third person ({rule})"
        );
        let what = description.find(". ").unwrap_or(description.len());
        let when = description.find("Use when").unwrap_or_else(|| {
            panic!("{dir}: the description never says when to use the skill ({rule})")
        });
        assert!(
            what < when,
            "{dir}: the description says when before it says what ({rule})"
        );
    }
}

/// The text of one file the `sdd-setup` package carries.
fn setup_file(relative: &str) -> String {
    read(&format!("skills/sdd-setup/{relative}"))
}

/// Every file of the `sdd-setup` package, joined, for a phrase whose owner
/// is the package rather than one file.
fn setup_package_text() -> String {
    skill_packages()
        .into_iter()
        .find(|(name, _)| name == "sdd-setup")
        .expect("the payload carries sdd-setup")
        .1
        .into_iter()
        .map(|(_, text)| text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The lines of one `## ` section of a body, heading included.
fn section<'a>(body: &[&'a str], heading: &str) -> Vec<&'a str> {
    let start = body
        .iter()
        .position(|line| *line == heading)
        .unwrap_or_else(|| panic!("no '{heading}' section"));
    let end = body[start + 1..]
        .iter()
        .position(|line| line.starts_with("## "))
        .map_or(body.len(), |offset| start + 1 + offset);
    body[start..end].to_vec()
}

/// VERIFIES distribution:a-skill-checks-its-host-before-it-plans
/// VERIFIES distribution:a-skill-plans-before-it-acts
#[test]
fn every_skill_routes_to_the_pre_flight_first_and_names_the_plan_gate() {
    for (dir, text) in skill_dirs() {
        let (_, body) = split_frontmatter(&text);
        let sections: Vec<usize> = body
            .iter()
            .enumerate()
            .filter(|(_, line)| line.starts_with("## "))
            .map(|(index, _)| index)
            .collect();
        let first = *sections
            .first()
            .unwrap_or_else(|| panic!("{dir}: the body has no sections"));
        let end = sections.get(1).copied().unwrap_or(body.len());
        let opening = body[first..end].join("\n");
        // Both gates are named by the path they carry inside the package,
        // relative to the skill's own root, which is what every documented
        // host resolves a supporting file against.
        assert!(
            opening.contains("references/pre-flight-gate.md"),
            "{dir}: the first section does not route to references/pre-flight-gate.md"
        );
        assert!(
            opening.contains("No flag skips it"),
            "{dir}: the first section does not state that the pre-flight is unconditional"
        );
        // The plan gate is read after the pre-flight, at the point the skill
        // names, so it is named after the pre-flight gate.
        let rest = body[first..].join("\n");
        let pre_flight = rest
            .find("references/pre-flight-gate.md")
            .unwrap_or_default();
        let plan = rest
            .find("references/plan-gate.md")
            .unwrap_or_else(|| panic!("{dir}: the body never names references/plan-gate.md"));
        assert!(
            pre_flight < plan,
            "{dir}: the plan gate is named before the pre-flight gate"
        );
    }
}

/// VERIFIES distribution:a-skill-obeys-the-portable-format
/// VERIFIES skill-format:a-manual-stays-within-12000-characters
#[test]
fn every_manual_stays_within_12000_characters() {
    for (dir, text) in skill_dirs() {
        let count = body_of(&text).chars().count();
        assert!(
            count <= 12_000,
            "{dir}: the SKILL.md body holds {count} characters, the cap is 12,000 (skill-format:a-manual-stays-within-12000-characters)"
        );
    }
}

/// The text of a manual after its frontmatter, every character kept, so the
/// count includes the final newline.
fn body_of(text: &str) -> &str {
    text.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map_or(text, |(_, body)| body)
}

/// The text of one `## ` section of a manual, up to the next one.
fn section_of<'a>(manual: &'a str, heading: &str) -> Option<&'a str> {
    let start = manual.find(&format!("\n## {heading}\n"))? + 1;
    let rest = &manual[start..];
    Some(rest.find("\n## ").map_or(rest, |end| &rest[..end]))
}

/// Whether a reference file opens with a list naming each of its sections.
fn opens_with_its_sections(text: &str) -> bool {
    let headings: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .collect();
    let head: Vec<&str> = text
        .lines()
        .take_while(|line| !line.starts_with("## "))
        .collect();
    headings.iter().all(|heading| {
        head.iter()
            .any(|line| line.starts_with("- ") && line.contains(heading))
    })
}

/// VERIFIES distribution:a-skill-obeys-the-portable-format
/// VERIFIES skill-format:a-reference-stays-within-32000-characters
#[test]
fn every_reference_file_stays_within_32000_characters() {
    for (dir, files) in skill_packages() {
        for (path, text) in files.iter().filter(|(path, _)| path != "SKILL.md") {
            let count = text.chars().count();
            let rule = "skill-format:a-reference-stays-within-32000-characters";
            assert!(
                count <= 32_000,
                "{dir}/{path}: {count} characters, the cap is 32,000 ({rule})"
            );
            assert!(
                count <= 8_000 || opens_with_its_sections(text),
                "{dir}/{path}: {count} characters and no opening list of its sections ({rule})"
            );
        }
    }
}

#[test]
fn a_section_list_names_every_heading() {
    assert!(opens_with_its_sections(
        "# T\n\n- One\n- Two\n\n## One\n\n## Two\n"
    ));
    assert!(!opens_with_its_sections("# T\n\nProse.\n\n## One\n"));
}

/// VERIFIES skill-format:the-manual-links-every-reference-directly
#[test]
fn no_reference_file_links_another() {
    for (dir, files) in skill_packages() {
        let references: Vec<&String> = files
            .iter()
            .map(|(path, _)| path)
            .filter(|path| *path != "SKILL.md")
            .collect();
        for (path, text) in files.iter().filter(|(path, _)| path != "SKILL.md") {
            for other in references.iter().filter(|other| **other != path) {
                assert!(
                    !text.contains(other.as_str()),
                    "{dir}/{path} names {other}; only SKILL.md links a reference (skill-format:the-manual-links-every-reference-directly)"
                );
            }
        }
    }
}

/// VERIFIES distribution:a-skill-plans-before-it-acts
/// VERIFIES skill-format:a-reference-link-carries-its-condition
///
/// Every own reference file is read by a line that opens with `If ` and
/// reads it by name. The two shared gates are named where a run meets
/// them: the pre-flight gate opens the pre-flight, and the plan gate is
/// read in the gate section, each by a sentence that says when.
#[test]
fn every_reference_link_carries_its_condition() {
    let shared: Vec<String> = spec_driven_docs::embedded::shared_artifacts()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    for (dir, files) in skill_packages() {
        let manual = &files
            .iter()
            .find(|(path, _)| path == "SKILL.md")
            .unwrap_or_else(|| panic!("{dir}: no SKILL.md"))
            .1;
        for (path, _) in files.iter().filter(|(path, _)| path != "SKILL.md") {
            let named = format!("`{path}`");
            let gate = shared
                .iter()
                .find(|artifact| *path == format!("references/{artifact}"));
            if let Some(artifact) = gate {
                let (section, opening) = if artifact == "pre-flight-gate.md" {
                    ("Pre-flight", "Before ")
                } else {
                    ("Gate", "After ")
                };
                let body = section_of(manual, section)
                    .unwrap_or_else(|| panic!("{dir}: no '## {section}' section"));
                let linked = body.lines().any(|line| {
                    let line = line.trim_start().trim_start_matches(|c: char| {
                        c.is_ascii_digit() || matches!(c, '.' | '-' | ' ')
                    });
                    line.starts_with(opening) && line.contains(&named)
                });
                assert!(
                    linked,
                    "{dir}: '## {section}' does not name {path} with its condition (skill-format:a-reference-link-carries-its-condition)"
                );
                continue;
            }
            let linked = manual.lines().any(|line| {
                let line = line.trim_start();
                let line = line.strip_prefix("- ").unwrap_or(line);
                line.starts_with("If ") && line.contains(&format!(", read {named}"))
            });
            assert!(
                linked,
                "{dir}: no line reads {path} as 'If <condition>, read {named}' (skill-format:a-reference-link-carries-its-condition)"
            );
        }
    }
}

/// The sections every manual carries, in the order a run takes them.
const STAGE_ORDER: &[&str] = &[
    "## Pre-flight",
    "## General rules",
    "## Gate",
    "## Tasks",
    "## Post-flight",
];

/// VERIFIES distribution:a-skill-plans-before-it-acts
/// VERIFIES skill-format:the-manual-follows-the-stage-order
#[test]
fn every_manual_follows_the_stage_order() {
    for (dir, text) in skill_dirs() {
        let (_, body) = split_frontmatter(&text);
        let sections: Vec<&str> = body
            .iter()
            .copied()
            .filter(|line| line.starts_with("## "))
            .collect();
        assert_eq!(
            sections, STAGE_ORDER,
            "{dir}: the sections do not follow the stage order (skill-format:the-manual-follows-the-stage-order)"
        );
        let opening = body
            .iter()
            .take_while(|line| !line.starts_with("## "))
            .any(|line| !line.is_empty() && !line.starts_with("# "));
        assert!(opening, "{dir}: no opening paragraph above the pre-flight");
    }
}

/// The gate table names a task only where its file exists, so the gate can
/// never pick a task the agent has no procedure for.
#[test]
fn the_setup_gate_names_only_tasks_whose_file_exists() {
    let text = setup_file("SKILL.md");
    let (_, body) = split_frontmatter(&text);
    let gate = section(&body, "## Gate");
    let mut named = std::collections::BTreeSet::new();
    for row in gate.iter().filter(|line| line.starts_with("| `")) {
        for cell in row.split('|').skip(2) {
            for (index, token) in cell.split('`').enumerate() {
                if index % 2 == 1 {
                    named.insert(token.to_string());
                }
            }
        }
    }
    named.insert("provision".to_string());
    assert!(named.contains("land") && named.contains("tune-gates"));
    for task in named {
        let reference = format!("references/{task}.md");
        assert!(
            canon().join("skills/sdd-setup").join(&reference).is_file(),
            "the gate names {task}, and the package carries no {reference}"
        );
        assert!(
            text.contains(&format!("`{reference}`")),
            "SKILL.md never links {reference}"
        );
    }
}

/// VERIFIES distribution:a-skill-plans-before-it-acts
/// VERIFIES distribution:a-skill-checks-its-host-before-it-plans
///
/// The shared artifacts are files, carried by the payload and installed
/// into every package, so correcting one corrects every skill under every
/// agent root. Each has its own duty and the payload carries both.
#[test]
fn the_payload_carries_both_shared_gates() {
    let plan = read("skill-shared/plan-gate.md");
    for phase in ["## 1. Plan", "## 2. Validate", "## 3. Execute"] {
        assert!(plan.contains(phase), "the plan gate lost {phase}");
    }
    assert!(
        plan.contains("--no-plan"),
        "the plan gate does not state the --no-plan rule"
    );
    assert!(
        plan.contains("opens after the pre-flight gate has run"),
        "the plan gate does not take the pre-flight's findings as inputs"
    );

    let pre_flight = read("skill-shared/pre-flight-gate.md");
    assert!(
        pre_flight.contains("sdd doctor"),
        "the pre-flight gate does not run the probe catalog"
    );
    // Read from the catalog's own declaration, not listed here: a skill
    // probe added without a line in the pre-flight gate is a probe no agent
    // following it ever reads.
    for id in spec_driven_docs::probes::SKILL_PROBES {
        assert!(
            pre_flight.contains(id),
            "the pre-flight gate does not read the {id} probe"
        );
    }
    // The pre-flight runs whatever the request carries; only the plan gate
    // has a flag. A pre-flight that could be waived is one no skill can
    // rely on having run.
    assert!(
        pre_flight.contains("No flag skips it"),
        "the pre-flight gate does not state that it is unconditional"
    );
    // Each skill names when its plan begins, so the pre-flight hands control
    // back rather than sending the agent on to the plan gate.
    assert!(
        !pre_flight.contains("plan-gate.md"),
        "the pre-flight gate sends the agent to the plan gate; the skill names that point"
    );
    assert!(
        pre_flight.contains("The skill decides what a missing binary means"),
        "the pre-flight gate judges a missing binary instead of reporting it"
    );
}

/// SATISFIES distribution:a-landing-classifies-its-target-first
#[test]
fn the_pre_flight_gate_invokes_no_planner_or_skill() {
    let gate = read("skill-shared/pre-flight-gate.md");
    for named in ["sdd assess", "sdd stage", "migration skill"] {
        assert!(
            !gate.contains(named),
            "the pre-flight gate names '{named}'; it hands its findings back and routes nothing"
        );
    }
}

/// SATISFIES staging:a-stage-writes-only-the-stage
#[test]
fn the_setup_skill_stages_before_it_compares() {
    let landing = setup_file("references/landing.md");
    assert!(
        landing.contains("sdd stage --target . --json"),
        "the landing pipeline does not stage the candidate"
    );
    assert!(
        landing.contains("The stage writes nothing into the target"),
        "the landing pipeline does not say that staging leaves the target alone"
    );
    assert!(
        landing.find("## 1. Stage") < landing.find("## 2. Compare"),
        "the landing pipeline compares before it stages"
    );
    assert!(
        !setup_package_text().contains("sdd assess"),
        "the skill classifies for itself instead of reading the status report"
    );
}

/// VERIFIES staging:the-operator-owns-acquisition
///
/// The task proposes, the operator picks, and the answer lands in the
/// manager file every contributor shares. A host install records nothing.
#[test]
fn the_provision_task_offers_each_method_and_records_the_answer() {
    let provision = setup_file("references/provision.md");
    for method in [
        "Nix flake devshell",
        "mise",
        "asdf",
        "devbox",
        "native host install",
    ] {
        assert!(
            provision.contains(method),
            "the provision task does not offer {method}"
        );
    }
    for recorded in [
        "Ask the operator for the method: which manager the project runs",
        "Point to the Install section of the sdd `README.md`",
        "https://crates.io/crates/spec-driven-docs",
        "No `sdd` verb installs or moves `sdd`",
        "records no host decision",
        "A host answer records nothing",
    ] {
        assert!(
            provision.contains(recorded),
            "the provision task does not state '{recorded}'"
        );
    }
    let package = setup_package_text();
    for absent in ["--to <version>", "--to latest", "sdd payload", "plan-id"] {
        assert!(
            !package.contains(absent),
            "the skill still names {absent}, which no verb offers"
        );
    }
}

/// SATISFIES distribution:a-landing-classifies-its-target-first
#[test]
fn the_setup_skill_routes_each_classification_to_its_chapter() {
    let manual = setup_file("SKILL.md");
    for classification in [
        "setup",
        "migration",
        "needs-decision",
        "upgrade",
        "drift",
        "current",
        "invalid",
    ] {
        assert!(
            manual.contains(&format!("`{classification}`")),
            "the gate does not name the {classification} classification"
        );
    }
    for (file, chapter) in [
        ("references/migrate.md", "sdd docs migration"),
        ("references/upgrade.md", "sdd docs reconcile"),
        ("references/tune-gates.md", "sdd docs gates"),
    ] {
        assert!(
            setup_file(file).contains(chapter),
            "{file} does not route to {chapter}"
        );
    }
}

#[test]
fn the_setup_skill_names_the_five_steps() {
    let landing = setup_file("references/landing.md");
    for step in [
        "## 1. Stage",
        "## 2. Compare",
        "## 3. Prepare",
        "## 4. Land",
        "## 5. Prove",
    ] {
        assert!(
            landing.contains(step),
            "the landing pipeline has no '{step}' section"
        );
    }
}

#[test]
fn the_setup_skill_declares_its_gated_steps() {
    for (file, gated) in [
        ("SKILL.md", "sdd stage clean <path>"),
        ("references/land.md", "ignore entry for the docs scratch"),
        (
            "references/migrate.md",
            "`sdd migrate archive --target . --apply` as a gated step",
        ),
        (
            "references/migrate.md",
            "`sdd migrate close --target . --apply` as a gated step",
        ),
        (
            "references/migrate.md",
            "for each drop the operator approved",
        ),
        (
            "references/migrate.md",
            "Keeping or removing the archive is the operator's step",
        ),
        ("SKILL.md", "warn once"),
        ("references/landing.md", "as a gated step"),
    ] {
        assert!(
            setup_file(file).contains(gated),
            "{file} does not gate '{gated}' for the operator"
        );
    }
}

#[test]
fn the_setup_skill_offers_incremental_only_as_the_plan_does() {
    assert!(
        setup_file("references/migrate.md")
            .contains("Where the operator asks for the incremental scope by name"),
        "the migrate task states a scope rule of its own instead of deferring to the plan"
    );
}

/// A host the provision task serves may have no `sdd` at all, so nothing
/// before the step that gets it may name an `sdd` verb, except under a
/// condition that `sdd` runs.
#[test]
fn the_provision_task_names_no_sdd_verb_before_it_gets_sdd() {
    let text = setup_file("references/provision.md");
    let bootstrap = text
        .find("cargo binstall spec-driven-docs")
        .expect("the provision task names no way to get sdd");
    for line in text[..bootstrap].lines() {
        assert!(
            !line.contains("`sdd ") || line.contains("Where `sdd` runs"),
            "the provision task runs sdd before it gets it: {line}"
        );
    }
}

/// VERIFIES docs-discovery:an-instance-is-routed-to-the-index
#[test]
fn every_skill_routes_to_a_topic_and_restates_no_catalog_entry() {
    use spec_driven_docs::domain::docs_catalog::{CATALOG, Target};

    for (dir, files) in skill_packages() {
        assert!(
            files.iter().any(|(_, text)| text.contains("sdd docs")),
            "{dir}: names no reader verb for the corpus"
        );
        for (path, text) in &files {
            for topic in &CATALOG.topics {
                let copied = matches!(topic.target, Target::Document { .. })
                    && text.contains(&topic.summary);
                assert!(
                    !copied,
                    "{dir}/{path}: copies the catalog summary of '{}'",
                    topic.id
                );
            }
        }
    }
}

#[test]
fn the_payload_carries_two_skills() {
    let names = spec_driven_docs::embedded::skill_names();
    assert_eq!(
        names,
        vec!["sdd-setup", "sdd-write-docs"],
        "the payload carries {names:?}"
    );
}

#[test]
fn every_sdd_invocation_a_skill_cites_names_a_real_subcommand() {
    let subcommands = spec_driven_docs::cli::subcommand_names();
    for (dir, path, text) in skill_packages().into_iter().flat_map(|(dir, files)| {
        files
            .into_iter()
            .map(move |(path, text)| (dir.clone(), path, text))
    }) {
        let mut fenced = false;
        for line in text.lines() {
            if line.starts_with("```") {
                fenced = !fenced;
                continue;
            }
            for (index, _) in line.match_indices("sdd ") {
                // Only a command position counts: a fenced line opening
                // with it, or a code span opening with it.
                let opens_fenced_line = fenced && index == 0;
                let opens_code_span = index > 0 && line.as_bytes()[index - 1] == b'`';
                if !opens_fenced_line && !opens_code_span {
                    continue;
                }
                let word: String = line[index + 4..]
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || *c == '-')
                    .collect();
                // A global flag such as `--version` names no subcommand.
                if word.is_empty() || word.starts_with('-') {
                    continue;
                }
                assert!(
                    subcommands.contains(&word),
                    "{dir}/{path}: cites unknown subcommand 'sdd {word}' in: {line}"
                );
            }
        }
    }
}

/// The install manages the `AGENTS.md` documentation block now, so the skill
/// defers to `sdd init` rather than hand-copying a section that would drift.
#[test]
fn the_sdd_setup_skill_defers_the_agents_block_to_the_installer() {
    let skill = read("skills/sdd-setup/SKILL.md");
    assert!(
        skill.contains("`sdd init` manages this"),
        "skills/sdd-setup/SKILL.md no longer defers the AGENTS block to the installer"
    );
    assert!(
        skill.contains("`sdd method writing-style`"),
        "the skill does not name the writing-style command the block installs"
    );
}

/// The embedded payload roots, read from the one declaration the binary and
/// `build.rs` also read. The license files carry no method content and are
/// embedded individually rather than as a root, so they are not scanned.
use spec_driven_docs::payload_roots::PAYLOAD_ROOTS;

/// Projects, products, and organizations outside this one that the payload
/// must not name.
///
/// This list is a denylist rather than a judgement: it holds the specific
/// names a reader of this repository alone could not resolve. The forges,
/// agents, and reference works the method genuinely documents — GitHub,
/// Claude, Bugzilla, Diátaxis — are integrations this framework describes,
/// and naming them is what makes the chapter useful. What may not appear is
/// a sibling project of this author's, because a reader who lacks it meets
/// a reference they cannot follow.
const FOREIGN_PROJECTS: &[&str] = &["release-kit", "release_kit", "exobrain", "gubasso"];

fn walk_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            walk_files(&path, files);
        } else {
            files.push(path);
        }
    }
}

/// Every file under every declared payload root, with its repository-relative
/// path, ready to be scanned line by line.
fn payload_files() -> Vec<(String, String)> {
    let mut paths = Vec::new();
    for root in PAYLOAD_ROOTS {
        let path = canon().join(root);
        assert!(path.exists(), "{root} is not on disk; the payload moved");
        if path.is_dir() {
            walk_files(&path, &mut paths);
        } else {
            paths.push(path);
        }
    }
    assert!(!paths.is_empty(), "the payload scan matched no file");
    paths
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            let relative = path.strip_prefix(canon()).unwrap().display().to_string();
            Some((relative, text))
        })
        .collect()
}

/// VERIFIES distribution:the-payload-names-no-other-project
#[test]
fn the_embedded_payload_names_no_other_project() {
    // This project's own home is not another project. The owner's account
    // name is part of that URL, and the payload carries the URL wherever it
    // has to identify the canon it came from.
    let own = spec_driven_docs::domain::manifest::CANON_SOURCE.to_lowercase();
    for (relative, text) in payload_files() {
        for (index, line) in text.lines().enumerate() {
            let lower = line.to_lowercase().replace(&own, "");
            for project in FOREIGN_PROJECTS {
                assert!(
                    !lower.contains(project),
                    "{relative}:{}: the payload names the outside project '{project}'",
                    index + 1
                );
            }
            // Jira is a documented integration, because the payload carries
            // its comment markup under `reference/tracker-markup/`. The
            // name is legitimate inside that shelf, and elsewhere only on a
            // line that says which shelf it is pointing at.
            assert!(
                !lower.contains("jira")
                    || lower.contains("tracker-markup")
                    || relative.starts_with("reference/tracker-markup/"),
                "{relative}:{}: the payload names Jira outside a tracker-markup reference",
                index + 1
            );
        }
    }
}

/// Terms the tracked tree carries nowhere outside the immutable records and
/// the generated changelog, as word pairs and the separators that join them.
///
/// Spelled as pairs so this file does not carry the terms it forbids: the
/// sweep below reads this file too, and a literal here would fail it.
const ABSENT_PAIRS: &[(&str, &str)] = &[
    ("plan", "zone"),
    ("entry", "document"),
    ("entry", "file"),
    ("planning", "tool"),
];

/// Every spelling of the absent pairs, joined by a space, a hyphen, or an
/// underscore, lowercase.
fn absent_terms() -> Vec<String> {
    ABSENT_PAIRS
        .iter()
        .flat_map(|(head, tail)| [" ", "-", "_"].map(|join| format!("{head}{join}{tail}")))
        .collect()
}

/// Every file the tree carries, with its repository-relative path, that is
/// UTF-8. The walk skips what git ignores here, because the Nix build
/// sandbox this test also runs in has no git to ask.
fn tracked_text_files() -> Vec<(String, String)> {
    walkdir::WalkDir::new(canon())
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            name != ".git" && name != "target" && name != ".direnv" && name != ".docs-scratch"
        })
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| {
            let relative = entry
                .path()
                .strip_prefix(canon())
                .ok()?
                .to_string_lossy()
                .to_string();
            let text = std::fs::read_to_string(entry.path()).ok()?;
            Some((relative, text))
        })
        .collect()
}

/// The files a tool generates in this tree. Each keeps its generator's form,
/// so no check here judges its words, and the fixer hooks of
/// `.pre-commit-config.yaml` skip the same list.
const GENERATED_FILES: &[&str] = &[
    "CHANGELOG.md",
    "SECURITY.md",
    ".github/workflows/pr-title.yml",
    ".github/workflows/release-plz.yml",
    ".github/workflows/release.yml",
    ".release-kit/manifest.json",
    ".spec-driven-docs/manifest.json",
    "Cargo.lock",
    "flake.lock",
];

/// The list above is the one the fixer hooks skip, so the two cannot drift,
/// and the authored files stay judged.
#[test]
fn the_generated_files_are_the_ones_the_fixers_skip() {
    let config = std::fs::read_to_string(canon().join(".pre-commit-config.yaml")).unwrap();
    let line = config
        .lines()
        .find(|line| line.contains("exclude: &generated '"))
        .expect(".pre-commit-config.yaml names the generated files once, as the &generated anchor");
    let pattern = line
        .split_once("&generated '")
        .and_then(|(_, rest)| rest.strip_suffix('\''))
        .expect("the &generated anchor holds one single-quoted pattern");
    let generated = regex::Regex::new(pattern).unwrap();
    for path in GENERATED_FILES {
        assert!(
            generated.is_match(path),
            "{path} is generated and the fixers judge it"
        );
        assert!(
            canon().join(path).is_file(),
            "{path} is listed as generated and is not in the tree"
        );
    }
    for path in [
        "README.md",
        "instance/README.md",
        "_docs/.markdownlint-cli2.jsonc",
    ] {
        assert!(
            !generated.is_match(path),
            "{path} is authored and the fixers skip it"
        );
    }
}

/// The tree states the context entrypoint and nothing older.
///
/// A decision record is the one document class that carries history, so it
/// is the only authored carrier. A generated file carries what its generator
/// writes, and the changelog is generated from the commit history.
#[test]
fn the_tracked_tree_carries_no_retired_entry_term() {
    // The compatibility read of a record written before the removal names
    // the retired field once, and the tests that prove the removal name what
    // they remove. Nothing else may.
    const REMOVAL_CARRIERS: &[&str] = &[
        "src/domain/manifest.rs",
        "tests/cmd_init.rs",
        "tests/cmd_status.rs",
        "tests/cmd_upgrade.rs",
    ];
    let terms = absent_terms();
    let tree = tracked_text_files();

    // An exemption for a file that no longer names a retired term exempts
    // nothing, and the comment above the list then claims something untrue.
    // The list is small and hand-kept, so it states what it still covers.
    for carrier in REMOVAL_CARRIERS {
        let text = tree
            .iter()
            .find(|(relative, _)| relative == carrier)
            .map(|(_, text)| text.to_lowercase());
        let Some(text) = text else {
            panic!("{carrier} is exempted from the retired terms and is not in the tree");
        };
        assert!(
            terms.iter().any(|term| text.contains(term.as_str())),
            "{carrier} is exempted from the retired terms and carries none"
        );
    }

    for (relative, text) in tree {
        if relative.starts_with("_docs/decisions/")
            || GENERATED_FILES.contains(&relative.as_str())
            || REMOVAL_CARRIERS.contains(&relative.as_str())
        {
            continue;
        }
        for (index, line) in text.lines().enumerate() {
            let lower = line.to_lowercase();
            for term in &terms {
                assert!(
                    !lower.contains(term.as_str()),
                    "{relative}:{}: the tree carries '{term}'",
                    index + 1
                );
            }
        }
    }
}

/// The agent-context chapter frames retrieval around a session and its
/// working subject, and lets a subject touch more than one domain.
#[test]
fn the_agent_context_chapter_owns_the_context_entrypoint() {
    let chapter = read("method/agent-context.md");
    let lower = chapter.to_lowercase();
    assert!(
        !lower.contains("unit of work"),
        "method/agent-context.md names another tool's structure"
    );
    assert!(
        lower.contains("one context entrypoint for each domain"),
        "method/agent-context.md stopped stating the per-domain cardinality"
    );
    assert!(
        chapter.contains("./specs.md#the-reference-runs-one-way"),
        "method/agent-context.md stopped linking the owner of the decision-record prohibition"
    );
    let normative = chapter
        .lines()
        .filter(|line| line.contains("MUST NOT") && line.contains("name a decision record"))
        .count();
    assert_eq!(
        normative, 0,
        "method/agent-context.md restates the prohibition the specs chapter owns"
    );
    let specs = read("method/specs.md");
    let owner = specs
        .lines()
        .filter(|line| line.contains("MUST NOT link or name a decision record"))
        .count();
    assert_eq!(
        owner, 1,
        "method/specs.md states the decision-record prohibition {owner} times"
    );
    let format = read("method/format.md");
    assert!(
        format.contains("The other is not a count"),
        "method/format.md declares more than one ungated budget"
    );
}

/// The canon's own build drivers. The installer wires neither into an
/// adopting project: `sdd`, `pre-commit`, and plain shell are what an
/// instance actually has.
const CANON_ONLY_COMMANDS: &[&str] = &["cargo", "just"];

/// The canon-only driver a shell command names, if any.
///
/// Whole words, not substrings, and not command position: deciding which
/// token a shell would execute needs a shell parser, and this rejects the
/// word wherever it appears instead. That over-rejects — `rg -q cargo x`
/// names no invocation — and the trade is deliberate: rewording a
/// verification line is cheap and visible, while a canon command reaching
/// every adopter is neither. `/` separates, so `/usr/bin/cargo` is caught;
/// `-` and `_` do not, so `cargo-audit` and `just-in-time` are words of
/// their own.
fn names_a_canon_command(command: &str) -> Option<&'static str> {
    let is_word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    command
        .split(|c: char| !is_word(c))
        .find_map(|token| CANON_ONLY_COMMANDS.iter().copied().find(|d| *d == token))
}

/// A `Verify:` value that is a shell command, or `None` for a named human
/// procedure, which carries no command and is held by the unenforced table.
fn verification_command(verification: &str) -> Option<&str> {
    verification
        .starts_with('`')
        .then(|| verification.trim_matches('`'))
}

#[test]
fn a_canon_command_is_recognized_by_token() {
    assert_eq!(names_a_canon_command("cargo nextest run"), Some("cargo"));
    assert_eq!(names_a_canon_command("just"), Some("just"));
    assert_eq!(names_a_canon_command("  just   check  "), Some("just"));
    assert_eq!(names_a_canon_command("sh -c 'cargo build'"), Some("cargo"));
    // A path-qualified invocation is still the command.
    assert_eq!(names_a_canon_command("/usr/bin/cargo check"), Some("cargo"));
    // Deliberate over-rejection: the word is rejected wherever it appears,
    // because command position needs a shell parser.
    assert_eq!(
        names_a_canon_command("rg -q cargo README.md"),
        Some("cargo")
    );
    // The word only as part of a longer token is not the word.
    assert_eq!(names_a_canon_command("rg cargo-audit ."), None);
    assert_eq!(names_a_canon_command("pre-commit run adr-word-cap"), None);
    assert_eq!(names_a_canon_command("just-in-time"), None);
    assert_eq!(names_a_canon_command("sdd verify --target ."), None);
}

#[test]
fn a_human_procedure_carries_no_command() {
    assert_eq!(
        verification_command("reviewer confirms just the diff"),
        None
    );
    assert_eq!(verification_command("`true`"), Some("true"));
    assert_eq!(verification_command("``rg -o 'x' .``"), Some("rg -o 'x' ."));
}

/// VERIFIES distribution:a-seeded-rule-runs-no-canon-command
#[test]
fn a_seeded_rule_runs_no_canon_command() {
    let seeds: Vec<&str> = spec_driven_docs::domain::profile::ProfileId::KnowledgeBase
        .profile()
        .adopted
        .iter()
        .map(|entry| entry.source.as_str())
        .filter(|source| source.contains("/SPEC-"))
        .collect();
    assert!(!seeds.is_empty(), "the profile seeds no spec");
    let mut commands = 0usize;
    for source in seeds {
        let path = canon().join(source);
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("{source} is seeded but not on disk"));
        for (index, line) in text.lines().enumerate() {
            let Some(verification) = line.strip_prefix("Verify: ") else {
                continue;
            };
            let Some(command) = verification_command(verification) else {
                continue;
            };
            commands += 1;
            assert!(
                names_a_canon_command(command).is_none(),
                "{source}:{}: a seeded rule is verified by `{}`, which no instance runs",
                index + 1,
                names_a_canon_command(command).unwrap_or_default()
            );
        }
    }
    assert!(commands > 0, "no seeded rule carries a command to judge");
}

/// One row of the chapter's sources table: what was read, and on what terms.
struct Source {
    repository: String,
    revision: String,
    terms: String,
}

/// Every source `method/writing-style.md` declares, read from its table.
///
/// The chapter is the one owner of what the style draws on, so the notice is
/// judged against whatever that table says today. Naming the sources here
/// instead would be a second list, and a source added to the chapter and
/// forgotten in the notice would pass.
fn declared_sources() -> Vec<Source> {
    let style = read("method/writing-style.md");
    let sources = style
        .split_once("## Sources")
        .expect("the chapter has no sources section")
        .1;
    let rows: Vec<Source> = sources
        .lines()
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| line.starts_with('|'))
        // The header row and the delimiter row carry no source.
        .filter(|line| !line.contains("| ---") && !line.contains("Revision read"))
        .map(|line| {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            assert!(
                cells.len() >= 3,
                "a sources row has too few columns: {line}"
            );
            let repository = cells[0]
                .split_once('(')
                .expect("a sources row names no repository link")
                .1
                .trim_end_matches(')')
                .to_string();
            Source {
                repository,
                revision: cells[1].trim_matches('`').to_string(),
                terms: cells[2].to_string(),
            }
        })
        .collect();
    assert!(!rows.is_empty(), "the sources table declares no source");
    for row in &rows {
        // An empty cell would assert nothing against the notice.
        assert!(
            !row.repository.is_empty() && !row.revision.is_empty() && !row.terms.is_empty(),
            "a sources row leaves a cell empty: {}",
            row.repository
        );
    }
    rows
}

/// VERIFIES release:third-party-notices-travel-with-the-payload
#[test]
fn the_notice_names_the_resolved_revision_and_terms() {
    let notice = read("THIRD_PARTY_NOTICES.md");
    for source in declared_sources() {
        let repository = &source.repository;
        assert!(
            notice.contains(repository),
            "the notice omits the source repository {repository}"
        );
        assert!(
            notice.contains(&source.revision),
            "the notice omits the revision read for {repository}"
        );
        assert!(
            notice.contains(&source.terms),
            "the notice omits the terms of {repository}"
        );
    }
    // The binary carries the notice byte-for-byte.
    assert_eq!(
        spec_driven_docs::embedded::THIRD_PARTY_NOTICES,
        notice,
        "the embedded notice differs from the file"
    );
}

/// VERIFIES release:third-party-notices-travel-with-the-payload
///
/// The crate excludes neither the notice nor the license, so both ship in the
/// packaged crate.
#[test]
fn the_package_carries_the_notice_and_license() {
    let cargo = read("Cargo.toml");
    for kept in ["/THIRD_PARTY_NOTICES.md", "/LICENSE"] {
        assert!(
            !cargo.contains(&format!("\"{kept}\"")),
            "Cargo.toml excludes {kept}, which must travel with the payload"
        );
    }
}

/// The two retired names for the docs scratch, and how each is matched.
///
/// `.draft` was the fixed path. `workshop` was the term. Both are held out
/// here rather than by review, because one reintroduction re-fixes the
/// location this framework just stopped fixing.
///
/// `workshop` is ordinary English, so it is matched as a whole word only.
/// A substring match on a common word blocks prose it was never about, so
/// the whole-word flag exists.
const RETIRED_TERMS: &[(&str, bool)] = &[(".draft", false), ("workshop", true)];

/// Everything this repository authors that the retired-term sweep reads.
///
/// The payload roots plus the two root files that carry the same rule for this
/// repository's own agents.
fn authored_prose() -> Vec<(String, String)> {
    let mut files = payload_files();
    for root_file in ["AGENTS.md", ".gitignore"] {
        files.push((root_file.to_string(), read(root_file)));
    }
    files
}

/// Whether `line` carries `term` as a whole word, case-insensitively.
fn names_whole_word(line: &str, term: &str) -> bool {
    let lower = line.to_lowercase();
    lower.match_indices(term).any(|(at, _)| {
        let before = lower[..at].chars().next_back();
        let after = lower[at + term.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// VERIFIES distribution:a-declared-location-is-named-by-its-variable
///
/// The corpus names each declared location by its variable and nothing else.
#[test]
fn the_authored_corpus_names_no_retired_location_term() {
    for (relative, text) in authored_prose() {
        for (index, line) in text.lines().enumerate() {
            for (term, whole_word) in RETIRED_TERMS {
                let named = if *whole_word {
                    names_whole_word(line, term)
                } else {
                    line.to_lowercase().contains(term)
                };
                assert!(
                    !named,
                    "{relative}:{}: the corpus names '{term}'; the docs scratch is named by SDD_DOCS_SCRATCH",
                    index + 1
                );
            }
        }
    }
}

#[test]
fn a_retired_word_is_matched_as_a_word_rather_than_a_substring() {
    assert!(names_whole_word("run a Workshop with the team", "workshop"));
    assert!(names_whole_word("the workshop.", "workshop"));
    assert!(!names_whole_word("workshopping the idea", "workshop"));
    assert!(!names_whole_word("a preworkshop note", "workshop"));
}

/// VERIFIES distribution:a-declared-location-is-named-by-its-variable
///
/// A concrete candidate path has one home: the paths section of the status
/// report, which proposes a directory only where the target already holds
/// it. Nothing authored spells one, so changing what is offered never means
/// editing a chapter, a spec, a template, or a skill.
#[test]
fn a_concrete_declared_path_appears_in_no_authored_prose() {
    use spec_driven_docs::domain::paths::DOCS_SCRATCH_LEAVES;

    for (relative, text) in authored_prose() {
        for (index, line) in text.lines().enumerate() {
            if !DOCS_SCRATCH_LEAVES.iter().any(|leaf| line.contains(leaf)) {
                continue;
            }
            // `.gitignore` is this repository's own declaration rather than
            // payload prose, so it carries the path it declared.
            assert_eq!(
                relative,
                ".gitignore",
                "{relative}:{}: a concrete docs-scratch path outside this repository's own declaration",
                index + 1
            );
        }
    }
}

/// SATISFIES release:the-payload-record-describes-its-tree
///
/// This repository dogfoods the declared location it delivers. Without this,
/// a later regeneration could leave the ignore entry naming a scratch the
/// record no longer declares.
#[test]
fn the_canon_declares_its_own_docs_scratch() {
    let manifest = recorded_manifest();
    let scratch = manifest["docs_scratch"]
        .as_str()
        .expect("this repository declares no docs scratch");
    assert!(
        read(".gitignore")
            .lines()
            .any(|line| line.trim_end_matches('/') == scratch.trim_end_matches('/')),
        ".gitignore does not carry the docs scratch the record declares: {scratch}"
    );
}

/// Every path the status report carries, spelled as a skill would spell it.
///
/// Derived from the report rather than listed here, so a field added to
/// `Paths` joins the invariant without an edit to this file.
fn reported_paths() -> std::collections::BTreeSet<String> {
    use spec_driven_docs::domain::paths::{Paths, UserEnv, candidates, proposals};

    let env = UserEnv {
        home: Some(camino::Utf8PathBuf::from("~")),
        ..UserEnv::default()
    };
    let report = Paths {
        user: env.user_paths(),
        active: None,
        candidates: candidates(),
        // Every proposal leaf is held, so every path the report can ever
        // carry is in the set a skill must not spell.
        proposals: proposals(&env, |_| true),
    };
    let value = serde_json::to_value(&report).unwrap();
    let mut found = std::collections::BTreeSet::new();
    collect_paths(&value, &mut found);

    let mut spellings = std::collections::BTreeSet::new();
    for path in found {
        // A documentation root is a bare word, and the prose needs the
        // word. What it may not spell is the directory, which carries its
        // separator.
        if path.contains('/') || path.contains('.') {
            spellings.insert(path.clone());
        } else {
            spellings.insert(format!("{path}/"));
            continue;
        }
        // A user-scope path is written either way, so both are held.
        if let Some(relative) = path.strip_prefix("~/") {
            spellings.insert(relative.to_string());
        }
    }
    spellings
}

fn collect_paths(value: &serde_json::Value, out: &mut std::collections::BTreeSet<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                if key == "path"
                    && let Some(text) = child.as_str()
                {
                    out.insert(text.to_string());
                }
                collect_paths(child, out);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_paths(item, out);
            }
        }
        _ => {}
    }
}

/// Every authored skill file, the reference files included, and every shared
/// file.
fn skill_prose() -> Vec<(String, String)> {
    let mut files = Vec::new();
    for entry in walkdir::WalkDir::new(canon().join("skills")) {
        let entry = entry.unwrap();
        if entry.file_type().is_file() {
            let relative = entry.path().strip_prefix(canon()).unwrap();
            let relative = relative.to_str().unwrap().to_string();
            let text = read(&relative);
            files.push((relative, text));
        }
    }
    for entry in std::fs::read_dir(canon().join("skill-shared")).unwrap() {
        let name = entry.unwrap().file_name().to_str().unwrap().to_string();
        let relative = format!("skill-shared/{name}");
        let text = read(&relative);
        files.push((relative, text));
    }
    files
}

/// Drop every fenced block the report itself produces.
///
/// A JSON example is the report's own output, so the paths in it are quoted
/// rather than restated.
fn without_json_examples(text: &str) -> String {
    let mut kept = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("```") {
            if inside {
                inside = false;
                continue;
            }
            inside = line.trim_start_matches('`').trim() == "json";
            if inside {
                continue;
            }
        }
        if !inside {
            kept.push(line);
        }
    }
    kept.join("\n")
}

/// VERIFIES distribution:a-declared-location-is-named-by-its-variable
///
/// The moved text is the binary's own output, which a skill quotes byte for
/// byte, so its spelling is the report's and not a restatement.
#[test]
fn no_skill_spells_a_path_the_binary_reports() {
    use spec_driven_docs::landing::guidance::MOVED;
    let spellings = reported_paths();
    for (relative, text) in skill_prose() {
        let scanned = without_json_examples(&text).replace(MOVED, "");
        for spelling in &spellings {
            assert!(
                !scanned.contains(spelling.as_str()),
                "{relative} spells {spelling}; read it from the paths section of 'sdd status --json' instead"
            );
        }
    }
}

/// Every control path `domain::paths` declares, as a literal.
fn declared_control_paths() -> std::collections::BTreeSet<String> {
    let text = read("src/domain/paths.rs");
    let mut found = std::collections::BTreeSet::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("pub const ") else {
            continue;
        };
        let Some((_, value)) = rest.split_once("= \"") else {
            continue;
        };
        let Some((value, _)) = value.split_once('"') else {
            continue;
        };
        // A bare word is a directory name the rest of the tree composes
        // with, not a path a second module could redeclare.
        if value.contains('/') || value.contains('.') {
            found.insert(value.to_string());
        }
    }
    assert!(
        found.contains(".spec-driven-docs/manifest.json"),
        "the declaration scan found no control paths; its parse is stale"
    );
    found
}

/// Every production Rust file, with its test module cut off.
fn production_rust() -> Vec<(String, String)> {
    let mut files = Vec::new();
    for entry in walkdir::WalkDir::new(canon().join("src"))
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() || entry.path().extension() != Some("rs".as_ref()) {
            continue;
        }
        let relative = entry
            .path()
            .strip_prefix(canon())
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let text = std::fs::read_to_string(entry.path()).unwrap();
        let production = text
            .split_once("#[cfg(test)]")
            .map_or_else(|| text.clone(), |(before, _)| before.to_string());
        files.push((relative, production));
    }
    files
}

#[test]
fn every_control_path_constant_has_one_declaration() {
    let declared = declared_control_paths();
    for (relative, text) in production_rust() {
        // The projection declares where a release lands each payload file,
        // which is versioned data rather than a control path. The bundle
        // phase moves it out of Rust and into the release's own
        // declaration; until then it is the one file that carries a
        // destination literal.
        if relative == "src/domain/paths.rs" || relative == "src/domain/profile.rs" {
            continue;
        }
        for path in &declared {
            let literal = format!("\"{path}\"");
            assert!(
                !text.contains(&literal),
                "{relative} declares {path} a second time; read it from domain::paths"
            );
        }
    }
}

/// VERIFIES distribution:a-skill-package-is-self-contained
///
/// A skill names a supporting file the way the package lands it, relative to
/// the skill's own root. A shared artifact renamed without its references
/// fails here rather than at the first agent that cannot open a gate.
#[test]
fn every_skill_names_its_gates_relative_to_its_own_root() {
    use spec_driven_docs::domain::paths::{SKILL_FILE, SKILL_REFERENCES_DIR};

    for (dir, text) in skill_dirs() {
        let package = spec_driven_docs::embedded::skill_package(&dir)
            .unwrap_or_else(|error| panic!("{error}"));
        let references: Vec<String> = package
            .iter()
            .map(|(path, _)| path.clone())
            .filter(|path| path != SKILL_FILE)
            .collect();
        assert!(
            !references.is_empty(),
            "{dir}: the package carries no references"
        );
        // No file of the package reaches past the package: not through a
        // parent, not into an authored root, and not to a reference the
        // package lacks. A landed copy that a skill quotes from the binary's
        // own output is no reference.
        for (path, bytes) in &package {
            let text = std::str::from_utf8(bytes)
                .unwrap()
                .replace(spec_driven_docs::landing::guidance::MOVED, "");
            for outside in ["../", "skill-shared/", "skills/"] {
                assert!(!text.contains(outside), "{dir}/{path} names {outside}");
            }
            for (at, _) in text.match_indices(&format!("{SKILL_REFERENCES_DIR}/")) {
                let named: String = text[at..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || "-_./".contains(*c))
                    .collect();
                let named = named.trim_end_matches('.');
                assert!(
                    named == format!("{SKILL_REFERENCES_DIR}/")
                        || references.iter().any(|held| held == named),
                    "{dir}/{path} names {named}, which the package lacks"
                );
            }
        }
        for (relative, _) in &package {
            assert!(
                relative == SKILL_FILE || relative.starts_with(&format!("{SKILL_REFERENCES_DIR}/")),
                "{dir}: {relative} is neither the manual nor a reference"
            );
        }
        for reference in &references {
            assert!(
                text.contains(reference.as_str()),
                "{dir}: does not name {reference}, which its package carries"
            );
        }
    }
}

/// The declaration is a snapshot: it replaced constants a compiler held to
/// their shape, so a test holds it to its shape instead. A row added or
/// dropped fails here and is reviewed as the projection change it is.
#[test]
fn the_declaration_is_the_projection_this_release_lands() {
    use spec_driven_docs::domain::profile::{DECLARATION, DocsRoot, ProfileId};

    assert_eq!(
        DECLARATION.docs_root(ProfileId::Codebase),
        Some(DocsRoot::Docs)
    );
    assert_eq!(
        DECLARATION.docs_root(ProfileId::KnowledgeBase),
        Some(DocsRoot::UnderscoreDocs)
    );
    assert_eq!(DECLARATION.managed.len(), 1, "the managed set moved");
    assert_eq!(DECLARATION.adopted.len(), 22, "the adopted set moved");
    assert_eq!(DECLARATION.sentinels.len(), 2);
    for entry in &DECLARATION.sentinels {
        assert!(
            DECLARATION
                .adopted
                .iter()
                .any(|adopted| adopted.source == entry.source),
            "the sentinel {} is owned by no adopted projection",
            entry.rule
        );
    }
}

/// VERIFIES distribution:the-payload-roots-are-declared-once
///
/// The build script takes the roots from the declaration and spells none of
/// its own. This suite imports the same constant, and a unit test holds the
/// embedded statics to it.
#[test]
fn the_build_script_reads_the_declared_roots() {
    let build = read("build.rs");
    for line in [
        "include!(\"src/payload_roots.rs\");",
        "for dir in PAYLOAD_ROOTS.iter()",
    ] {
        assert!(
            build
                .lines()
                .any(|held| held.trim_start().starts_with(line)),
            "build.rs lost '{line}'"
        );
    }
    for root in PAYLOAD_ROOTS {
        assert!(
            !build.contains(&format!("\"{root}\"")),
            "build.rs spells {root}, which src/payload_roots.rs declares"
        );
    }
}

/// VERIFIES distribution:instances-operate-offline
///
/// No production file opens a socket, and one adapter alone asks `git` for
/// a remote. What a dependency does is a review question.
#[test]
fn only_the_tracking_adapter_reaches_a_network() {
    for (relative, text) in production_rust() {
        for socket in ["std::net", "TcpStream", "UdpSocket", "ToSocketAddrs"] {
            assert!(!text.contains(socket), "{relative} names {socket}");
        }
        assert!(
            relative == "src/adapters/git.rs" || !text.contains("\"ls-remote\""),
            "{relative} asks a remote"
        );
    }
}

#[test]
fn every_projected_source_lies_under_a_payload_root() {
    use spec_driven_docs::domain::profile::DECLARATION;

    for entry in DECLARATION.managed.iter().chain(&DECLARATION.adopted) {
        assert!(
            PAYLOAD_ROOTS.iter().any(|root| {
                entry.source == *root || entry.source.starts_with(&format!("{root}/"))
            }),
            "{} is projected from outside every declared payload root",
            entry.source
        );
        assert!(
            canon().join(&entry.source).is_file(),
            "{} is projected and not on disk",
            entry.source
        );
    }
}

/// VERIFIES staging:the-operator-owns-acquisition
///
/// A landing verb that took a release as an argument would be answering a
/// question the operator's own project manager already answered.
#[test]
fn no_landing_verb_takes_a_release() {
    const SIGNATURES: &[(&str, &str)] = &[
        ("src/services/installer.rs", "pub fn init("),
        ("src/services/upgrader.rs", "pub fn upgrade("),
        ("src/services/verifier.rs", "pub fn verify("),
        ("src/services/assess.rs", "pub fn assess("),
        ("src/stage.rs", "pub fn create("),
    ];
    for (relative, signature) in SIGNATURES {
        let text = read(relative);
        let start = text
            .find(signature)
            .unwrap_or_else(|| panic!("{relative} no longer declares {signature}"));
        let end = text[start..]
            .find(") ->")
            .unwrap_or_else(|| panic!("{relative}: {signature} has no return type"));
        let head = &text[start..start + end];
        assert!(
            !head.contains("ReleaseBundle"),
            "{relative}: {signature} still takes a release bundle"
        );
    }
}

/// VERIFIES staging:the-operator-owns-acquisition
///
/// One function owns every byte a landing writes, and it reads this
/// binary's own sources. A service that rendered bytes of its own would be
/// a second answer to the one question the candidate exists to answer.
#[test]
fn only_the_candidate_renders_the_bytes_a_landing_writes() {
    const LANDING: &[&str] = &[
        "src/services/installer.rs",
        "src/services/upgrader.rs",
        "src/landing/apply.rs",
    ];
    for relative in LANDING {
        let text = read(relative);
        let production = text
            .split_once("#[cfg(test)]")
            .map_or_else(|| text.clone(), |(before, _)| before.to_string());
        assert!(
            !production.contains("crate::embedded::asset("),
            "{relative} reads the payload itself rather than through the candidate"
        );
    }
    assert!(
        read("src/candidate.rs").contains("crate::embedded::asset("),
        "the candidate no longer reads this binary's own sources"
    );
}

/// The registry example the lifecycle chapter shows is one a reader can
/// copy: it passes the parser the gate uses and the schema the landing
/// delivers.
#[test]
fn the_lifecycle_tracking_example_passes_the_schema() {
    let chapter = read("method/lifecycle.md");
    let section = chapter
        .split_once("## Perishable facts")
        .expect("the lifecycle chapter has a Perishable facts section")
        .1;
    let fence = section
        .split_once("```yaml\n")
        .and_then(|(_, rest)| rest.split_once("```"))
        .expect("the Perishable facts section carries a YAML fence")
        .0;
    spec_driven_docs::domain::tracking::parse(fence)
        .unwrap_or_else(|error| panic!("the lifecycle example does not parse: {error}"));

    let scratch = tempfile::tempdir().unwrap();
    let instance = scratch.path().join("tracking.yaml");
    std::fs::write(&instance, fence).unwrap();
    let output = std::process::Command::new("check-jsonschema")
        .arg("--schemafile")
        .arg(canon().join("_docs/specs/SPEC-tracking/tracking.schema.json"))
        .arg(&instance)
        .output()
        .unwrap_or_else(|error| {
            panic!("check-jsonschema did not run: {error}; it comes from the devshell")
        });
    assert!(
        output.status.success(),
        "the lifecycle example fails the schema:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The documentation root is substituted in one place, so a second
/// substitution cannot render a seed one way and a wiring pattern another.
#[test]
fn only_the_profile_module_substitutes_the_documentation_root() {
    for (relative, text) in production_rust() {
        if relative == "src/domain/profile.rs" {
            continue;
        }
        for needle in ["replace(\"{docs_root}\"", "replace(DOCS_ROOT_PLACEHOLDER"] {
            assert!(
                !text.contains(needle),
                "{relative} substitutes the documentation root itself; call render_root"
            );
        }
    }
}

/// A placeholder in payload content is rendered only where a landing
/// renders it: an adopted seed, the `AGENTS.md` snippet, and the
/// declaration's destination templates. Anywhere else it would reach an
/// instance, or a reader of `sdd docs`, as a literal brace.
///
/// SATISFIES staging:a-seed-lands-rendered-for-its-root
#[test]
fn the_root_placeholder_appears_only_where_a_landing_renders_it() {
    use spec_driven_docs::domain::profile::{DECLARATION, DOCS_ROOT_PLACEHOLDER};

    let seeds: Vec<&str> = DECLARATION
        .adopted
        .iter()
        .map(|entry| entry.source.as_str())
        .collect();
    for (relative, text) in payload_files() {
        if !text.contains(DOCS_ROOT_PLACEHOLDER) {
            continue;
        }
        assert!(
            seeds.contains(&relative.as_str())
                || relative.starts_with("instance/snippets/")
                || relative == "instance/projection.toml",
            "{relative} carries {DOCS_ROOT_PLACEHOLDER}, and no landing renders it"
        );
    }
}

/// Paths a seeded spec may name under a profile root because they are not
/// an assumption about the instance's root.
///
/// `docs/STYLE.md` is the location of a project's own style guide in a
/// scenario, not the resolved documentation root. A new exemption is a
/// decision, so the list names each path rather than a pattern.
const ROOT_NAMING_EXEMPTIONS: &[(&str, &str)] =
    &[("_docs/specs/SPEC-writing-policy.md", "docs/STYLE.md")];

/// Whether `line` names `root` as a path token rather than as the tail of
/// a longer name, such as the `docs/` inside `.spec-driven-docs/`.
fn names_root_token(line: &str, root: &str) -> Vec<usize> {
    line.match_indices(root)
        .filter(|(at, _)| {
            line[..*at].chars().next_back().is_none_or(|before| {
                !(before.is_ascii_alphanumeric() || matches!(before, '-' | '_' | '.' | '/'))
            })
        })
        .map(|(at, _)| at)
        .collect()
}

#[test]
fn a_root_token_is_matched_on_path_boundaries() {
    assert_eq!(names_root_token("see `docs/specs/`", "docs/"), vec![5]);
    assert!(names_root_token("see `_docs/specs/`", "docs/").is_empty());
    assert!(names_root_token(".spec-driven-docs/config.yaml", "docs/").is_empty());
    assert_eq!(names_root_token("_docs/specs/", "_docs/"), vec![0]);
}

/// A seeded spec lands in either profile, so a sentence that names one
/// profile's root as the reader's root is wrong in the other.
///
/// SATISFIES staging:a-seed-lands-rendered-for-its-root
#[test]
fn no_seeded_spec_names_a_profile_root_as_the_readers_root() {
    use spec_driven_docs::domain::profile::DECLARATION;

    for entry in &DECLARATION.adopted {
        let source = entry.source.as_str();
        if !(source.starts_with("_docs/specs/SPEC-") && source.ends_with(".md")) {
            continue;
        }
        for (number, line) in read(source).lines().enumerate() {
            if line.starts_with("Verify:") {
                continue;
            }
            for root in ["_docs/", "docs/"] {
                for at in names_root_token(line, root) {
                    let exempt = ROOT_NAMING_EXEMPTIONS
                        .iter()
                        .any(|(file, path)| *file == source && line[at..].starts_with(path));
                    assert!(
                        exempt,
                        "{source}:{} names {root} as the reader's root; write <root>/ instead: {line}",
                        number + 1
                    );
                }
            }
        }
    }
}

/// The packaging configuration is what decides this, and it is readable
/// without running anything: a path the manifest excludes is a path the
/// published crate does not carry. `cargo package --list` answers the same
/// question and is consulted where it can, which is a checkout with its
/// git directory. Without one, cargo walks the filesystem instead and
/// skips every hidden entry, so it would report `.markdownlint` missing
/// from a crate that carries it.
#[test]
fn the_published_crate_carries_the_payload() {
    let wanted: Vec<String> = PAYLOAD_ROOTS
        .iter()
        .map(|root| (*root).to_string())
        .collect();

    let manifest = read("Cargo.toml");
    let excluded: Vec<&str> = manifest
        .lines()
        .skip_while(|line| !line.starts_with("exclude = ["))
        .skip(1)
        .take_while(|line| !line.starts_with(']'))
        .map(|line| line.trim().trim_matches(|held| held == '"' || held == ','))
        .collect();
    for root in &wanted {
        let named = format!("/{root}");
        assert!(
            !excluded.contains(&named.as_str()),
            "Cargo.toml excludes {root}, so the published crate would not carry it"
        );
    }

    if !canon().join(".git").exists() {
        return;
    }
    let listed = std::process::Command::new(env!("CARGO"))
        .args(["package", "--list", "--allow-dirty", "--quiet"])
        .current_dir(canon())
        .output()
        .expect("cargo package --list runs");
    assert!(
        listed.status.success(),
        "cargo package --list failed: {}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let files = String::from_utf8_lossy(&listed.stdout);
    for root in &wanted {
        assert!(
            files
                .lines()
                .any(|line| line == root || line.starts_with(&format!("{root}/"))),
            "the published crate carries no {root}"
        );
    }
}

/// SATISFIES distribution:a-landing-classifies-its-target-first
#[test]
fn the_reading_order_and_the_digest_route_to_landing() {
    assert!(
        read("method/README.md").contains("[Landing](./landing.md)"),
        "the reading order does not name the landing chapter"
    );
    assert!(
        read("method/AGENTS.md").contains("`landing.md`"),
        "the method digest routes nothing to the landing chapter"
    );
    assert!(
        read("AGENTS.md").contains("method/landing.md"),
        "the root digest routes nothing to the landing chapter"
    );
}

/// SATISFIES distribution:a-landing-classifies-its-target-first
#[test]
fn the_migration_chapter_sends_an_installed_instance_to_the_landing_chapter() {
    let chapter = read("method/migration.md");
    assert!(
        chapter.contains("[Landing](./landing.md)"),
        "the migration chapter keeps an installed instance to itself"
    );
}

#[test]
fn the_migration_chapter_names_the_two_proved_finding_kinds_the_unjudged_style_candidates_and_the_scope_decision()
 {
    let chapter = read("method/migration.md");
    for phrase in [
        "structural finding",
        "budget finding",
        "style candidate",
        "`migration-scope`",
        "compliant or noncompliant",
    ] {
        assert!(
            chapter.contains(phrase),
            "the migration chapter does not state '{phrase}'"
        );
    }
}

/// SATISFIES staging:production-reads-no-staged-byte
#[test]
fn the_landing_chapter_states_what_a_stage_is_for() {
    let chapter = read("method/landing.md");
    assert!(
        chapter.contains("The stage is for reading"),
        "the landing chapter does not say what a stage is for"
    );
    assert!(
        chapter.contains("renders the candidate again from scratch"),
        "the landing chapter does not say that production re-renders"
    );
}

/// Every glossary row resolves: the owner column names a document that
/// exists, so a term can never point at a chapter nobody wrote.
#[test]
fn every_glossary_term_names_its_owning_chapter() {
    let glossary = read("method/glossary.md");
    let mut rows = 0;
    for line in glossary.lines() {
        let Some(owner) = line.rsplit('|').nth(1) else {
            continue;
        };
        let owner = owner.trim().trim_matches('`');
        if !owner.ends_with(".md") {
            continue;
        }
        let relative = if owner.contains('/') {
            owner.to_string()
        } else {
            format!("method/{owner}")
        };
        assert!(
            canon().join(&relative).exists(),
            "the glossary names {relative}, which does not exist"
        );
        rows += 1;
    }
    assert!(rows > 40, "the glossary rows did not parse: {rows} found");
}

/// VERIFIES docs-discovery:one-catalog-describes-every-served-document
#[test]
fn every_shelf_document_has_exactly_one_catalog_entry() {
    use spec_driven_docs::domain::docs_catalog::CATALOG;
    use spec_driven_docs::services::reader;

    for shelf in [&reader::METHOD, &reader::SPECS, &reader::TEMPLATES] {
        for name in reader::list(shelf) {
            let held: Vec<&str> = CATALOG
                .topics
                .iter()
                .filter(|topic| {
                    matches!(&topic.target,
                        spec_driven_docs::domain::docs_catalog::Target::Document { shelf: id, name: held }
                            if *id == shelf.id && *held == name)
                })
                .map(|topic| topic.id.as_str())
                .collect();
            assert_eq!(
                held.len(),
                1,
                "{}/{name} has {} catalog entries: {held:?}",
                shelf.id.as_str(),
                held.len()
            );
        }
    }
}

/// VERIFIES docs-discovery:one-catalog-describes-every-served-document
#[test]
fn no_catalog_entry_is_orphaned() {
    use spec_driven_docs::domain::docs_catalog::{CATALOG, Target};
    use spec_driven_docs::services::reader;

    for topic in &CATALOG.topics {
        match &topic.target {
            Target::Document { shelf, name } => {
                let held = match shelf {
                    spec_driven_docs::domain::docs_catalog::ShelfId::Method => &reader::METHOD,
                    spec_driven_docs::domain::docs_catalog::ShelfId::Spec => &reader::SPECS,
                    spec_driven_docs::domain::docs_catalog::ShelfId::Template => &reader::TEMPLATES,
                };
                assert!(
                    reader::get(held, name).is_some(),
                    "{} names {}/{name}, which no shelf serves",
                    topic.id,
                    shelf.as_str()
                );
            }
            Target::Command(argv) => {
                let names = spec_driven_docs::cli::subcommand_names();
                assert!(
                    argv.first().is_some_and(|verb| names.contains(verb)),
                    "{} names an argv whose verb the parser does not offer",
                    topic.id
                );
            }
        }
    }
}

/// VERIFIES docs-discovery:an-instance-is-routed-to-the-index
#[test]
fn the_managed_documentation_block_names_the_index_verb_and_stays_within_its_budget() {
    let snippet = read("instance/snippets/AGENTS-docs.md");
    assert_eq!(
        snippet
            .lines()
            .filter(|line| line.contains("sdd docs"))
            .count(),
        1,
        "the managed documentation block names the index verb in one line"
    );
    let lines = snippet.lines().filter(|line| !line.is_empty()).count();
    assert!(
        lines <= 10,
        "the managed documentation block runs {lines} lines against its 10-line budget"
    );
}

/// VERIFIES docs-discovery:an-instance-is-routed-to-the-index
#[test]
fn no_digest_and_no_delivered_block_copies_a_catalog_summary() {
    use spec_driven_docs::domain::docs_catalog::CATALOG;

    for digest in [
        "AGENTS.md",
        "method/AGENTS.md",
        "comparison-docs/AGENTS.md",
        "instance/snippets/AGENTS-docs.md",
        "templates/TEMPLATE-agents-digest.md",
    ] {
        let text = read(digest);
        for topic in &CATALOG.topics {
            assert!(
                !text.contains(&topic.summary),
                "{digest} copies the summary of '{}'; route to the topic instead",
                topic.id
            );
        }
    }
}

/// VERIFIES release:the-binary-builds-for-every-declared-target
///
/// One target is declared, and the ordinary required pull-request job
/// compiles it, so the compiler is the evidence that every declared target
/// builds. What this test holds is the premise that argument rests on: the
/// declaration still names one target and one installer, and the crate root
/// still refuses a build for another operating system.
///
/// A lexical scan used to stand in for the compiler here, looking 20 lines
/// above a `std::os::*` call for a `#[cfg]`. It proved no compilation: a
/// guarded call that would not build still passed, and a correct call whose
/// guard sat 21 lines up still failed. It is gone
/// (ADR-linux-is-the-only-supported-target).
#[test]
fn the_declaration_names_one_target_and_the_crate_refuses_the_rest() {
    let text = std::fs::read_to_string(canon().join("dist-workspace.toml")).unwrap();
    let declaration: toml::Value = toml::from_str(&text).unwrap();
    let dist = declaration
        .get("dist")
        .expect("dist-workspace.toml carries no [dist] table");

    let list = |key: &str| -> Vec<String> {
        dist.get(key)
            .and_then(toml::Value::as_array)
            .unwrap_or_else(|| panic!("dist-workspace.toml declares no {key}"))
            .iter()
            .map(|held| held.as_str().unwrap_or_default().to_string())
            .collect()
    };

    assert_eq!(
        list("targets"),
        vec!["x86_64-unknown-linux-gnu".to_string()],
        "dist-workspace.toml declares a target set other than the one supported target"
    );
    assert_eq!(
        list("installers"),
        vec!["shell".to_string()],
        "dist-workspace.toml declares an installer set other than the one supported installer"
    );

    // Two independent substring searches used to stand here, and both stayed
    // true when the whole refusal was commented out: `//` in front of a line
    // does not remove its text. The attribute and the macro are matched as
    // adjacent live lines instead, which is what `#[cfg]` means — it governs
    // the item that follows it.
    //
    // The line above the attribute is checked too. A form may carry several
    // `cfg` attributes and Rust removes it when any predicate is false, so a
    // `#[cfg(target_os = "linux")]` stacked on top would delete the refusal
    // on every operating system while leaving the pair below it intact.
    let root = std::fs::read_to_string(canon().join("src/lib.rs")).unwrap();
    let live: Vec<&str> = root
        .lines()
        .map(str::trim_start)
        .filter(|line| !line.is_empty())
        .collect();
    let attached = live.windows(2).enumerate().any(|(at, pair)| {
        let stacked = at
            .checked_sub(1)
            .and_then(|above| live.get(above))
            .is_some_and(|above| above.starts_with("#[cfg"));
        pair[0] == r#"#[cfg(not(target_os = "linux"))]"#
            && pair[1].starts_with("compile_error!")
            && !stacked
    });
    assert!(
        attached,
        "src/lib.rs carries no live compile-time refusal for an unsupported \
         operating system: the #[cfg(not(target_os = \"linux\"))] attribute \
         must sit directly on a compile_error! invocation, with no further \
         cfg above it that could remove the item"
    );
}

/// VERIFIES release:the-binary-builds-for-every-declared-target
///
/// The Nix output set is the second half of the support boundary, and the
/// document scan cannot hold it: a reintroduced `eachDefaultSystem` names no
/// triple, and `packages.aarch64-linux.default` spells its system
/// differently from any Rust target. `nix flake check` does not close the
/// gap either, because without `--all-systems` it checks the system it runs
/// on and says nothing about the others the flake exposes.
///
/// So the flake is read here. One system, bound once, named on every output
/// through that one binding, and no mapping over a system set.
///
/// This holds one canonical authored form and nothing more. It reads text,
/// so a nested attribute set — `packages = { ${other}.default = ...; }` —
/// declares an output this scan never sees, and no amount of text matching
/// closes that, because Nix has more than one spelling for the same tree.
///
/// The evaluated guarantee lives in CI, where Nix exists:
/// `scripts/check-one-system.sh` asks the evaluator which systems the flake
/// exposes and refuses any set but the one supported system. That is the
/// check that holds the boundary. This one keeps the authored file in the
/// shape a reader expects, and fails fast without Nix installed.
#[test]
fn the_flake_declares_one_system() {
    /// The output families whose first key is a system.
    const FAMILIES: [&str; 5] = ["packages.", "devShells.", "checks.", "formatter.", "apps."];
    /// The one key any of those families may carry.
    const ONLY: &str = "${system}";

    let flake = std::fs::read_to_string(canon().join("flake.nix")).unwrap();

    assert!(
        flake.contains(r#"system = "x86_64-linux";"#),
        "flake.nix does not bind the one supported Nix system"
    );
    for mapping in [
        "eachDefaultSystem",
        "eachSystem",
        "forAllSystems",
        "genAttrs",
    ] {
        assert!(
            !flake.contains(mapping),
            "flake.nix maps its outputs over a system set through {mapping}; \
             one system is declared, so the outputs name it directly"
        );
    }

    // Every system key is compared against the one binding, rather than
    // filtered for literals. An interpolation used to be skipped outright,
    // so `packages.${otherSystem}.default` passed while exposing a second
    // system; Nix takes an interpolated attribute name as ordinary syntax.
    // A key ends at the next `.`, at whitespace, or at the `=` that opens its
    // value, so `checks.${system} = {` yields `${system}` and not the rest of
    // the line.
    let keys: std::collections::BTreeSet<&str> = FAMILIES
        .iter()
        .flat_map(|family| flake.match_indices(family))
        .map(|(at, family)| {
            let rest = &flake[at + family.len()..];
            let end = rest
                .find(['.', ' ', '\t', '\n', '=', ';'])
                .unwrap_or(rest.len());
            &rest[..end]
        })
        .filter(|held| *held != ONLY)
        .collect();
    assert!(
        keys.is_empty(),
        "flake.nix keys an output by something other than {ONLY}, so it can \
         expose a system beside the declared one: {keys:?}"
    );
}

/// VERIFIES release:the-binary-builds-for-every-declared-target
///
/// The support boundary is also a claim, and a claim outlives the code that
/// made it. This walks the live product surface for an artifact the project
/// used to build, so a README line or a spec sentence cannot keep
/// advertising one after its target left.
///
/// The list is finite and closed, and the name says so. It holds the four
/// retired triples and the two spellings of the retired installer, which is
/// every artifact this project ever shipped and no longer does. A document
/// inventing support for a target the project never built is a different
/// defect, which no list of retired names can catch and which review does.
///
/// The exemptions each have their own reason. Decision records and the
/// changelog are history, and are the only zones allowed to name what was
/// retired. `Cargo.lock` and `flake.lock` record a resolved graph rather
/// than a support claim, and `deny.toml` names a transitive crate inside
/// it. This file names the claims it searches for. The generated workflow
/// has its own check below.
#[test]
fn no_live_document_advertises_a_retired_artifact() {
    const CLAIMS: [&str; 6] = [
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-unknown-linux-gnu",
        "installer.ps1",
        "powershell",
    ];
    const EXEMPT: [&str; 5] = [
        "CHANGELOG.md",
        "Cargo.lock",
        "flake.lock",
        "deny.toml",
        "tests/canon.rs",
    ];

    for entry in walkdir::WalkDir::new(canon())
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            name != ".git" && name != "target" && name != ".direnv" && name != ".docs-scratch"
        })
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        let relative = entry
            .path()
            .strip_prefix(canon())
            .unwrap_or_else(|_| entry.path())
            .to_string_lossy()
            .to_string();
        if relative.starts_with("_docs/decisions/")
            || relative.starts_with(".github/workflows/release.yml")
            || EXEMPT.contains(&relative.as_str())
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let lowered = text.to_lowercase();
        for claim in CLAIMS {
            assert!(
                !lowered.contains(claim),
                "{relative} names {claim}, a platform this project does not support"
            );
        }
    }
}

/// VERIFIES release:the-binary-builds-for-every-declared-target
///
/// The generated workflow is the file the forge executes, so it gets its own
/// check rather than an exemption. The pinned generator computes the build
/// matrix at run time from the committed declaration, so the workflow names
/// no triple and no installer artifact of its own, and the platform words
/// its boilerplate does carry — a `core.longpaths` git config and a comment
/// about GitHub's env-var syntax — advertise nothing. A regenerated file
/// that named an artifact below would mean the declaration grew a target.
#[test]
fn the_generated_workflow_names_no_unsupported_artifact() {
    let workflow = std::fs::read_to_string(canon().join(".github/workflows/release.yml")).unwrap();
    for claim in [
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-unknown-linux-gnu",
        "installer.ps1",
    ] {
        assert!(
            !workflow.contains(claim),
            ".github/workflows/release.yml names {claim}; regenerate it from dist-workspace.toml"
        );
    }
}

/// VERIFIES release:a-machine-scope-recipe-drops-a-session-variable
///
/// The step runs here against a stub `sdd`, with the variable set as a
/// session wrapper sets it.
///
/// The whole behavior is two words in a recipe, so a refactor that tidies the
/// recipe removes it silently and every other test stays green: the binary
/// tests prove the opposite default on purpose, because the verb honours the
/// variable everywhere else. This is the only thing standing between a
/// machine-scope cleanup and one terminal's isolated configuration directory.
///
/// What the stub receives is judged and not the text of the line, so a later
/// recipe that drops the variable another way still passes.
#[test]
fn the_cleanup_recipe_drops_the_session_configuration_variable() {
    let justfile = read("justfile");
    let line = justfile
        .lines()
        .find(|line| line.contains("sdd skill uninstall"))
        .unwrap_or_else(|| panic!("the uninstall recipe no longer runs sdd skill uninstall"));
    let stub = tempfile::tempdir().unwrap();
    let sdd = stub.path().join("sdd");
    std::fs::write(
        &sdd,
        "#!/bin/sh\nprintf '%s %s' \"${CLAUDE_CONFIG_DIR-unset}\" \"$*\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&sdd, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        stub.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = std::process::Command::new("sh")
        .args(["-c", line.trim()])
        .env("PATH", path)
        .env("CLAUDE_CONFIG_DIR", "/session")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "unset skill uninstall --apply",
        "the uninstall recipe inherits CLAUDE_CONFIG_DIR, so a run inside a session \
         wrapper would target that one terminal rather than the user's own roots: {line}"
    );
}

/// SATISFIES docs-specs:unenforced-rules-are-declared
///
/// A spec rule that no command decides is listed once, in the `## Unenforced`
/// table of its own spec. The gates chapter keeps only the method's own
/// statements, so a table row there that names a rule ID is a second list.
#[test]
fn the_gates_chapter_lists_no_spec_rule() {
    let chapter = read("method/gates.md");
    let rule = regex::Regex::new(r"`[a-z0-9-]+:[a-z0-9-]+`").unwrap();
    for (index, line) in chapter.lines().enumerate() {
        assert!(
            !(line.starts_with('|') && rule.is_match(line)),
            "method/gates.md:{}: a table row names a spec rule; list it in the \
             ## Unenforced table of its own spec instead: {line}",
            index + 1
        );
    }
}

/// The moved text reaches the agent and the release author byte for byte,
/// so the skill and the guide cannot drift from what the binary prints.
///
/// VERIFIES setup:a-pin-move-names-the-skill-route
#[test]
fn the_skill_and_the_release_guide_carry_the_moved_text() {
    use spec_driven_docs::landing::guidance::MOVED;
    for relative in [
        "skills/sdd-setup/references/upgrade.md",
        "_docs/guides/release.md",
    ] {
        let text = read(relative);
        assert!(
            text.lines().any(|line| line.trim_start() == MOVED),
            "{relative} does not carry the moved text on a line of its own"
        );
    }
}

/// The seeded lint configuration skips each skill package the payload
/// lands, under both skill roots, and never a whole root, so the skills
/// an adopter keeps beside them stay under its linter.
#[test]
fn the_seeded_lint_ignores_only_the_landed_skill_packages() {
    let seed = read("instance/seeds/markdownlint-cli2.jsonc");
    let mut packages: Vec<String> = std::fs::read_dir(canon().join("skills"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().join("SKILL.md").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    packages.sort();
    assert!(!packages.is_empty());
    for root in [".claude/skills", ".agents/skills"] {
        assert!(
            !seed.contains(&format!("\"{root}/**\"")),
            "the seed ignores the whole root {root}"
        );
        for package in &packages {
            let entry = format!("\"{root}/{package}/**\"");
            assert!(seed.contains(&entry), "the seed lacks {entry}");
        }
    }
}
