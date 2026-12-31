# Staging Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`staging:the-operator-owns-acquisition` — The operator owns acquisition](#stagingthe-operator-owns-acquisition--the-operator-owns-acquisition)
  - [`staging:a-stage-writes-only-the-stage` — A stage writes only the stage](#staginga-stage-writes-only-the-stage--a-stage-writes-only-the-stage)
  - [`staging:a-stage-carries-the-whole-candidate` — A stage carries the whole candidate](#staginga-stage-carries-the-whole-candidate--a-stage-carries-the-whole-candidate)
  - [`staging:production-reads-no-staged-byte` — Production reads no staged byte](#stagingproduction-reads-no-staged-byte--production-reads-no-staged-byte)
  - [`staging:a-stage-takes-the-recorded-choices` — A stage takes the recorded choices](#staginga-stage-takes-the-recorded-choices--a-stage-takes-the-recorded-choices)
  - [`staging:a-landing-takes-the-choices-its-stage-recorded` — A landing takes the choices its stage recorded](#staginga-landing-takes-the-choices-its-stage-recorded--a-landing-takes-the-choices-its-stage-recorded)
  - [`staging:compare-reports-every-destination-the-stage-carries` — Compare reports every destination the stage carries](#stagingcompare-reports-every-destination-the-stage-carries--compare-reports-every-destination-the-stage-carries)
  - [`staging:a-replacement-keeps-the-bytes-it-replaces` — A replacement keeps the bytes it replaces](#staginga-replacement-keeps-the-bytes-it-replaces--a-replacement-keeps-the-bytes-it-replaces)
  - [`staging:an-upgrade-lists-every-retired-citation-first` — An upgrade lists every retired citation first](#stagingan-upgrade-lists-every-retired-citation-first--an-upgrade-lists-every-retired-citation-first)
  - [`staging:an-upgrade-from-an-older-release-names-the-skill-route` — An upgrade from an older release names the skill route](#stagingan-upgrade-from-an-older-release-names-the-skill-route--an-upgrade-from-an-older-release-names-the-skill-route)
  - [`staging:a-stage-persists-until-it-is-cleaned` — A stage persists until it is cleaned](#staginga-stage-persists-until-it-is-cleaned--a-stage-persists-until-it-is-cleaned)
  - [`staging:the-manifest-attributes-every-refresh` — The manifest attributes every refresh](#stagingthe-manifest-attributes-every-refresh--the-manifest-attributes-every-refresh)
  - [`staging:a-landing-retires-or-drops-what-it-stops-landing` — A landing retires or drops what it stops landing](#staginga-landing-retires-or-drops-what-it-stops-landing--a-landing-retires-or-drops-what-it-stops-landing)
  - [`staging:an-unattributed-collision-refuses-first` — An unattributed collision refuses first](#stagingan-unattributed-collision-refuses-first--an-unattributed-collision-refuses-first)
  - [`staging:the-manifest-is-written-last` — The manifest is written last](#stagingthe-manifest-is-written-last--the-manifest-is-written-last)
  - [`staging:one-writer-holds-the-target` — One writer holds the target](#stagingone-writer-holds-the-target--one-writer-holds-the-target)
  - [`staging:every-path-stays-under-the-target` — Every path stays under the target](#stagingevery-path-stays-under-the-target--every-path-stays-under-the-target)
  - [`staging:a-partial-failure-reports-what-it-completed` — A partial failure reports what it completed](#staginga-partial-failure-reports-what-it-completed--a-partial-failure-reports-what-it-completed)
  - [`staging:one-documentation-root-serves-the-run` — One documentation root serves the run](#stagingone-documentation-root-serves-the-run--one-documentation-root-serves-the-run)
  - [`staging:a-seed-lands-rendered-for-its-root` — A seed lands rendered for its root](#staginga-seed-lands-rendered-for-its-root--a-seed-lands-rendered-for-its-root)
- [Unenforced](#unenforced)

<!--TOC-->

## Purpose

Rules governing how the installed binary renders a candidate, how an agent inspects that candidate in a stage, and how production landing writes into a target. The candidate is the one version the running binary carries. The stage is a persistent directory of evidence the agent reads and production never does. No instance adopts this spec: its subject is the binary, so an instance holding these rules holds obligations it cannot violate and verifications it cannot run. What a project owes its own installation is stated in `SPEC-instance.md`. The ownership classes and the skill payload are stated in `SPEC-distribution.md`.

## Requirements

### `staging:the-operator-owns-acquisition` — The operator owns acquisition

Every landing verb MUST render the canon compiled into the running binary, and the operator MUST select and install the version they want before they run it.

Acquisition is a project-manager act. A landing verb that resolves, fetches, or installs another release would own two jobs, and the second one is the one the operator's own tooling already does.

#### Scenario: An operator wants a target landed at an older release

- GIVEN an operator who wants the shape release 0.8.0 lands
- WHEN they look for a selector on `sdd init` or `sdd upgrade`
- THEN there is none, and they install that release and run its own binary, because the release is the only honest witness of what it lands

Verify: `cargo nextest run -E 'test(no_landing_verb_offers_a_release_selector) + test(no_landing_verb_takes_a_release) + test(only_the_candidate_renders_the_bytes_a_landing_writes) + test(any_older_version_upgrades_mechanically) + test(the_provision_task_offers_each_method_and_records_the_answer)'`

### `staging:a-stage-writes-only-the-stage` — A stage writes only the stage

`sdd stage` MUST read the target and write nothing outside the stage directory it reports.

The stage path comes from the request, then the automation base the environment declares, then a default beneath this tool's own state root. The first of those that resolves wins, and the report names the one in force.

#### Scenario: A stage runs against a target holding an instance

- GIVEN a target carrying an installed instance and uncommitted edits
- WHEN `sdd stage --target .` runs
- THEN every target byte is unchanged and the stage holds the candidate, because staging exists to be compared against a target rather than to alter one

Verify: `cargo nextest run -E 'binary(cmd_stage)'`

### `staging:a-stage-carries-the-whole-candidate` — A stage carries the whole candidate

A stage MUST hold every instance destination the candidate would land, the canon references of the exact installed version, and a receipt naming the candidate version, the resolved configuration, and the destinations it rendered.

The candidate a stage renders takes the same choices the landing will: the profile, the documentation root, the documentation scratch, the reserved paths, and the writing-style selection. A stage rendered under other choices is evidence about a candidate nobody is going to write.

The canon references are every payload root the binary carries that an adopting project reads while it migrates, plus this version's release notes. A skill is copied as the package an agent resolves rather than as the authored tree, because a skill names its own supporting files relative to its own root.

#### Scenario: An agent prepares a migration

- GIVEN a stage written against a target the agent has not yet landed
- WHEN the agent compares a destination in the stage against the file in the target
- THEN the comparison is complete for every destination, because a partial stage sends the agent back to the payload it was meant to replace

Verify: `cargo nextest run -E 'binary(cmd_stage)'`

### `staging:production-reads-no-staged-byte` — Production reads no staged byte

A landing MUST render the candidate again from the binary's own sources, and MUST read no byte of a stage but the choices its receipt records.

A stage is evidence for a reader. Bytes that reach production through a stage make the stage a cache, and a stale cache lands a version nobody chose. The choices a receipt records are not bytes a landing writes: they are the answers the operator gave once, at the stage, so the landing and the stage cannot disagree about them.

#### Scenario: An operator applies what the agent inspected

- GIVEN a completed stage whose artifacts nobody can read, and a landing to run
- WHEN the operator runs `sdd upgrade`, with or without `--stage` naming that stage
- THEN the landing renders the candidate again from the binary, and the stage is still there afterwards to compare against

Verify: `cargo nextest run -E 'binary(cmd_stage) + binary(cmd_upgrade)'`

### `staging:a-stage-takes-the-recorded-choices` — A stage takes the recorded choices

Where the target carries an instance, `sdd stage` MUST project the profile, the documentation scratch, the writing style, and the reserved paths the instance records, and MUST refuse a `--profile` that differs from the recorded one.

A stage over an instance is evidence for that instance's next landing. A profile change moves the documentation root, which is a migration somebody asks for by name, never an upgrade's candidate.

#### Scenario: A knowledge-base instance is staged with no flag

- GIVEN an instance that records the `knowledge-base` profile
- WHEN `sdd stage --target .` runs, and then `sdd stage --target . --profile codebase`
- THEN the first stages a `knowledge-base` candidate, and the second refuses naming both profiles

Verify: `cargo nextest run -E 'binary(cmd_stage)'`

### `staging:a-landing-takes-the-choices-its-stage-recorded` — A landing takes the choices its stage recorded

Where `sdd init` or `sdd upgrade` names a stage with `--stage`, the landing MUST take the profile, the documentation scratch, the writing style, and the reserved paths from that stage's receipt, MUST refuse a flag that sets one of them, and MUST refuse a receipt another release wrote or a receipt for another target.

The operator states each choice once, at the stage, so the bytes the landing writes are the bytes the stage showed. A receipt is ordinary JSON, so it authorizes choices and never bytes.

#### Scenario: A stage from an older binary meets a newer one

- GIVEN a stage rendered by an older `sdd`, and a newer `sdd` installed since
- WHEN `sdd init --stage <root> --apply` runs
- THEN it refuses naming both versions, writes nothing, and the operator stages again

Verify: `cargo nextest run -E 'binary(cmd_init) + binary(cmd_upgrade)'`

### `staging:compare-reports-every-destination-the-stage-carries` — Compare reports every destination the stage carries

`sdd stage compare <root>` MUST report one row per destination the stage carries and one per recorded managed file the candidate retires or drops, each with its state, its ownership, and, where the bytes differ, retire, or drop, its provenance, and MUST judge the record half with the check the landing refuses on. The state is `equal`, `absent`, `differs`, `retired`, or `dropped`, and `sdd stage compare --json` declares `sdd.stage-compare/2`. The ownership is `managed`, `integration`, or `adopted`, and a marked region is compared by its own bytes. The provenance is `attributed` where the record vouches for the bytes and the history touches the path, `reduced` where one of the two holds, and `unknown` where neither does. Where Git is absent or the target is no repository, the report states why the history half is missing. Each row also carries `replaceable`, true only where the verb that lands the stage accepts the path in `--replace`, judged by the check `sdd upgrade` applies to each name: the path is a conflict that verb lists, and the landing can write it. It is false on every other row, and on every row before an instance exists, because `sdd init` takes no name. The report also lists in `refused_packages` every skill package folder the landing refuses, by the one check `distribution:an-unattributed-skill-folder-is-never-replaced` states.

#### Scenario: A landing follows a comparison

- GIVEN a stage, a target with one edited managed file, and a comparison
- WHEN the landing runs against the same target
- THEN it refuses exactly the rows the comparison reported as unvouched, and after a landing with the conflict resolved, every managed and integration row reads `equal`

Verify: `cargo nextest run -E 'binary(cmd_stage)'`

### `staging:a-replacement-keeps-the-bytes-it-replaces` — A replacement keeps the bytes it replaces

Where `sdd upgrade --replace <path>` names a conflict, the upgrade MUST save the bytes the target holds there before its first write, MUST report where, MUST refuse while any conflict it was not given remains, and MUST refuse a name that is no conflict.

The copy goes to `replaced/<path>` under the docs scratch the instance declares, or under a snapshot directory beneath the state root where none is declared, and never into a stage. A copy already there with other bytes refuses rather than being overwritten, so no byte is lost.

#### Scenario: An operator keeps one edit and discards another

- GIVEN two edited managed files, one named with `--replace`
- WHEN `sdd upgrade --replace <path>` runs
- THEN it refuses naming the other, writes nothing, and a second run naming both saves each before it replaces it

Verify: `cargo nextest run -E 'binary(cmd_upgrade)'`

### `staging:an-upgrade-lists-every-retired-citation-first` — An upgrade lists every retired citation first

`sdd upgrade --dry-run` MUST list every citation of a rule ID in a domain this binary defines that this binary no longer defines, by file and line, before any write.

A rule heading is a definition and is not listed. A decision record is read on its `Enforced by` paragraph alone, every line it wraps onto included, and a record whose status says another record superseded it is not read at all, as the citation gate exempts it, a file this tool manages is about to be replaced, and the changelog is history, so none of those is listed. A rule the instance's own specs define is live, even where this binary once retired a rule of the same name, so a citation of it is not listed. Re-pointing a citation stays the author's, because the tool cannot know which rule the author meant.

#### Scenario: A guide cites a rule the new release retired

- GIVEN a guide citing a rule ID the installed release no longer defines
- WHEN `sdd upgrade --dry-run --json` runs
- THEN `retired_citations` names the guide, the line, and the ID, and nothing is written

#### Scenario: A superseded record cites a rule the new release retired

- GIVEN a decision record whose status reads `Superseded by` and whose `Enforced by` paragraph cites a retired rule ID
- WHEN `sdd upgrade --dry-run --json` runs
- THEN `retired_citations` names no line of that record, because a record is not revised and its successor carries what binds

Verify: `cargo nextest run -E 'binary(cmd_upgrade) | test(retired_citation)'`

### `staging:an-upgrade-from-an-older-release-names-the-skill-route` — An upgrade from an older release names the skill route

Where the record is older than the binary, `sdd upgrade` MUST print the moved text of `setup:a-pin-move-names-the-skill-route` as its first line, with or without `--dry-run`, and `--json` MUST carry it in `next`. An upgrade of a record at the binary's own version MUST print no moved text.

`sdd upgrade` alone keeps the old bytes of every adopted spec and runs none of the migrations that the sdd-setup skill carries, so its first line sends the reader to that skill.

#### Scenario: An upgrade follows a pin move

- GIVEN an instance recorded at an older release than the binary
- WHEN `sdd upgrade --dry-run --json` runs
- THEN the first line is the moved text and `next` carries it, while an upgrade of an instance at the binary's version prints neither

Verify: `cargo nextest run -E 'binary(cmd_upgrade)'`

### `staging:a-stage-persists-until-it-is-cleaned` — A stage persists until it is cleaned

A stage MUST survive every check, landing, and verification that follows it, and only `sdd stage clean` MUST remove it, refusing where the path it was given is not a stage this tool wrote.

#### Scenario: A landing follows the stage that informed it

- GIVEN a stage and a successful `sdd upgrade --apply`
- WHEN the operator verifies the landed target
- THEN the stage is still readable, because the comparison an operator wants most is the one after the landing

Verify: `cargo nextest run -E 'binary(cmd_stage)'`

### `staging:the-manifest-attributes-every-refresh` — The manifest attributes every refresh

A landing MUST refresh a whole file or a marked region only where the instance manifest attributes it to this tool, and MUST leave adopted specs, decision records, policy, debt, project prose, and seeded state to the project. Where an adopted file holds bytes the record does not, one `sdd upgrade` MUST keep and record them, at the binary's own version too, and `sdd status` MUST classify the target `drift` until a landing does.

#### Scenario: An upgrade meets an adopted spec the project has rewritten

- GIVEN an instance whose adopted spec carries the project's own requirements
- WHEN `sdd upgrade --apply` runs
- THEN the adopted spec is untouched and the managed files are refreshed, because the manifest records which of the two this tool wrote, and the record holds the spec's bytes, so `sdd verify` reports no drift after one run

Verify: `cargo nextest run -E 'binary(cmd_upgrade)'`

### `staging:a-landing-retires-or-drops-what-it-stops-landing` — A landing retires or drops what it stops landing

Where the record names a managed file that the candidate no longer lands, the landing MUST delete it where its bytes match the recorded digest, wherever it lies beneath the target. It MUST otherwise leave the file on disk, drop it from the record, and go on, and the file MUST NOT be a conflict. `sdd upgrade --dry-run`, `sdd stage`, and `sdd stage compare` MUST name each such file as `retired` or `dropped` before the apply, by the sort the landing runs. The recorded bytes authorize a deletion, never the path alone. An edited file, an unreadable one, and one reached through a link stay, so no edit is lost and no deletion follows a link. A dropped file is the project's from that landing. Where it is the `SKILL.md` of a skill package, the landing notes that it still loads, because the record forgets it in the same write. A directory that a deletion empties goes only inside `.spec-driven-docs/` and the skill roots.

#### Scenario: A release stops landing two managed files, one edited

- GIVEN an instance whose record names two managed files outside the instance directory that the new release does not land, one edited since
- WHEN `sdd upgrade --dry-run` runs, then `sdd upgrade`
- THEN the preview names one `retired` and one `dropped`, and the upgrade deletes the unedited file, keeps the edited one, drops both from the record, and exits 0

Verify: `cargo nextest run -E 'binary(cmd_upgrade) + binary(cmd_stage)'`

### `staging:an-unattributed-collision-refuses-first` — An unattributed collision refuses first

Where a destination holds a whole file the manifest does not attribute, the landing MUST refuse before its first write, naming every such destination in one run.

Missing provenance routes to agent-guided best effort. It never becomes automatic permission, because the file this tool cannot account for is exactly the file somebody else wrote.

#### Scenario: A target carries a managed destination from an unrecorded landing

- GIVEN a destination whose bytes no manifest entry vouches for
- WHEN `sdd init --apply` runs
- THEN it refuses naming that destination, writes no file, and routes the operator to the setup skill

Verify: `cargo nextest run -E 'binary(cmd_init)'`

### `staging:the-manifest-is-written-last` — The manifest is written last

A landing MUST write the instance manifest after every destination it landed, and that record MUST carry the producer version, the resolved configuration, each destination with its class or placement, and each current digest.

A record that describes a landing which did not finish is worse than no record, so the record is the last thing a successful run writes. Fields that exist only to compare one release against another leave the record with the engine that compared them.

#### Scenario: A landing fails after some destinations are written

- GIVEN a run that cannot write its last destination
- WHEN the failure is reported
- THEN the previous manifest is still in place, so the next run reads the state that was actually recorded rather than a half-written claim

Verify: `cargo nextest run -E 'test(a_landing_writes_every_destination_and_the_record_last) + test(an_upgrade_that_stops_partway_reports_what_it_completed) + test(the_record_identifies_every_landed_file)'`

### `staging:one-writer-holds-the-target` — One writer holds the target

A landing MUST take one exclusive lock on the target before it reads the bytes it will write from, MUST hold it for the whole run, and MUST refuse at once naming the holder where another process holds it.

The lock precedes the observation the run acts on, so the bytes a marked region splices into cannot move between the read and the write. A report computed before the lock, such as the drift a verb prints before it decides to land, is advice rather than authority: the writer re-checks under the lock and refuses there. The lock bounds cooperating processes and nothing else.

#### Scenario: Two landings start against one target

- GIVEN a landing already running against a target
- WHEN a second `sdd upgrade --apply` starts against the same target
- THEN the second refuses naming the holder, because two writers interleaving on one tree produce a state neither of them recorded

Verify: `cargo nextest run -E 'test(a_landing_refuses_a_target_another_process_holds) + test(a_second_holder_is_refused_with_the_first_named) + test(two_targets_take_two_locks_and_neither_names_a_directory)'`, and a reviewer confirms that a landing takes the lock before it reads the target, and holds it for the whole run

### `staging:every-path-stays-under-the-target` — Every path stays under the target

Every path a landing writes MUST resolve beneath the target directory, checked component by component without following a link, and MUST be re-checked immediately before the write it guards. A replacement MUST happen in the directory of the file it replaces.

A link, a parent traversal, and an absolute destination each refuse the run. The re-check is what bounds the window between the decision and the write. It is a narrow window and not a closed one: this tool names no guarantee against an actor that can swap a component inside it, because a pathname check on a tree somebody else can rewrite is not a proof.

#### Scenario: A destination resolves outside the target

- GIVEN a destination that reaches outside the opened target through a link
- WHEN the landing reaches that destination
- THEN it refuses naming the path, because a tool that writes outside the tree it was pointed at has no boundary at all

Verify: `cargo nextest run -E 'test(a_destination_reached_through_a_link_refuses) + test(a_destination_outside_the_target_refuses) + test(a_staged_file_sits_beside_its_destination_and_lands_by_rename)'`, and a reviewer confirms that the landing checks the path again immediately before each write and each deletion

### `staging:a-partial-failure-reports-what-it-completed` — A partial failure reports what it completed

Where a landing fails partway, it MUST report every path it observed itself complete, MUST leave the previous manifest in place, and MUST name the rerun that finishes the work.

A reported rename failure is re-observed before it is believed, because a remote filesystem may have completed the rename it reported as failed. This tool states no universal filesystem atomicity and no all-or-nothing guarantee. What a partial run leaves is whole files, the previous record, a visible Git diff, and a command that runs again. Where the run began a skill package folder that no record attributes, `distribution:an-unattributed-skill-folder-is-never-replaced` refuses that folder on the rerun, so the report names the folder to move aside first.

#### Scenario: A landing loses permission halfway through

- GIVEN a target whose later destination cannot be written
- WHEN the landing reaches it
- THEN the report names the completed paths and the failing one, and the operator reads the rest from the Git diff

Verify: `cargo nextest run -E 'test(an_upgrade_that_stops_partway_reports_what_it_completed) + test(a_first_landing_that_stops_partway_names_the_folder_the_rerun_refuses)'`

### `staging:one-documentation-root-serves-the-run` — One documentation root serves the run

The resolved documentation root the candidate will record MUST be the root that budget discovery measures, that the projection lands into, and that the delivered gate configuration declares.

#### Scenario: A project moves its documentation root during an upgrade

- GIVEN an instance recording an older root and a request that resolves a new one
- WHEN `sdd upgrade --apply` runs
- THEN findings, projection, and the landed declaration all name the new root, because a run that measures one root and configures another reports about a tree it did not write

Verify: `cargo nextest run -E 'binary(cmd_upgrade) + binary(cmd_status)'`

### `staging:a-seed-lands-rendered-for-its-root` — A seed lands rendered for its root

The candidate MUST substitute the resolved documentation root for every root placeholder in an adopted seed's content and destination, and MUST record the rendered bytes as the seed's baseline.

A seed is copied once, so the landing is the one moment that knows the root it names. The rendering never rewrites an adopted file that already exists, because `distribution:the-declaration-is-seeded-once-and-then-owned` gives those bytes to the project.

#### Scenario: A codebase instance receives the tracking registry

- GIVEN a codebase profile whose documentation root is `docs`
- WHEN `sdd init --apply` lands the tracking template
- THEN its example names `docs/reference/model-pricing.md` and the record's baseline is the digest of those bytes, because an example naming a root the instance does not have fails the gate that judges it

Verify: `cargo nextest run -E 'binary(cmd_landed_tree) + binary(cmd_policy)'`

## Unenforced

No command decides these rules, or a command decides only part of each. A reviewer confirms the rest.

| Rule                                        | Reviewer confirms                                                                   |
| ------------------------------------------- | ----------------------------------------------------------------------------------- |
| `staging:one-writer-holds-the-target`       | A landing takes the lock before it reads the target, and holds it for the whole run |
| `staging:every-path-stays-under-the-target` | The landing checks the path again immediately before each write and each deletion   |
