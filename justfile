default:
    @just --list

fmt:
    cargo fmt
    dprint fmt

# Every check is a hook, so the commit, the push, and CI run one file set
# with one tool version (release:the-local-hooks-run-every-check-of-ci).
# The sweep runs the steps of CI and leaves out the group local-only, as
# CI does. Each hook of that group still fires at commit or push time.
# rk-status-check runs here, because the devshell carries the rk binary.
lint:
    exobrain host-check prek
    prek validate-config .pre-commit-config.yaml
    prek run --stage pre-commit --no-group local-only --files $(rg --files --hidden -g '!.git' -g '!.git/**')

# The costly checks of the push stage: cargo deny, the scratch install of
# `build`, the Nix package, the flake checks, and the one-system evaluation.
lint-push:
    exobrain host-check prek
    prek run --stage pre-push --no-group local-only --files $(rg --files --hidden -g '!.git' -g '!.git/**')

test:
    cargo nextest run

# Apply the managed pre-commit region with the pinned sdd of the devshell,
# the previous release, as every instance does
# (release:the-canon-runs-its-previous-release).
hooks:
    sdd hooks --apply

# Write the payload record, an artifact of this tree like its binary, so the
# sdd built from the tree writes it. The release branch's alignment job
# commits the same form.
manifest:
    cargo run -q -- self-manifest

# Install into a scratch repository and verify it, end to end, with the real
# binary. The state root is a scratch folder too, so the run takes no lock
# in the real state of the host and works where that folder is read-only.
build:
    set -eu; d=$(mktemp -d); s=$(mktemp -d); trap 'rm -rf "$d" "$s"' EXIT; export XDG_STATE_HOME="$s"; mkdir -p "$d/.git"; cargo run -q -- init --target "$d" --profile knowledge-base --apply >/dev/null; cargo run -q -- verify --target "$d"

check: lint lint-push

# Remove the agent skills an earlier release installed under the home, then
# the binary an earlier `cargo install` left. The skills land into each
# instance now, and a project tool is never installed on the host.
#
# `CLAUDE_CONFIG_DIR` is dropped for the skill step alone, because the
# cleanup is for the machine and that variable names one session. A session
# wrapper sets it per terminal to an isolated directory it owns, so a cleanup
# inheriting it would miss the copies under the user's own directory. The
# verb still honours the variable everywhere else.
uninstall:
    env -u CLAUDE_CONFIG_DIR sdd skill uninstall --apply
    cargo uninstall spec-driven-docs

# The instance recipes operate another repository, so they run the pinned
# sdd, as that repository would.
instantiate target profile="knowledge-base":
    sdd init --target "{{target}}" --profile "{{profile}}"

verify-instance target:
    sdd verify --target "{{target}}"

upgrade-instance target:
    sdd upgrade --target "{{target}}"
