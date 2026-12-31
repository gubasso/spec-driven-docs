# AGENTS

This repository is the canonical knowledge product for spec-driven documentation. `README.md` routes readers. This file routes agents to the rules that bind their work.

## Before acting

- Load each `_docs/specs/SPEC-<domain>.md` affected by the work.
- Apply stated rules and cite their `<domain>:<rule>` IDs in reports and failures.
- Do not load `_docs/decisions/` unless someone asks why a rule exists.
- Update the owning spec in the same change as behavior.
- Update a skill in the same change as the behavior it describes.

## Ownership boundaries

- `method/`, `comparison-docs/`, `templates/`, `reference/`, and `skills/` are canon product files.
- `src/` is the distribution: the `sdd` binary embeds the payload at compile time from the authored paths, so canon and binary cannot drift. The payload is the canon-only specs, templates, `instance/`, `skills/`, and `method/`. A payload source that an instance also holds sits under `instance/payload/`, such as the adoptable specs and the documentation-root lint configuration, so it never shares a path with this repository's own instance.
- `skill-shared/` is the one authored source of what every skill shares. The landing materializes it into every skill package as `references/<file>`, so a skill names a gate by a path relative to its own root and a fix still lands in one file. The plan gate every skill routes to lives there.
- The delivered gate set is declared once, in the registry in `src/gates.rs`. The managed block an instance receives is rendered from the registry at install time and committed nowhere, so there is no copy to hold equal. This repository publishes no `.pre-commit-hooks.yaml`: the gates serve instances, not repositories that reference them remotely.
- This repository is an ordinary instance of itself, landed and upgraded by the previous release that the devshell pins, as rustc builds with its stage0 compiler (`release:the-canon-runs-its-previous-release`). `just hooks` renders the managed region with that `sdd`. The sdd built from the tree runs only under test and to write the payload record, and `the_tree_gates_pass_on_the_canon` runs the gates under development over the canon. Hooks only this repository runs sit outside the markers.
- Checks of invariants only this repository has (the license split, version alignment) are cargo tests under `tests/`, never delivered (ADR-split-gates-by-delivery-domain).
- `_docs/specs/`, `_docs/decisions/`, marker-delimited integrations, and the debt file `SPEC-budget-debt.md` governs are local overlays after installation.
- Keep each durable fact in one owner and link to it elsewhere.
- `LICENSE` splits terms on the same boundary: CC BY 4.0 for the method, MIT for the payload.

## Authoring

- Keep the root digest at or below 100 lines and subtree digests at or below 150 lines, counted outside the managed blocks.
- Keep chapters at or below 200 lines, catalogs and specs at or below 300 lines, and decision records at or below 350 words.
- Use headings, lists, tables, fenced blocks with a language, inline code, and links. Use no bold or italic text.
- Keep prose unwrapped: one source line per paragraph or list item.
- Keep `README.md` and every `AGENTS.md` as indexes or digests, never rule dumps or filesystem inventories.
- Write step-by-step guides to `_docs/specs/SPEC-guides.md`: every step carries its check, a manual step enumerates every field and value, and upstream facts carry dated citations in the reference zone.
- State what is true now. Decision records are the only history-bearing document class.
- Keep exploratory material in the docs scratch this instance declares, which `SDD_DOCS_SCRATCH` overrides. Promotion is a rewrite into the owning zone.

## Executable artifacts

- Rust follows the exobrain CLI conventions: clap derive in `src/cli/`, one handler per subcommand in `src/commands/`, typed errors with a tested exit-code matrix in `src/error.rs`.
- Every gate change lands with its unit tests, and every failure message a gate prints cites a rule ID that a spec defines. The registry test holds the citable set to the specs.
- Run `just check` before handoff. It lints, tests, and installs into a scratch target.
- Run `just manifest` after editing any payload source. It writes `instance/payload-manifest.json` with the sdd of the tree, and `release:the-payload-record-describes-its-tree` fails without it. Edit a payload spec under `instance/payload/_docs/specs/`, and port the change into its adopted copy under `_docs/specs/` in the same change, as an instance ports a shipped spec.
- `Cargo.toml` is the release source of truth. Write Conventional Commits, and release-plz derives the version, the changelog, and the tag. Never author a tag: `_docs/guides/release.md` owns the sequence.
- The forge setup is complete, `install-bot` included. `rk setup check` reads `install-bot` as unknown on every host that lacks the App key that `RK_BOT_PRIVATE_KEY_FILE` names. That result is expected, so never report it as a gap and never ask for the key. `_docs/guides/release-setup.md` owns the setup.
- Manage dependencies through cargo (`cargo add`, `cargo remove`, `cargo update`). Never hand-edit versions in `Cargo.toml`.

## Routing

