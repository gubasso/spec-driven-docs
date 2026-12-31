# Landing

How a target moves from what it is to what the installed release says it should be. The subject is one repository and one version: the one the operator installed. Migrating a corpus onto the method is the question of [Migration](./migration.md). Installing and owning the files is the question of the [instance guide](../instance/README.md). This chapter owns what every landing shares: one candidate, one comparison, one write.

## The candidate is the version you installed

A candidate is what the running binary would put in a target. It is rendered from the binary's own embedded sources, and from nothing else. There is no selector, because acquisition belongs to the project manager the operator already runs: to land the shape release 0.8.0 lands, install release 0.8.0 and run it.

That is the whole acquisition rule, and it buys the thing a cross-release engine could never prove. A release is the only honest witness of what it lands, so the binary that renders a candidate is the binary that published it.

## One projection owns every byte

The projection is a pure function. It takes the resolved profile, the documentation root, the recorded values a landing carries forward, and the evidence the caller read from the target. It returns an ordered list of destinations, each with its complete bytes, its ownership, its placement, and the source that produced it, plus the record that describes them.

It reads no filesystem, no clock, and no network. Observation happens before the call and arrives as values, which is why a stage and a production run that observed the same target render the same bytes.

## The stage is evidence, never input

`sdd stage` writes that candidate into a directory beside the target. It holds every destination under `artifacts/`, the installed version's own method, specs, templates and skills under `reference/`, and a receipt naming what it rendered.

The stage is for reading. Production renders the candidate again from scratch and accepts no staged byte, because bytes that reached production through a stage would make the stage a cache, and a stale cache lands a version nobody chose. What a landing may take from a stage is the choices its receipt records: `sdd init --stage <root>` and `sdd upgrade --stage <root>` land the profile, docs scratch, writing style, and reserved paths the stage was rendered with, and refuse a receipt another release or another target wrote. Over an instance, `sdd stage` itself takes the recorded choices, so the stage describes that instance's next landing.

`sdd stage compare <root>` reads the stage against the target, one row per destination: whether the target holds the staged bytes, who owns the destination, and, where the two differ, its provenance. The record half of the provenance is the attribution check a landing refuses on, and the history half is whether any commit touched the path. Before a landing, the rows that differ with reduced or unknown provenance are the decisions an operator owes. After it, every managed and integration row reads `equal`, which is the proof the landing wrote what the stage showed.

The stage survives the landing it informed, so the comparison an operator wants most, the one after the write, is the one they can still make. Only `sdd stage clean` removes it.

## The classifications

A classification is read from the target and never from the verb the operator typed. `sdd status --json` reports it as `classification`, and every front reads the same rule. Seven values cover it.

- `setup`: no instance and nothing durable written.
- `migration`: no instance and a settled corpus in a recognized home, or a migration the declaration holds open, whatever the files beneath it show.
- `needs-decision`: no instance, and documents outside any recognized home. The operator names where they belong before anything lands.
- `upgrade`: an instance older than the installed version.
- `drift`: an instance at that version whose files have moved.
- `current`: an instance at that version with nothing to do.
- `invalid`: a record that reads and a declaration that does not, or a record naming a destination no operation may name.

A record that does not parse at all is a command error, exit 65, rather than a report. An unreadable target is a command error rather than a guessed landing. Absence and unreadability are different facts, and a tool that reports the second as the first lands seeds over something it never read.

## What decides before the first write

A landing settles everything it can refuse on before a byte moves.

- Containment. Every destination resolves beneath the opened target, checked component by component without following a link. A link, a parent traversal, or an absolute path refuses the run.
- Attribution. A whole file this tool would own must be one the record accounts for. A destination holding bytes nothing vouches for refuses the run and names it, because that file is exactly the one somebody else wrote.
- The lock. One writer holds a target for the whole run, and a second refuses at once naming the holder.

Missing provenance routes to the agent, never to an automatic overwrite. The setup skill owns that judgment, and [Migration](./migration.md) owns the procedure.

## What a landing writes, and in what order

Each destination is replaced in its own directory, one at a time, and the record is written last. Until the record lands, the previous one still describes the target, which is what the next run reads.

A managed file the release no longer lands is retired or dropped, wherever it lies beneath the target. It is retired, and deleted, where its bytes are the ones the record vouches for. Otherwise it is dropped: it stays on disk, leaves the record, and is the project's from that landing. An edited file, an unreadable one, and one reached through a link are all dropped, so a deletion never loses an edit and never follows a link. `sdd upgrade --dry-run`, `sdd stage`, and `sdd stage compare` name each `retired` and each `dropped` file before the apply. An adopted file a release stops seeding stays: the project owns it from the moment it lands, and a version moving is not permission to take it back.

## Honest failure

There is no journal, no rollback, and no stored result. A run that stops partway leaves whole files, the previous record, a visible Git diff, and a command that runs again. It names the destination it stopped at and the destinations that hold candidate bytes, and running it again finishes the rest. Where the run began a skill folder that no record attributes, it names that folder, and the rerun works after you move the folder aside.

This tool claims no universal filesystem atomicity and no all-or-nothing guarantee. What it claims is that every file is whole at every moment, that the record never describes a landing which did not finish, and that a rerun is safe.

## The fronts

