# Template — Interface contract

Copy the block below to `<root>/specs/SPEC-<domain>/interface-contract.md`. The contract is a companion artifact of `SPEC-<domain>.md`: it states every surface of the domain that a user or a script parses, and each entry names the rule ID of that spec that it serves. Prose for humans is not part of the contract. Delete a section that the domain does not have.

````markdown
# <Domain> interface contract

The public interface of `SPEC-<domain>.md`. Each entry serves the rule that its `Rule` column names, and that rule's `Verify:` line holds the entry.

## Commands and flags

| Command                  | Flag or argument | Value                      | Default  | Rule                        |
| ------------------------ | ---------------- | -------------------------- | -------- | --------------------------- |
| `<program> <subcommand>` | `--<flag>`       | <type, or the allowed set> | <value>  | `<domain-slug>:<rule-slug>` |
| `<program> <subcommand>` | `<positional>`   | <type>                     | required | `<domain-slug>:<rule-slug>` |

## Exit codes

| Code  | Meaning                               | Rule                        |
| ----- | ------------------------------------- | --------------------------- |
| `0`   | <the command did what it names>       | `<domain-slug>:<rule-slug>` |
| `<n>` | <the one condition this code reports> | `<domain-slug>:<rule-slug>` |

## File formats

### `<path or file name pattern>`

- Encoding and syntax: <for example UTF-8 TOML, or JSON Lines>
- Schema: <the companion schema file beside this contract, or the fields below>
- Rule: `<domain-slug>:<rule-slug>`

| Field     | Type   | Required | Meaning                |
| --------- | ------ | -------- | ---------------------- |
| `<field>` | <type> | <yes/no> | <what the value means> |

## Configuration keys

| Key             | Type   | Default | Allowed values | Rule                        |
| --------------- | ------ | ------- | -------------- | --------------------------- |
| `<section.key>` | <type> | <value> | <set or range> | `<domain-slug>:<rule-slug>` |

## Environment variables

| Variable | Read when             | Default when unset  | Rule                        |
| -------- | --------------------- | ------------------- | --------------------------- |
| `<NAME>` | <the command or step> | <value or behavior> | `<domain-slug>:<rule-slug>` |

## Machine output

### `<program> <subcommand> --<format flag>`

- Stream: <stdout or stderr>
- Format: <for example one JSON object, or one line per record>
- Rule: `<domain-slug>:<rule-slug>`

```json
{ "<field>": "<value>" }
```

| Field     | Type   | Always present | Meaning                |
| --------- | ------ | -------------- | ---------------------- |
| `<field>` | <type> | <yes/no>       | <what the value means> |

## Error codes

| Code     | Stream   | Exit code | Condition                    | Rule                        |
| -------- | -------- | --------- | ---------------------------- | --------------------------- |
| `<CODE>` | <stderr> | `<n>`     | <the one condition it names> | `<domain-slug>:<rule-slug>` |
````

Checks before committing:

- The contract sits in `SPEC-<domain>/` beside `SPEC-<domain>.md`, and that spec names the contract from at least one requirement.
- Every entry names a rule ID that `SPEC-<domain>.md` defines.
- Every entry states a value a script can compare, not a description of intent.
- No section repeats an entry of another section: an error code names its exit code, and the exit code table states the meaning once.
- The contract carries no implementation detail: no internal function, module, or type name.