- The whole corpus this binary carries, described: `sdd docs`, then `sdd docs <topic>`.
- Method-specific routing: `method/AGENTS.md`.
- Landing, upgrading, and drift in an instance: `method/landing.md`.
- Comparison-document routing: `comparison-docs/AGENTS.md`.
- Distribution and ownership: `_docs/specs/SPEC-distribution.md`.
- Format and budgets: `_docs/specs/SPEC-docs-format.md`.
- Decision records: `_docs/specs/SPEC-decision-records.md`.
- Skill packages and how a skill is written: `_docs/specs/SPEC-skill-format.md`.
- Cutting a release: `_docs/guides/release.md`.
- Step-by-step guides: `_docs/specs/SPEC-guides.md`.
- This repository works in linked worktrees: every code-changing branch lives in its linked worktree, which `rk worktree add <branch>` creates or adopts beside the checkout, the main checkout commits nothing, and `rk worktree prune` retires a merged worktree. One branch, one writer. The procedure is `rk guide worktree`.
- Work reaches `master` as one squash commit that `rk integrate <branch>` writes from a short-lived branch, once the `pre-merge-commit` hook passes. The branch name is `<type>/<slug>`, whose type matches the squash title's type, or the forge-minted `<issue-id>-<slug>`. Nothing else commits on `master`, pushing the trunk is a separate operator action, and `--forge` sends one execution through a pull request instead. The procedure is `rk guide integration`.
- A request that names an issue starts from the forge's own branch: `rk issue start <issue>` mints it at the forge, seats it in its linked worktree, and links it to the issue, with `rk guide issue` as the procedure. Never invent a name for work an issue already names.

## Agent actions

- An agent here guides and never drives. It reads the release convention and tells the operator which step comes next. It takes no git or forge action unless the operator's request named that action. The bounded actions include the following. Create, switch, or delete a branch. Mint a branch at the forge from an issue. Create or remove a worktree. Commit, push, or tag. Integrate a branch onto the trunk, locally or through a request. Open, update, or merge a pull request. A request to change code authorizes the file changes alone.
- A request that carries a workflow term of `GLOSSARY.md` names every action that term lists.
- Never ask the operator to mount, expose, recreate, or rotate a secret only so an agent check can pass.

<!-- BEGIN release-kit -->

## Releases

- This repository runs the release-kit convention. `rk method invariants` states what must stay true. A release needs a commit typed `feat`, `fix`, or `perf`, or a breaking change, that changed a file the package ships. A dependency update that changes what ships is `fix(deps)`, and one for development only is `chore(deps-dev)` or `build(deps-dev)`. A security update is always `fix(deps)`, also where it changes only a shipped lock file. Its body names the advisory ID: `RUSTSEC-`, `GHSA-`, or `CVE-`.
- The workflow terms live in `GLOSSARY.md` at this repository's root. The terms release-kit owns there are `implement-and-request`, `implement-and-merge`, and `full-implement`.
- The title of every commit that reaches the trunk MUST be a scoped Conventional Commit, because the version and the changelog come from it.
- The request's title becomes that commit's message, and its body carries the context and lands with it. The body names no internal planning artifact and carries no agent attribution. The landed rk-message hook, the forge's body check, and the observed body source hold that rule.
- Every commit follows the same scoped convention. The landed commit-msg hook requires a scope on every one, and the title check holds it to lowercase letters, digits, and `_ . / -`.
- The scope names the area you changed, and reads as `area/subarea` where that is clearer. Prefer a scope this repository already uses, which `git log --format=%s | sed -n 's/^[a-z]*(\([^)]*\)).*/\1/p' | sort -u` lists. Coin a new scope only where no existing one names the area.
- It is good practice to fold a correction into the commit of the same branch that it corrects. `git commit --fixup=<commit>` marks it, and `git rebase --autosquash <trunk>` folds it before the integration. A fold rewrites the branch, so it belongs only on a feature branch that nobody else uses. The trunk, a release branch, and every other permanent branch keep their history.
- Never author a tag, and never hand-edit a generated artifact workflow.
- Run `rk status` before changing anything under `.github/workflows/` or `.gitlab-ci.yml`, or any file `.release-kit/manifest.json` names. Before reading a gap in `rk setup check` as a setup defect, run `rk setup status`. A credential this runtime cannot reach leaves a step unknown, which is an observation boundary and not drift.
- After an rk pin move, run the upgrade through the rk-setup skill of the rk in the devshell (`rk skill show rk-setup` before `rk upgrade`), never a host copy.
- The full method is `rk method --list`. The recovery paths are `rk method recovery`.

<!-- END release-kit -->

<!-- BEGIN spec-driven-docs docs -->

## Documentation

- Load the affected specs before editing governed content: `_docs/specs/SPEC-<domain>.md`. <!-- markdownlint-disable-line MD013 -->
- Treat decision records as immutable rationale and load them only when asked why. <!-- markdownlint-disable-line MD013 -->
- Read the writing style before you author or edit prose: `sdd method writing-style`. <!-- markdownlint-disable-line MD013 -->
- Write and edit step-by-step guides to the adopted guides spec, `_docs/specs/SPEC-guides.md`. <!-- markdownlint-disable-line MD013 -->
- Name a document by a slug drawn from its subject, never by a number. Where its directory holds documents with no kind prefix, give that directory a `README.md` saying what it holds and what each document covers. <!-- markdownlint-disable-line MD013 -->
- For a question about this method or about operating `sdd`, run `sdd docs` and read only the topic it names. <!-- markdownlint-disable-line MD013 -->
- Run `sdd verify` before handoff. <!-- markdownlint-disable-line MD013 -->
- After an sdd pin move, run the upgrade through the sdd-setup skill of the sdd in the devshell (`sdd skill show sdd-setup` before `sdd upgrade`), never a host copy. <!-- markdownlint-disable-line MD013 -->
- Keep adopted specs, the tracking registry, and local integration instance-owned. <!-- markdownlint-disable-line MD013 -->

<!-- END spec-driven-docs docs -->
