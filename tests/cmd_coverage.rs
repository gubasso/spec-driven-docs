//! Integration: `sdd coverage` reads the specs and the markers of a project
//! in any language.

// Integration tests: assertion style is the point, so the production
// restrictions on unwrap/panic and string building do not apply here.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "the panic is this suite's failure signal, not control flow"
)]

mod support;

use predicates::prelude::*;
use support::Fixture;

const SPEC: &str = "# Report Specification\n\n## Purpose\n\nRules of the report.\n\n## Requirements\n\n\
### `report:an-absent-input-is-named` — An absent input is named\n\nVerify: `pytest --runxfail tests/test_report.py::test_absent`\n\n\
### `report:a-total-is-printed` — A total is printed\n\nVerify: `pytest --runxfail tests/test_report.py::test_total`\n\n\
### `report:no-print-call` — No print call\n\nVerify: `rg -n 'print\\(' src && exit 1 || exit 0`\n\n\
### `report:the-text-is-clear` — The text is clear\n\nVerify: reviewer confirms that the text is clear\n";

/// The words of the marker, apart from the rule, so this file carries no
/// marker that a report over this repository reads.
const VERIFIES: &str = "VERIFIES";

/// VERIFIES setup:coverage-lists-each-rule-with-no-test
#[test]
fn a_python_project_gets_its_gaps_and_its_unknown_markers() {
    let fixture = Fixture::new();
    fixture.install("knowledge-base");
    let write = |path: &str, text: &str| {
        let path = fixture.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("_docs/specs/SPEC-report.md", SPEC);
    write(
        "tests/test_report.py",
        &format!(
            "# {VERIFIES} report:an-absent-input-is-named\ndef test_absent(): ...\n\n\
             # {VERIFIES} report:a-retired-rule\ndef test_retired(): ...\n"
        ),
    );
    fixture
        .cmd()
        .args(["coverage", "--target", &fixture.target()])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "rules with no VERIFIES marker, without the exceptions below: 1\n  \
             report:a-total-is-printed  `pytest --runxfail tests/test_report.py::test_total`\n\
             exceptions, rules with no VERIFIES marker whose Verify command runs sdd, a delivered gate, or a shell check with `exit 1`: 1\n  \
             report:no-print-call  `rg -n 'print\\(' src && exit 1 || exit 0`\n\
             markers whose rule no spec defines: 1\n  \
             tests/test_report.py:4  {VERIFIES} report:a-retired-rule\n"
        )))
        .stdout(predicate::str::contains("rules that sdd ships"))
        .stdout(predicate::str::contains("the-text-is-clear").not());
}
