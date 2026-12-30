# Own acceptance tests beside the rule

## Context and Problem Statement

An acceptance test starts the finished program and proves a rule of its spec. This method already owned the rule, its `Verify:` line, and the `VERIFIES` marker. It did not say how a test comes from a rule, or how a test of unbuilt work waits without a blocked push. One document must own that subject.

## Considered Options

- `this method owns acceptance tests` — chosen.
- `a general engineering handbook owns them` — rejected: the handbook would restate the rule grammar and the marker, and the two copies would drift.
- `each project writes its own convention` — rejected: the marker would lose its shared meaning.
- `this method also delivers a hook that runs the tests` — rejected: the hook must know the test runner, which belongs to the project.

## Decision Outcome

Chosen option: `this method owns acceptance tests` — the test is the executable half of a requirement, so the owner of the requirement owns the way to its test.

The method states what the test is, how it cites its rule, and when it joins the build. A handbook keeps the craft of a test: isolation, speed, and the tools of a language. The project keeps its tests, their command, and their hook. A test of unbuilt work carries the native mark of its runner, because the runner already reads it.

Enforced by `spec-to-code:an-acceptance-test-proves-a-rule`, `spec-to-code:a-test-of-unbuilt-work-carries-a-mark`, and `spec-to-code:a-spec-may-lead-its-code`.

## Consequences

- Good: a reader finds the rule, the marker, and the test in one method.
- Bad: no command decides whether a test uses only the public interface, so a reviewer confirms it.
- Bad: some runners pass on a marked test, so a `Verify:` command must override the mark there.

## Status

Accepted
