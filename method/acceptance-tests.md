# Acceptance Tests

An acceptance test starts the finished program and proves that the program keeps a rule of its spec. This chapter covers how such a test comes from a rule, when it joins the build, and how a test of unbuilt work waits. It applies to any language and any project that ships a program.

## What it proves

A unit test and an acceptance test answer different questions.

| Property    | Unit test                     | Acceptance test                   |
| ----------- | ----------------------------- | --------------------------------- |
| Subject     | one function, type, or module | the finished program              |
| Entry point | an internal call              | the public interface              |
| Source      | the design of the code        | a rule of a spec and its scenario |
| Changes     | when the code is restructured | when the rule changes             |

The public interface is what a user of the program can reach: its commands, exit codes, output, files, network endpoints, or screens. A test that imports an internal function is not an acceptance test, whatever it is named.

- An acceptance test MUST use only the public interface of the program.
- An acceptance test MUST cite the rule that it proves with `VERIFIES`.

[Spec to Code](./spec-to-code.md) owns the grammar of that marker.

## From a rule to a test

The scenario of a rule is the outline of its test. `GIVEN` is the setup, `WHEN` is the action, and `THEN` is the assertion.

```markdown
### `report:an-absent-input-is-named` — An absent input is named

When the input file does not exist, the program MUST exit with status 2 and name the file on standard error.

#### Scenario: The path has a typing error

- GIVEN a folder that holds no `sales.csv`
- WHEN a user runs `report sales.csv`
- THEN the program exits with status 2, and standard error names `sales.csv`
```

```python
# VERIFIES report:an-absent-input-is-named
def test_an_absent_input_is_named(tmp_path):
    command = ["report", "sales.csv"]
    result = subprocess.run(command, cwd=tmp_path, capture_output=True, text=True)
    assert result.returncode == 2
    assert "sales.csv" in result.stderr
```

Write the test from the spec, not from the code. If the scenario does not say what to assert, correct the scenario first.

## When it joins the build

A test of finished work runs in the hooks and in CI, and its failure blocks the push. A test of unbuilt work is written before the program can pass it, so its failure must not block a push. The test carries a temporary mark until the work lands.

- A test of unbuilt work MUST carry the native mark of its language or its test runner.
- The reason of the mark, or a comment beside it, MUST say what the test proves and which work is missing.
- The work that makes the test pass MUST remove the mark.

```rust
#[test]
#[ignore = "proves that an absent input exits with 2; needs the input check of the report command"]
fn an_absent_input_is_named() {
```

```python
@pytest.mark.xfail(
    strict=True,
    reason="proves that an absent input exits with 2; needs the input check of the report command",
)
def test_an_absent_input_is_named(tmp_path):
```

A reason such as `not ready` tells the next reader nothing. Prefer a mark that fails when the test starts to pass, such as the strict form in Python. The Rust mark gives no such signal, so review it with each part of the build.

After the last part of the build, no such mark is left, but a feature that is planned for a later release can keep its mark, with its reason. Where no native mark fits, one temporary list of test names holds the same facts, and the hook leaves out the tests that it names. Each part of the build shortens the list, and the change that empties the list deletes it.

The mark and the list are not a status in a spec, and they are not a stored coverage artifact. They say what the hook must not judge yet. A mark over a defect in another system is a different case, and [Spec to Code](./spec-to-code.md#a-suppression-names-its-case-and-its-exit) owns it.

## The Verify command fails until the work lands

A `Verify:` command that passes for unbuilt work hides the distance that it exists to show. The command MUST NOT pass while a part of the behavior is missing. The hook runs the suite, and the marks keep it green.

Under a mark, `cargo test` and `pytest` pass, so the `Verify:` command needs the flag that runs the test in spite of the mark. `cargo nextest run` fails when its filter finds only marked tests, so that command needs no flag. It needs `--run-ignored all` where the filter finds a marked test and a passing one, because it then passes without the marked test.

| Runner                                    | Command of the hook | `Verify:` command of the rule                |
| ----------------------------------------- | ------------------- | -------------------------------------------- |
| `cargo test`                              | `cargo test`        | `cargo test -- --include-ignored <name>`     |
| `cargo nextest`, only marked tests        | `cargo nextest run` | `cargo nextest run <name>`                   |
| `cargo nextest`, marked and passing tests | `cargo nextest run` | `cargo nextest run --run-ignored all <name>` |
| `pytest`                                  | `pytest`            | `pytest --runxfail <file>::<name>`           |

The option `--no-tests=pass` makes `cargo nextest run` pass when it runs no test, so keep it out of a `Verify:` command.

Two gaps can hide behind a command that exits 0, because `cargo test` exits 0 when no test matches the name:

- The rule has no test. `sdd coverage` lists each rule that no test cites.
- The test exists, and the command names it wrongly. `sdd coverage` does not find this gap. Run the command once and read in its output that the test ran, or use a runner that fails when no test matches. `cargo nextest run` and `pytest` both do.

## Who owns what

The project owns its tests, the command that runs them, and the hook that calls the command. This framework delivers no such hook, because it cannot know the test runner. A hook of a Python project can look like this:

```yaml
- id: acceptance-tests
  name: acceptance tests
  language: system
  entry: uv run pytest tests/acceptance
  pass_filenames: false
  stages: [pre-push]
```

## Sources

- The Rust Programming Language, on ignored tests and `--include-ignored`: <https://doc.rust-lang.org/book/ch11-02-running-tests.html>
- cargo-nextest, on `--run-ignored` and `--no-tests`: <https://nexte.st/docs/running/>
- pytest, on `xfail`, its `strict` parameter, and `--runxfail`: <https://docs.pytest.org/en/stable/how-to/skipping.html>
