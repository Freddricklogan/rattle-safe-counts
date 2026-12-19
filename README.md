# Safe Counts

**A report tool that cannot print a count from 1 to 4, and is built to prove it.**

[Case study](https://freddricklogan.github.io/rattle-safe-counts/) · [![reference-tests](https://github.com/Freddricklogan/rattle-safe-counts/actions/workflows/reference.yml/badge.svg)](https://github.com/Freddricklogan/rattle-safe-counts/actions/workflows/reference.yml)

Education and HR teams share summary tables every week: students per program,
staff per team, completions per badge. Small counts are the risk. A "2" in the
wrong row can identify a person, so privacy rules such as FERPA guidance
suppress them and print `<5` instead.

Most tools enforce that rule with a line of code and a hope. Safe Counts puts
the rule in a *contract*, and the [Rattle](https://github.com/anthropics/rattle)
compiler is designed to refuse to build the program unless it can prove the
contract holds for every possible input.

## The guarantee

From [`rattle/src/publish.rt`](rattle/src/publish.rt):

| Contract | Plain English |
|---|---|
| `never_small` | Any number shown is 0 or at least 5. |
| `exact` | Any number shown is the true count, unchanged. |
| `hides_only_small` | A cell is hidden only when its count is 1 to 4. |
| `publish_all` | Every cell of the table goes through that rule, in order. |

## Status

| Part | State |
|---|---|
| Plain Rust version (`reference/`) | Runs today. Tested on every count 0 to 10,000, the 64-bit edges, and a million random counts. |
| Rattle version with contracts (`rattle/`) | Written. **Proofs pending:** Rattle's compiler must be built from source (about 4 to 6 hours on a 12-core, 32 GB machine), and `scripts/build-on-cloud.sh` does that in one run. |
| Sample data (`data/`) | 561 invented records. No real people. |

Rattle is a research preview from Anthropic: unmaintained, not security
audited, and not for production. This project is a demonstration of the
approach, not a compliance tool.

## Try it

```sh
cargo run --release --manifest-path reference/Cargo.toml -- college < data/synthetic_students.csv
```

```
college,count
Design Futures,148
Tech Futures,312
Professional Futures,97
Interdisciplinary Core,<5
Undeclared,<5
```

## Layout

```
rattle/      verified version: src/publish.rt (contracts), specs/, proofs/, src/main.rs (CLI)
reference/   plain Rust twin with tests
data/        synthetic CSV
scripts/     one-run cloud build that checks the proofs
site/        one-page case study (deployed by .github/workflows/deploy.yml)
docs/        CASE_STUDY.md
```

## License

Apache 2.0.