| Verb                | Serves                    | Writes           |
| ------------------- | ------------------------- | ---------------- |
| `sdd stage`         | every classification      | the stage only   |
| `sdd init`          | setup                     | the destinations |
| `sdd upgrade`       | upgrade, drift, current   | the destinations |
| `sdd assess`        | every classification      | nothing          |
| `sdd status`        | every classification      | nothing          |
| `sdd stage compare` | one stage this tool wrote | nothing          |
| `sdd stage clean`   | one stage this tool wrote | nothing else     |

A front refuses a classification it does not serve, naming what the target turned out to be and what serves it. `sdd init` refuses a settled corpus with no instance, because landing seeds there starts a second convention beside the first, and it refuses documents with no recognized home until the operator names one. `sdd upgrade` refuses an absent instance. Neither widens its own scope, because a front that did would be the classification lying about the target.

`sdd status` reports. A version gap it prints is a fact about the target, not work anybody approved. It also lists what a release that stored plans left under the state and cache roots, by exact path, and whether it still binds a run: no verb of this release acts on that state, an unfinished run is finished or abandoned with the older binary, and removing the rest is the operator's. Where the instance is newer than the binary, the classification is `null`, because an older binary cannot judge a record a newer release wrote.

## The three reconciliations

None of the three is a single verb, and each has its own shape.

Managed drift. A managed file is a byte-for-byte projection, so an edit is a conflict rather than a preference. The landing refuses and names it, and the stage carries the candidate's bytes to compare against. Resolve it by name: `sdd upgrade --replace <path>` saves the edited bytes under the docs scratch, or under the state root where none is declared, then overwrites exactly that file, and every conflict not named still refuses. Keeping the edit means porting it from the saved copy into a file the project owns. Never widen the landing to keep the edit, because a managed file that keeps one is no longer managed. A managed file the release no longer lands is no conflict, because no landing overwrites it. An unedited one is deleted, and an edited one is dropped and kept as the project's. Where a dropped file is the `SKILL.md` of a skill package, it still loads as a skill, and the landing says so. That landing is the only moment this tool can tell, because the record forgets the file in the same write. After it, no `sdd verify` or `sdd status` check names the file.

Adopted drift. An adopted file is seeded once and owned locally, and the record holds both the landed bytes and the upstream baseline. An edit is kept and the baseline moves. One `sdd upgrade` records it, at the installed version too, and `sdd status` classifies the target `drift` until a landing does. This is the ownership working, not a defect to fix.

A retired rule ID. A release that retires a rule leaves every citation of it dangling. `sdd upgrade --dry-run` lists each citation by file and line before anything is written, the changelog names the retirement, the operator re-points the citations, and the decision-record citation gate fails until they are re-pointed. This tool never rewrites a citation, because it cannot know which replacement the author meant.

## What a landing is not

A profile change or a documentation-root move is a named migration, not a consequence of a new version arriving. An operator asks for it deliberately, and the one resolved root serves the whole run: the root the candidate records is the root budget discovery measures and the landed gate configuration reads.

A migration's registry is written by the `sdd migrate` verbs alone, into a workspace under this tool's state root. [Migration](./migration.md) owns the registry's shape.

### Move the documentation root

The profile picks the root: `codebase` uses `docs/`, and `knowledge-base` uses `_docs/`. A landed instance refuses another profile, so a move from `_docs/` to `docs/` lands the instance again. The documents and the declaration stay the project's.

Before you start, make sure that:

- no other branch is open, because it still names the old path
- the working tree is clean
- `sdd verify` and `prek run --all-files` pass

Put all the steps into one commit.

1. Note the value of `docs_scratch` in `.spec-driven-docs/manifest.json`. An instance with no docs scratch has no such line.
2. Run `git mv _docs docs`. If `docs/` exists, move each entry of `_docs/` into it instead, the hidden files too. Merge a file that both folders hold, such as `README.md`. After this step, `_docs/` does not exist.
3. Delete `.spec-driven-docs/manifest.json`, and `.spec-driven-docs/debt.yaml` where it exists. Keep `config.yaml`, which holds the reserved paths, the gate filters, and the writing style. `sdd status` then prints `classification: migration`.
4. Delete the folders `sdd-setup` and `sdd-write-docs` in `.claude/skills/` and `.agents/skills/`. The landing writes them again, and it refuses a skill folder that no record names.
5. Change `_docs` to `docs` in each line that `git grep -n '_docs'` prints, in `config.yaml` and the managed blocks too. Keep the old path in history, such as decision records, and in the commands of adopted specs that name both roots. A second search prints only those lines.
6. Land the instance. Leave out `--docs-scratch` if step 1 found no value:

   ```sh
   sdd init --target "$PWD" --profile codebase --docs-scratch <path> --incremental --apply
   ```

   The landing writes a new record, and it measures the budget debt again. If it refuses `.pre-commit-config.yaml` or `AGENTS.md`, delete the managed block in that file and run the command again.
7. Run `git add -A`, then read `git diff --cached -M HEAD`. In the specs, the declaration, and the hook configuration, only the path differs.
8. Run `sdd verify`, then `prek run --all-files`. Both pass. If `relative-links` names a link, correct it and run both again.

The new record does not name the markdownlint configuration at the repository root, because the landing found one there. The linter still reads that file, and the project owns it.

## One name, two surfaces

`sdd policy reconcile` appends a rule to the project's own specs. It is a direct policy edit an operator asks for, and it has nothing to do with landing. A reader who meets the word in both places deserves the sentence.
