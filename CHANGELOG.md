# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.20.4](https://github.com/gubasso/spec-driven-docs/compare/v0.20.3...v0.20.4) - 2026-12-31

### Fixed

- *(landing)* Let a stopped upgrade run again

### Other

- *(coverage)* Prove each rule of this repository

## [0.20.3](https://github.com/gubasso/spec-driven-docs/compare/v0.20.2...v0.20.3) - 2026-12-30

### Added

- *(coverage)* Own acceptance tests and list untested rules

### Fixed

- *(gates)* Read only regular files in the walk ([#150](https://github.com/gubasso/spec-driven-docs/pull/150))

#### Adopter note

This release changes one adopted spec, `SPEC-spec-to-code.md`, and adds the command `sdd coverage`. `sdd upgrade` keeps the bytes of every adopted spec, so the project ports the change. No gate fails on a copy without the port, and `sdd verify` prints no note about it.

- `spec-to-code:a-spec-may-lead-its-code` is stricter: a `Verify:` command does not pass while a part of the behavior is missing. The rules `an-acceptance-test-proves-a-rule` and `a-test-of-unbuilt-work-carries-a-mark` are new, and a new `## Unenforced` table lists all three.
- `sdd coverage` lists each rule of the project that no test cites with `VERIFIES`. It is a report and no gate, and it needs no step.
- The gates that walk the repository read only regular files. In a sandbox that mounts a device over a file such as `.bash_profile`, `suppression-names-its-case` no longer stops with exit 77. Nothing else changes for a project.

To move a landed project:

1. Before `sdd upgrade`, compare `SPEC-spec-to-code.md` with the output of `sdd spec spec-to-code`. If the project never edited its copy, replace it whole. If it did, add the changes above by hand and keep the project's edits. After an upgrade with no port, `sdd upgrade` lists the two new rules under `upstream rule IDs not present locally:`, and `sdd status` still reads `current`.
2. Run each `Verify:` command that runs a marked test. Change it only where it passes while behavior is missing. `sdd docs acceptance-tests` explains each case:
   - `cargo test` passes over an ignored test: add `-- --include-ignored`.
   - `pytest` passes over an `xfail` test: add `--runxfail`.
   - `cargo nextest run` passes only where its filter also finds a passing test: add `--run-ignored all`. With only ignored tests it already fails.

After the pin move, load the devshell and run the upgrade through the sdd-setup skill of the sdd in that devshell, and do every migration it names. Before `sdd upgrade`, read it with `sdd skill show sdd-setup`. After it, the project's .claude/skills/sdd-setup is that skill. Never use a host copy or an older skill.

## [0.20.2](https://github.com/gubasso/spec-driven-docs/compare/v0.20.1...v0.20.2) - 2026-12-27

### Added

- *(templates)* Add an interface-contract template

### Other

- *(devshell)* Load developer values from outside the checkout

## [0.20.1](https://github.com/gubasso/spec-driven-docs/compare/v0.20.0...v0.20.1) - 2026-11-27

### Fixed

- *(gates)* Keep the package tests off the wall clock

## [0.20.0](https://github.com/gubasso/spec-driven-docs/compare/v0.19.1...v0.20.0) - 2026-11-22

### Added

- *(acquisition)* [**breaking**] Retire the acquisition rules

### Other

- *(devshell)* Warn on stale pins through exobrain outdated
- *(method)* Point the StrictDoc source at its moved user guide
- *(gates)* Judge only the unwrapped-prose hook for a changelog
- *(deps-dev)* Move the rk and sdd pins, and select CI hooks by group

## [0.19.1](https://github.com/gubasso/spec-driven-docs/compare/v0.19.0...v0.19.1) - 2026-11-19

### Fixed

- *(gates)* Run every shipped Verify line through prek
- *(gates)* Skip a changelog in the unwrapped-prose gate itself
- *(deps)* Drop the unused tracing crate

### Other

- *(self-depend)* Wait out a forked child before the cache relock
- *(cargo)* Build through kache with a lean dev profile
- *(hooks)* Adopt the shared hook sets of exobrain-tech v1.2.0

## [0.19.0](https://github.com/gubasso/spec-driven-docs/compare/v0.18.1...v0.19.0) - 2026-11-16

### Added

- *(gates)* [**breaking**] Count only the project's lines in the digest budget
- *(landing)* [**breaking**] Retire an unedited departing file, keep an edited one

### Fixed

- *(package)* Keep the landed agent skills out of the crate

### Other

- *(flake)* Move to sdd 0.18.1 and release-kit 0.10.1

#### Adopter note

This release makes the landing follow the portable rule for a file that a release stops landing, lets one upgrade record an adopted edit, and makes the `AGENTS.md` budget count only the project's own lines. It carries these breaks. `sdd stage compare --json` declares `sdd.stage-compare/2`.

- `sdd upgrade` deletes an unedited managed file that the release stops landing, wherever it lies in the tree. Before, it deleted such a file only under `.spec-driven-docs/`, `.claude/skills/`, and `.agents/skills/`. An emptied directory still goes only inside those three roots.
- An edited managed file that the release stops landing is dropped. It stays on disk, leaves the instance manifest, and is the project's from that landing. The upgrade exits 0 and asks for no `--replace`. A file reached through a link, or one that cannot be read, is dropped too, where before a link refused the upgrade. A dropped `SKILL.md` adds a note that its folder still loads as a skill.
- `--replace` names only a file that the release still lands. A name for a departing file exits 64 with "names no conflict".
- The upgrade prints `retired managed file, deleted: <path>` and `dropped managed file, kept as the project's: <path>`, which replace `removed managed file no longer owned: <path>`. `sdd upgrade --dry-run` prints the same lines with `DRY RUN ` first.
- `sdd stage compare` reads `retired` only for a departing file with the recorded bytes, and the new state `dropped` for every other one. A departing file that is already gone has no row. New JSON fields: `retired` and `dropped` in `sdd upgrade --json` and in the stage receipt `stage.json`.
- An edited adopted file makes `sdd status` classify the target `drift`, not `current`. One `sdd upgrade` at the installed version records the edit and prints `OK recorded the adopted edits at <version>`. Before, the upgrade printed `OK already at <version>`, and `sdd verify` kept the `DRIFT adopted file` note.
- `agents-digest-size` counts only the lines outside the managed blocks: 100 at the root and 150 in a subtree. A managed block runs from a whole-line `<!-- BEGIN <label> -->` to the `<!-- END <label> -->` of the same label, outside any fenced code block. Each block must be at or below 20 lines, its markers included. A BEGIN with no END, a nested BEGIN, or an END with no BEGIN fails on its line, and every line then counts as the project's. A budget failure names the lines that the blocks hold beside the project's count.
- A recorded `agents-digest-size` ceiling in `.spec-driven-docs/debt.yaml` compares with the smaller count, so the gate fails it as stale until `sdd debt tighten --apply` lowers it.
- The documentation block of `AGENTS.md` gains and loses no line.

To move a landed project:

1. Run `sdd upgrade --dry-run`, and read each `retired` and `dropped` line before the apply.
2. For each dropped file, delete it or keep it as the project's own. A dropped skill folder still loads as a skill.
3. If `.spec-driven-docs/debt.yaml` records an `agents-digest-size` ceiling, run `sdd debt tighten --apply` after the upgrade.
4. If the project's own text sits between markers in an `AGENTS.md`, make sure that each pair closes and that each block stays at or below 20 lines.
5. Update any script that matches `removed managed file no longer owned:`, the `retired` state of `sdd stage compare`, or the schema `sdd.stage-compare/1`.

After the pin move, load the devshell and run the upgrade through the sdd-setup skill of the sdd in that devshell, and do every migration it names. Before `sdd upgrade`, read it with `sdd skill show sdd-setup`. After it, the project's .claude/skills/sdd-setup is that skill. Never use a host copy or an older skill.

## [0.18.1](https://github.com/gubasso/spec-driven-docs/compare/v0.18.0...v0.18.1) - 2026-11-14

### Added

- *(self-depend)* Guide every pin move through the new setup skill

### Fixed

- *(skills)* Let the skill uninstall work through a linked skill root
- *(instance)* Exclude only the landed skill packages from the checks

### Other

- *(flake)* Move to sdd 0.18.0 and release-kit 0.10.0

#### Adopter note

This release routes every pin move through the sdd-setup skill of the new sdd, narrows the skill ignores of the seeded lint configuration, and lets `sdd skill uninstall` work through a linked skill root. No JSON schema id changes.

- When a newer release is out, `sdd self-depend check`, `sdd self-depend status`, `sdd status`, `sdd verify` (on stderr), and the new `sdd doctor` probe `pin-fresh` name the pending move: `sdd <latest> is out, this project pins <pin>. To move: sdd self-depend sync --apply, then upgrade through the sdd-setup skill of the new sdd.`
- After a pin move, `sdd self-depend sync`, the version gate, `sdd upgrade`, and `sdd status` print the text that ends this note.
- `sdd self-depend sync` and `sdd self-depend status` advise each `follows` line that the sdd input of `flake.nix` lacks. They never edit `flake.nix`.
- The documentation block of `AGENTS.md` gains one line: `` - After an sdd pin move, run the upgrade through the sdd-setup skill of the sdd in the devshell (`sdd skill show sdd-setup` before `sdd upgrade`), never a host copy. `` A root `AGENTS.md` near its 100-line budget can then fail `agents-digest-size`.
- The seeded root markdownlint configuration ignores only `.claude/skills/{sdd-setup,sdd-write-docs}/**` and the same folders under `.agents/skills/`, not the whole skill roots. A configuration that an earlier release seeded keeps its bytes.
- `sdd skill uninstall` resolves a skill root that is a symbolic link, and removes the recorded files through its target. A path that it cannot remove prints as `kept (blocked): <path>`, which replaces the `conflict:` prefix. An applied run removes every other recorded file, then exits 73 when it kept a path.
- New optional JSON fields: `next` in `sdd self-depend sync --json` and `sdd upgrade --json`, `pending` in `sdd self-depend status --json` and `sdd status --json`, and `follows` in `sdd self-depend sync --json` and `sdd self-depend status --json`.

To move a landed project:

1. Move the pin with `sdd self-depend sync --apply`, then run the upgrade as the text at the end of this note says.
2. Add each `follows` line that `sdd self-depend sync` advises to the sdd input of `flake.nix`.
3. If the root lint configuration ignores the whole `.claude/skills/**` or `.agents/skills/**`, narrow it by hand to the `sdd-setup` and `sdd-write-docs` folders, so that the checks judge the project's own skills.
4. If `sdd verify` then fails `agents-digest-size`, shorten the project's own text in the root `AGENTS.md`.
5. Update any script that matches the `conflict:` prefix of `sdd skill uninstall` or reads the `sdd doctor` probe ids.

After the pin move, load the devshell and run the upgrade through the sdd-setup skill of the sdd in that devshell, and do every migration it names. Before `sdd upgrade`, read it with `sdd skill show sdd-setup`. After it, the project's .claude/skills/sdd-setup is that skill. Never use a host copy or an older skill.

## [0.18.0](https://github.com/gubasso/spec-driven-docs/compare/v0.17.0...v0.18.0) - 2026-11-14

### Added

- *(landing)* [**breaking**] Land the skills in each instance and gate every command

### Fixed

- *(instance)* Separate the AGENTS block markers from its body
- *(self-depend)* Read the locked sdd through the root input of the lock

#### Adopter note

This release lands the sdd skills into each instance, holds every command to the version that the instance records, and retires the user-scope skill install. It carries these breaks.

- `sdd init` and `sdd upgrade` land `sdd-setup` and `sdd-write-docs` under `.claude/skills/` and `.agents/skills/`, and the instance manifest records each file. `sdd verify` judges each landed skill file. A landing refuses a skill folder that the record does not attribute (exit 73), and `sdd upgrade` and `sdd stage compare` report it.
- A writing command exits 73 on an instance whose recorded version differs from the binary, and names `sdd upgrade` or the sdd of the project's environment. A read-only command warns when the binary is newer, and exits 73 on a missing instance or a newer record. `sdd verify` and the `instance-manifest` gate accept an older record schema with a warning.
- `sdd verify` with no instance exits 73, not 66. `sdd gate <id>`, `sdd ki list`, `sdd track status`, and `sdd track check` refuse a target with no instance.
- `sdd skill install --apply` refuses and names the landing. `sdd skill uninstall --apply` stays, to remove the copies that earlier releases wrote under the home. `sdd skill show --file <path>` prints one file of a skill package.
- `sdd status --json` declares `sdd.status/6`: `paths.user.skill_receipt` and the agent roots appear only while a receipt exists. `sdd doctor` replaces `skill-roots`, `skill-gate`, and `skill-payload` with `skill-shadow`. `sdd stage compare --json` gains `refused_packages`, and `sdd upgrade` gains the conflict kind `unattributed-skill-package`.
- The documentation block in `AGENTS.md` now carries one blank line after its BEGIN marker and one before its END marker, as a Markdown formatter writes them.

To move a landed project:

1. Add `.claude/skills/**` and `.agents/skills/**` to the ignores of the root markdownlint configuration, and to any other formatter that rewrites Markdown.
2. Move aside any folder of `sdd-setup` or `sdd-write-docs` under `.claude/skills/` or `.agents/skills/` that sdd did not land.
3. Move the pin, then run `sdd upgrade` before any writing command. Commit the landed skills with the upgrade.
4. If a formatter rewrote the documentation block of `AGENTS.md`, `sdd upgrade` stops on `CONFLICT locally edited managed block: AGENTS.md`. Run `sdd upgrade --replace AGENTS.md` once. A project whose block is unformatted needs no step.
5. Update any script that reads the exit codes, the probe ids, or the status fields above.
6. Optionally, add `inputs.spec-driven-docs.follows = "";` to the sdd input of `flake.nix`, so that `flake.lock` carries no nested sdd node.
7. Once every project on a host has moved, run `sdd skill uninstall --apply` once on that host, then `sdd doctor` until `skill-shadow` passes.

## [0.17.0](https://github.com/gubasso/spec-driven-docs/compare/v0.16.1...v0.17.0) - 2026-11-13

### Added

- *(self-depend)* [**breaking**] Warn of a newer release instead of moving the pin

#### Adopter note

This release changes what the `.envrc` line of `sdd self-depend` does, and it carries two breaks.

- `sdd self-depend sync --caller envrc` is now a usage error (exit 64) that names `sdd self-depend check`. The default caller of `sdd self-depend sync` is now the operator, so `sdd self-depend sync --apply` moves the pin when a person runs it. Where `DIRENV_IN_ENVRC` is set, in an `.envrc` evaluation or under `direnv exec`, sync moves nothing, warns, and exits 1. Run it from the loaded shell, or with `nix develop -c sdd self-depend sync --apply`. A landed old line `sdd self-depend sync --apply || true` still loads the shell, because `|| true` absorbs the exit 1.
- `sdd self-depend sync --json` declares `sdd.self-depend-sync/2`. The outcomes `off`, `unwired`, and `stamped` are gone, and `inside-envrc` is new. `CI` and `SDD_SELF_DEPEND_OFF` no longer stop a sync. A target with no pin is now a usage error. No daily stamp remains. `sdd self-depend status --json` declares `sdd.self-depend-status/2`: `envrc_check`, `envrc_old_line`, and `check` replace `envrc_sync` and `stamp`, and the state `old-line` is new. `sdd self-depend clean --json` declares `sdd.self-depend-clean/2`, with `swaps` and `stamps`.
- The shell-entry line is now `sdd self-depend check || true`. It warns on stderr when a newer release is out. It reads the network at most once every seven days, or one hour after a failure, writes no file but its cache under `$XDG_CACHE_HOME/spec-driven-docs/`, and exits 0. `CI` and `SDD_SELF_DEPEND_OFF` stop the check.

To move a landed project:

1. Run `sdd self-depend status --target . --json`. The state `old-line` means `.envrc` still runs `sdd self-depend sync --apply || true`.
2. Move the pin first, from the loaded shell: `sdd self-depend sync --apply`. Review and commit the diff.
3. Run `sdd self-depend clean --target .` to preview the swap. Then run `sdd self-depend clean --target . --apply`. It replaces the old line with `sdd self-depend check || true`, or removes the old line where the check line is already there. It keeps every other line byte for byte, and it removes the retired daily stamps `*.stamp` under `$XDG_STATE_HOME/spec-driven-docs/self-depend/`.
4. Run step 1 again until the state reads `ready`, and commit `.envrc`.

## [0.16.1](https://github.com/gubasso/spec-driven-docs/compare/v0.16.0...v0.16.1) - 2026-11-12

### Fixed

- *(gates)* Accept the relative message path prek passes in a worktree

## [0.16.0](https://github.com/gubasso/spec-driven-docs/compare/v0.15.2...v0.16.0) - 2026-11-12

### Added

- *(hooks)* [**breaking**] Run the delivered gates through prek

## [0.15.2](https://github.com/gubasso/spec-driven-docs/compare/v0.15.1...v0.15.2) - 2026-11-12

### Other

- *(release)* Move release-kit to v0.9.8 and build the target in CI

## [0.15.1](https://github.com/gubasso/spec-driven-docs/compare/v0.15.0...v0.15.1) - 2026-11-10

### Other

- *(hooks)* Give each dependency its most specific native owner

## [0.15.0](https://github.com/gubasso/spec-driven-docs/compare/v0.14.5...v0.15.0) - 2026-11-06

### Added

- *(gates)* [**breaking**] Fail on a spec section after the requirements ([#136](https://github.com/gubasso/spec-driven-docs/pull/136))

### Fixed

- *(gates)* Judge every wrapped line of a record's Enforced by citation ([#134](https://github.com/gubasso/spec-driven-docs/pull/134))

#### Adopter note

This release carries two changes an adopter can meet.

- `spec-trailing-section` now fails, and `sdd verify` fails on the same headings. A heading after a spec's requirements other than `## Unenforced`, and an `## Unenforced` table whose header or rows break its shape, are findings. To conform:
  1. Run `sdd verify` and `pre-commit run spec-trailing-section --all-files`, and list each finding.
  2. Rename `## Unenforced rules`, or any other spelling, to `## Unenforced`, with the header `Rule | Reviewer confirms`.
  3. Move each row that names a rule of another spec, or a rule that does not exist, to the spec that states the rule.
  4. Move `## Diagnostics` to a reference page, and every other trailing section to reference, explanation, or a rule.
  5. Run step 1 again until neither command reports a finding.
- `adr-cites-a-live-rule` now reads the whole `Enforced by` paragraph of a decision record, every line it wraps onto included, and the upgrade's retired-citation scan reads it the same way. A record that cites a dead rule ID on a wrapped line now fails. A record is not revised, so never edit the citation:
  1. Write a new record whose `Enforced by` paragraph cites the rules that bind now.
  2. Set the old record's status to `Superseded by` with a link to the new record. The gate exempts a superseded record.

## [0.14.5](https://github.com/gubasso/spec-driven-docs/compare/v0.14.4...v0.14.5) - 2026-11-06

### Added

- *(gates)* Let a spec carry one Unenforced section and warn on others ([#133](https://github.com/gubasso/spec-driven-docs/pull/133))

#### Adopter note

`sdd verify` prints one note for each heading after a spec's requirements other than `## Unenforced`, and the `spec-trailing-section` hook prints a `WARN` line on each commit that touches such a spec. Both exit 0 in this release. A later release fails on the same findings.

1. Upgrade through the sdd-setup skill. An upgrade keeps the bytes of every adopted file, so the skill compares each adopted spec with the copy `sdd spec <name>` prints. A copy the project never edited takes the shipped copy whole. An edited copy takes the changes below by hand. `sdd upgrade` alone leaves every adopted spec as it was. These shipped specs changed:
   - `SPEC-docs-specs.md`: `a-spec-follows-the-heading-shape` and `unenforced-rules-are-declared` are rewritten, two `Verify:` lines name a reviewer part, and a new `## Unenforced` table lists every rule a reviewer verifies.
   - `SPEC-docs-format.md`, `SPEC-docs-foundations.md`, and `SPEC-guides.md`: a new `## Unenforced` table lists every rule a reviewer verifies, and one `Verify:` line in docs-foundations names a reviewer part.
   - `SPEC-tracking.md`: the section on what the schema proves is now the rule `tracking:the-validator-checks-what-the-schema-cannot`, `SPEC-tracking/tracking.schema.json` carries the rest in its description, and a new `## Unenforced` table lists three rules.
   - `SPEC-decision-records.md`: a reviewer verifies `record-is-not-revised`, and a new `## Unenforced` table lists it.
2. Run `sdd verify` and `pre-commit run spec-trailing-section --all-files`, and list each finding.
3. Rename `## Unenforced rules`, or any other spelling, to `## Unenforced`, with the header `Rule | Reviewer confirms`. Rewrite each cell as what a reviewer confirms, and keep its reason.
4. Move each row that names a rule of another spec, or a rule that does not exist, to the spec that states the rule.
5. Move `## Diagnostics` to a reference page, and every other trailing section to reference, explanation, or a rule.
6. Remove a hand-added `## Unenforced` section from an adopted spec where the shipped copy now carries it.
7. Run step 2 again until neither command reports a finding.

### Other

- *(lint)* Run every check of CI from the local hook stages ([#131](https://github.com/gubasso/spec-driven-docs/pull/131))

## [0.14.4](https://github.com/gubasso/spec-driven-docs/compare/v0.14.3...v0.14.4) - 2026-11-03

### Fixed

- *(deps)* Move three pinned hooks to their newest releases

## [0.14.3](https://github.com/gubasso/spec-driven-docs/compare/v0.14.2...v0.14.3) - 2026-11-02

### Other

- *(lint)* Keep generated files out of the rewriting checks

## [0.14.2](https://github.com/gubasso/spec-driven-docs/compare/v0.14.1...v0.14.2) - 2026-10-28

### Other

- update Cargo.lock dependencies

## [0.14.1](https://github.com/gubasso/spec-driven-docs/compare/v0.14.0...v0.14.1) - 2026-10-11

### Fixed

- *(upgrade)* Keep the instance's own rules out of the retired scan

## [0.14.0](https://github.com/gubasso/spec-driven-docs/compare/v0.13.2...v0.14.0) - 2026-10-11

### Added

- *(skills)* [**breaking**] Rebuild setup on CLI steps and archive-first migration

## [0.13.2](https://github.com/gubasso/spec-driven-docs/compare/v0.13.1...v0.13.2) - 2026-09-30

### Fixed

- *(instance)* Keep lint scans out of linked directories

### What this release asks of an instance

- `sdd verify` now fails where the documentation root, its `specs/` directory, or its `decisions/` directory is reached through a symbolic link, citing `instance:the-lint-configuration-composes`. Replace the link with the directory, then fold any markdownlint configuration beneath it into the root `.markdownlint-cli2.jsonc`.

## [0.13.1](https://github.com/gubasso/spec-driven-docs/compare/v0.13.0...v0.13.1) - 2026-09-30

### Fixed

- *(instance)* Refuse a symlinked lint configuration in verify

### Other

- *(release)* Release on release-request commits only again
- *(release)* Release the merged 0.13.0 from the trunk tip

## [0.13.0](https://github.com/gubasso/spec-driven-docs/compare/v0.12.2...v0.13.0) - 2026-09-30

### Added

- *(landing)* [**breaking**] Render seeds for their root and lint through discovery

### What this release asks of an instance

- The three managed files under `.spec-driven-docs/markdownlint/` are retired, and `<root>/.markdownlint-cli2.jsonc` is the new managed file. An instance that edited one of the three restores the recorded bytes before the upgrade, because the upgrade refuses while the edit stands.
- A root `.markdownlint-cli2.jsonc` is seeded to load the relative-links rule, only where the root holds no markdownlint configuration of either family. Where one exists, the seed yields and the setup skill proposes the loader.
- The rendered hook block replaces the `md-spec`, `md-adr`, and `md-relative-links` hooks with one `markdownlint-cli2` hook that reads configuration through discovery.
- relative-links now judges every relative link outside the decision records, and MD040 judges fences under the documentation root.
- The rendered `AGENTS.md` block ends each item with a line-local MD013 suppression, which an upgrade writes inside the markers only. A created `AGENTS.md` opens with a `# AGENTS` title.
- New rule IDs: `staging:a-seed-lands-rendered-for-its-root`, `instance:the-lint-configuration-composes`, `docs-specs:a-spec-follows-the-heading-shape`, and `decision-records:a-record-follows-the-heading-shape`.
- `SPEC-tracking.md`, `SPEC-docs-specs.md`, and `SPEC-decision-records.md` are reworded. An instance reconciles them by reading `sdd spec <domain>`.
- `sdd verify` fails on a `.markdownlint.*` file at the documentation root, and on any markdownlint configuration beneath its `specs/` or `decisions/` directory.

## [0.12.2](https://github.com/gubasso/spec-driven-docs/compare/v0.12.1...v0.12.2) - 2026-09-29

### Other

- *(release-kit)* Integrate locally and refresh the hook pins ([#121](https://github.com/gubasso/spec-driven-docs/pull/121))

## [0.12.1](https://github.com/gubasso/spec-driven-docs/compare/v0.12.0...v0.12.1) - 2026-09-15

### Fixed

- *(landing)* Leave a target that commits and that holds its pin ([#117](https://github.com/gubasso/spec-driven-docs/pull/117))

## [0.12.0](https://github.com/gubasso/spec-driven-docs/compare/v0.11.2...v0.12.0) - 2026-09-15

### Added

- *(landing)* [**breaking**] Render and land the candidate this binary carries

## [0.11.2](https://github.com/gubasso/spec-driven-docs/compare/v0.11.1...v0.11.2) - 2026-09-15

### Added

- *(sdd-setup)* Offer the freshness wire at every landing

## [0.11.1](https://github.com/gubasso/spec-driven-docs/compare/v0.11.0...v0.11.1) - 2026-09-15

### Added

- *(self-depend)* Keep a consumer's pin fresh from this tool

## [0.11.0](https://github.com/gubasso/spec-driven-docs/compare/v0.10.2...v0.11.0) - 2026-09-15

### Other

- *(instance)* [**breaking**] Carry no plan zone

## [0.10.2](https://github.com/gubasso/spec-driven-docs/compare/v0.10.1...v0.10.2) - 2026-09-14

### Fixed

- *(release)* Hold the support boundary where each half can be held ([#101](https://github.com/gubasso/spec-driven-docs/pull/101))

## [0.10.1](https://github.com/gubasso/spec-driven-docs/compare/v0.10.0...v0.10.1) - 2026-09-14

### Fixed

- *(distribution/install)* Install for the machine, not for one terminal ([#102](https://github.com/gubasso/spec-driven-docs/pull/102))

## [0.10.0](https://github.com/gubasso/spec-driven-docs/compare/v0.9.3...v0.10.0) - 2026-09-14

### Added

- *(distribution/platform)* [**breaking**] Make x86_64 Linux the only supported target ([#99](https://github.com/gubasso/spec-driven-docs/pull/99))

## [0.9.3](https://github.com/gubasso/spec-driven-docs/compare/v0.9.2...v0.9.3) - 2026-09-14

### Fixed

- *(deps)* Call the renamed release-kit self-depend sync verb ([#97](https://github.com/gubasso/spec-driven-docs/pull/97))

## [0.9.2](https://github.com/gubasso/spec-driven-docs/compare/v0.9.1...v0.9.2) - 2026-09-14

### Other

- *(release-kit)* Take the 0.4.0 landed payload ([#95](https://github.com/gubasso/spec-driven-docs/pull/95))

## [0.9.1](https://github.com/gubasso/spec-driven-docs/compare/v0.9.0...v0.9.1) - 2026-09-14

### Fixed

- *(distribution/platform)* Compile the store for every declared target ([#92](https://github.com/gubasso/spec-driven-docs/pull/92))

v0.9.0 published to crates.io with no installers and no GitHub release behind it: the plan store used a Unix mode with no `#[cfg]` guarding it, so the Windows build failed, and the only job that builds for Windows runs on the tag. Install v0.9.1 rather than v0.9.0 wherever an installer or a prebuilt binary is used. `cargo install spec-driven-docs` worked for v0.9.0 on Unix and works for v0.9.1 everywhere.

## [0.9.0](https://github.com/gubasso/spec-driven-docs/compare/v0.8.1...v0.9.0) - 2026-09-14

### Added

- *(reconcile)* [**breaking**] Land every write through one typed plan ([#90](https://github.com/gubasso/spec-driven-docs/pull/90))

`sdd reconcile plan` computes one typed plan and writes nothing. `sdd reconcile apply` executes exactly that plan by its id, refusing when any input moved. `sdd init` and `sdd upgrade` are short forms over the same engine, so every landing now leaves a plan id, a journal that can take it back, and a recorded result.

A release declares what it asks of its operator: the lowest engine that can land it, the versions an interval may not skip, and the steps only a person can take. The plan raises a breaking step as a decision, and `sdd upgrade --set` answers it.

`sdd docs` describes the corpus the binary carries, and one line in the managed documentation block routes an agent to it.

### Breaking

- A landing needs a writable state root. It keeps its lock, its plan, and its journal there, so a container or a read-only home that used to run `sdd init` refuses until `XDG_STATE_HOME` names a writable directory. The refusal says so.
- A skill installs as a directory holding `SKILL.md` and `references/`. A home installed before this loses the two files under the retired shared root on its first `sdd skill install --apply`.
- `sdd-migrate` is gone. `sdd-setup` absorbs it, and the same apply sweeps the retired package.
- `sdd init` refuses a target that already documents itself, naming `sdd reconcile plan` rather than landing seeds beside the corpus.

## [0.8.1](https://github.com/gubasso/spec-driven-docs/compare/v0.8.0...v0.8.1) - 2026-09-12

### Other

- *(comparison-docs)* Correct three citations and convert the prose ([#87](https://github.com/gubasso/spec-driven-docs/pull/87))

## [0.8.0](https://github.com/gubasso/spec-driven-docs/compare/v0.7.2...v0.8.0) - 2026-09-12

### Other

- *(method)* [**breaking**] Name every managed document by a slug and narrow the keyword set ([#85](https://github.com/gubasso/spec-driven-docs/pull/85))

## [0.7.2](https://github.com/gubasso/spec-driven-docs/compare/v0.7.1...v0.7.2) - 2026-09-12

This version gives a project two policies of its own and one command that keeps its specifications in agreement with them. Nothing fails on an upgraded instance that declares neither.

- Budget debt. `.spec-driven-docs/debt.yaml` carries an inherited budget violation per gate, path, and dimension, and the four budget gates judge the record instead of the budget. The record only shrinks: `sdd debt baseline` creates it once, `sdd debt migrate` converts the older `chapter-size-debt.txt`, and `sdd debt tighten` lowers it. An instance still carrying the flat list works as before and `sdd verify` names the migration. `spec-size-cap` now reports a missing table of contents beside an over-cap line count rather than after it.
- Writing source. `writing_style` in `.spec-driven-docs/config.yaml` selects `builtin`, `project`, or `none`, and `sdd hooks --apply` rewrites the documentation block in `AGENTS.md` as well as the pre-commit block. An absent key is `builtin`, so the route an upgraded instance carries does not change.
- Reconciliation. `SPEC-budget-debt.md` and `SPEC-writing-policy.md` seed on the upgrade. Where a project already holds a file at either destination, the upgrade keeps it and says so, and `sdd policy reconcile` offers the rule that authorizes the declaration.

```bash
sdd upgrade --target . --dry-run
sdd upgrade --target .
```

### Added

- *(instance)* Carry inherited violations and select the writing source ([#83](https://github.com/gubasso/spec-driven-docs/pull/83))

## [0.7.1](https://github.com/gubasso/spec-driven-docs/compare/v0.7.0...v0.7.1) - 2026-09-12

### Other

- *(changelog)* Give v0.7.0 the upgrade note a breaking release carries ([#80](https://github.com/gubasso/spec-driven-docs/pull/80))

## [0.7.0](https://github.com/gubasso/spec-driven-docs/compare/v0.6.6...v0.7.0) - 2026-09-11

This version removes `spec-to-code:a-permanent-exception-states-its-reason` and the model of other tools' suppression syntax that enforced it. An instance that upgrades has work to do in the same change:

- Re-point any citation of that rule ID. It no longer resolves, so a `SATISFIES` comment or an entry document naming it fails the citation check.
- Turn on the reason rule your own toolchain ships. Rust has `clippy::allow_attributes_without_reason` and JavaScript has `eslint-comments/require-description`. Ruff ships no equivalent, so a Python suppression leaves its reason to review.
- Declare the paths whose `KI-` tokens are fixtures rather than citations. `sdd gate suppression-names-its-case` now reads every `KI-<slug>` token outside the documentation root, so a test that builds a record in a temporary directory needs an entry under `gates:` in `.spec-driven-docs/config.yaml`.

An `sdd: permanent` marker already written stays as inert prose. No gate reads it, and nothing fails on it. `spec-to-code:a-suppression-names-its-case` keeps its ID, so every citation of that rule still resolves.

```bash
sdd upgrade --target . --dry-run
sdd upgrade --target .
```

### Added

- *(gates)* [**breaking**] Keep the case check and delete the suppression-syntax model ([#78](https://github.com/gubasso/spec-driven-docs/pull/78))

## [0.6.6](https://github.com/gubasso/spec-driven-docs/compare/v0.6.5...v0.6.6) - 2026-09-11

### Added

- *(gates)* Let the project declare the paths its gates judge ([#76](https://github.com/gubasso/spec-driven-docs/pull/76))

## [0.6.5](https://github.com/gubasso/spec-driven-docs/compare/v0.6.4...v0.6.5) - 2026-09-11

### Added

- *(gates)* Read a shebang when a file has no filename suffix ([#73](https://github.com/gubasso/spec-driven-docs/pull/73))
- *(gates)* Hold every delivered gate to the paths this convention owns ([#72](https://github.com/gubasso/spec-driven-docs/pull/72))

## [0.6.4](https://github.com/gubasso/spec-driven-docs/compare/v0.6.3...v0.6.4) - 2026-09-10

### Added

- *(gates)* Read a permanent reason in the suppressing tool's own idiom ([#68](https://github.com/gubasso/spec-driven-docs/pull/68))

### Other

- *(release)* Take the release-kit 0.3.11 payload ([#71](https://github.com/gubasso/spec-driven-docs/pull/71))

## [0.6.3](https://github.com/gubasso/spec-driven-docs/compare/v0.6.2...v0.6.3) - 2026-09-10

### Fixed

- *(gates)* Select a chapter by the zone it sits in ([#66](https://github.com/gubasso/spec-driven-docs/pull/66))

## [0.6.2](https://github.com/gubasso/spec-driven-docs/compare/v0.6.1...v0.6.2) - 2026-09-09

### Other

- *(distribution)* Remove the vendored upstream surface ([#62](https://github.com/gubasso/spec-driven-docs/pull/62))

## [0.6.1](https://github.com/gubasso/spec-driven-docs/compare/v0.6.0...v0.6.1) - 2026-09-09

### Added

- *(distribution)* Show the last-check date in the known-issue listing ([#60](https://github.com/gubasso/spec-driven-docs/pull/60))

## [0.6.0](https://github.com/gubasso/spec-driven-docs/compare/v0.5.1...v0.6.0) - 2026-09-09

This version removes the delivered prose gate and the spec that defined its rules. An instance that upgrades has work to do in the same change:

- Run the upgrade so the managed pre-commit block loses the `simple-english` hook. An instance whose configuration still names that hook fails on a gate the binary no longer serves.
- Read the writing style with `sdd method writing-style`. The documentation block in the project's `AGENTS.md` now routes to that command in one line, and no delivered gate judges prose against it.
- Keep `specs/SPEC-simple-english.md` where it is, or delete it. `sdd` no longer seeds that file, so an adopted copy is the project's own from this version on. Its eleven `simple-english:` rule IDs no longer resolve, so re-point any local citation of them.

No document converts on upgrade. A document converts the next time an author edits it, and nothing reports the ones that have not.

```bash
sdd upgrade --target . --dry-run
sdd upgrade --target .
```

### Added

- *(method)* Replace the prose gate with a writing style chapter ([#58](https://github.com/gubasso/spec-driven-docs/pull/58))

## [0.5.1](https://github.com/gubasso/spec-driven-docs/compare/v0.5.0...v0.5.1) - 2026-09-09

This version adds two rules and one gate, and it widens what an existing gate sees. An instance that upgrades has work to do in the same change:

- Give every `masked` or `monitoring` known-issue record a `checked:` ISO date, holding the date its upstream state was last confirmed. Every other state carries none. `ki-checked-date` holds it.
- Give every suppression that `suppression-names-its-case` now sees either a `KI-<slug>` case or an `sdd: permanent <reason>` marker, never both. The gate saw two markdown comment forms before. It now also sees Rust attributes, Python decorators and `noqa` comments, `shellcheck disable=`, `type: ignore`, `zizmor: ignore[`, and `eslint-disable`, each in the files the tool that honors it reads.

```bash
sdd upgrade --target . --dry-run
sdd upgrade --target .
```

### Added

- *(gates)* Date a record's last check and let a suppression state a permanent reason ([#55](https://github.com/gubasso/spec-driven-docs/pull/55))

## [0.5.0](https://github.com/gubasso/spec-driven-docs/compare/v0.4.14...v0.5.0) - 2026-09-07

This version carries the compatibility break that 0.4.14 shipped without marking. Upgrade an existing instance once:

```bash
sdd upgrade --target . --dry-run
sdd upgrade --target .
```

An instance installed before 0.4.14 records manifest schema 2, and 0.4.14 and later read schema 3. Every verb but `sdd upgrade` refuses the older record and names the upgrade. The migration preserves everything the record carried.

### Other

- *(release)* [**breaking**] Mark the manifest schema break in the version ([#50](https://github.com/gubasso/spec-driven-docs/pull/50))

## [0.4.14](https://github.com/gubasso/spec-driven-docs/compare/v0.4.13...v0.4.14) - 2026-09-07

### Added

- *(distribution)* Declare the plan zone and the docs scratch by variable ([#48](https://github.com/gubasso/spec-driven-docs/pull/48))

  The plan zone and the docs scratch became declared values. `sdd init --plan-zone` and `--docs-scratch` record them in the instance manifest, and `SDD_PLAN_ZONE` and `SDD_DOCS_SCRATCH` override the record. An omitted flag never clears a recorded value, and `none` clears one.

  The manifest schema moved from 2 to 3, so an older `sdd` asks for an upgrade rather than failing to parse. The new `spec-change-is-typed` gate replaces the shell command the `spec-to-code` seed carried, and no adopter edits a seeded spec to declare the zone any more.

## [0.4.13](https://github.com/gubasso/spec-driven-docs/compare/v0.4.12...v0.4.13) - 2026-09-06

### Other

- *(guides)* Rewrite the entry points and guides in Plain ([#46](https://github.com/gubasso/spec-driven-docs/pull/46))

## [0.4.12](https://github.com/gubasso/spec-driven-docs/compare/v0.4.11...v0.4.12) - 2026-09-06

### Other

- *(skills)* Rewrite the skills and shared gates in Plain ([#43](https://github.com/gubasso/spec-driven-docs/pull/43))

## [0.4.11](https://github.com/gubasso/spec-driven-docs/compare/v0.4.10...v0.4.11) - 2026-09-06

### Other

- *(method)* Rewrite the last five method chapters in Plain ([#41](https://github.com/gubasso/spec-driven-docs/pull/41))

## [0.4.10](https://github.com/gubasso/spec-driven-docs/compare/v0.4.9...v0.4.10) - 2026-09-06

### Other

- *(method)* Rewrite the second five method chapters in Plain ([#39](https://github.com/gubasso/spec-driven-docs/pull/39))

## [0.4.9](https://github.com/gubasso/spec-driven-docs/compare/v0.4.8...v0.4.9) - 2026-09-06

### Other

- *(method)* Rewrite the first five method chapters in Plain ([#37](https://github.com/gubasso/spec-driven-docs/pull/37))

## [0.4.8](https://github.com/gubasso/spec-driven-docs/compare/v0.4.7...v0.4.8) - 2026-09-06

### Other

- *(specs)* Rewrite the specifications in Plain ([#35](https://github.com/gubasso/spec-driven-docs/pull/35))

## [0.4.7](https://github.com/gubasso/spec-driven-docs/compare/v0.4.6...v0.4.7) - 2026-09-06

### Other

- *(templates)* Rewrite the templates in Plain ([#32](https://github.com/gubasso/spec-driven-docs/pull/32))

## [0.4.6](https://github.com/gubasso/spec-driven-docs/compare/v0.4.5...v0.4.6) - 2026-09-05

### Added

- *(distribution)* Default to SimpleEnglish and track its upstream ([#30](https://github.com/gubasso/spec-driven-docs/pull/30))

## [0.4.5](https://github.com/gubasso/spec-driven-docs/compare/v0.4.4...v0.4.5) - 2026-09-05

### Added

- *(skills)* Route the migration skill and gate what the operator owns ([#28](https://github.com/gubasso/spec-driven-docs/pull/28))

## [0.4.4](https://github.com/gubasso/spec-driven-docs/compare/v0.4.3...v0.4.4) - 2026-09-05

### Added

- *(distribution)* Package for Nix and adopt the devshell pin ([#26](https://github.com/gubasso/spec-driven-docs/pull/26))

### Fixed

- *(release)* Anchor the pin matcher to the assignment and fail closed ([#21](https://github.com/gubasso/spec-driven-docs/pull/21))
- *(release)* Close the review findings on the rk pin bump ([#19](https://github.com/gubasso/spec-driven-docs/pull/19))

## [0.4.3](https://github.com/gubasso/spec-driven-docs/compare/v0.4.2...v0.4.3) - 2026-09-04

### Added

- *(specs)* Split a known-issue record into two governed axes ([#15](https://github.com/gubasso/spec-driven-docs/pull/15))

### Fixed

- *(distribution)* Close two blind spots in the canon layout checks ([#17](https://github.com/gubasso/spec-driven-docs/pull/17))

## [0.4.2](https://github.com/gubasso/spec-driven-docs/compare/v0.4.1...v0.4.2) - 2026-09-03

### Other

- *(deps)* Pin rk in the devshell and keep it current

## [0.4.1](https://github.com/gubasso/spec-driven-docs/compare/v0.4.0...v0.4.1) - 2026-09-03

### Added

- *(distribution)* Classify the target and land the migration workflow ([#12](https://github.com/gubasso/spec-driven-docs/pull/12))
- *(distribution)* Land the pre-flight gate and sdd doctor ([#10](https://github.com/gubasso/spec-driven-docs/pull/10))

## [0.4.0](https://github.com/gubasso/spec-driven-docs/compare/v0.3.2...v0.4.0) - 2026-09-02

### Added

- *(specs)* Bind the guides document class and land it in instances
- *(skills)* Gate every skill on plan, validate, then execute
- *(docs-foundations)* [**breaking**] Make self-containment a rule instances run
- *(distribution/skills)* [**breaking**] Give every skill one owner
- *(distribution/skills)* Record what a skill install wrote
- *(distribution)* [**breaking**] Seed only rules the adopting project can run
- *(distribution)* Enforce agnosticism to the planning tool

### Fixed

- *(skill-shared/plan-gate)* Make the --no-plan path executable

### Other

- *(release)* Land the release-kit trunk convention ([#7](https://github.com/gubasso/spec-driven-docs/pull/7))
- *(release)* Check the canon record and block against their sources
- *(release)* [**breaking**] Serve instances, not remote consumers

## [0.3.2](https://github.com/gubasso/spec-driven-docs/compare/v0.3.1...v0.3.2) - 2026-08-26

### Fixed

- *(release)* Check the changelog while it can still be corrected
- *(lint)* Let dprint pass when every changed file is exempt
- *(release)* Let cargo-dist own the GitHub release
- *(lint)* Stop link-checking the generated changelog
- *(release)* Make the verify step able to pass

## [0.3.1](https://github.com/gubasso/spec-driven-docs/compare/v0.3.0...v0.3.1) - 2026-08-26

### Added

- *(release)* Cut the release from master

### Fixed

- *(release)* Pin the release gate to the release commit
- *(release)* Keep an unattributed commit from wedging the gate

## [0.3.0](https://github.com/gubasso/spec-driven-docs/compare/v0.2.0...v0.3.0) - 2026-08-26

### Added

- *(skills)* Add sdd skill uninstall and thin the just recipe
- *(skills)* Ship cross-agent skills in the binary

### Fixed

- *(gates)* Exempt the generated changelog from the prose gate
- *(links)* Repair the dead StrictDoc link and quiet lychee

### Other

- *(skills)* [**breaking**] Rename the shipped skills for an obvious split
