# Case study: Safe Counts

**Live page:** https://freddricklogan.github.io/rattle-safe-counts/

## Problem
Education and HR teams publish summary tables all the time. Small counts carry the risk: a "2" in the wrong row can identify a person. Privacy practice, as under FERPA guidance, hides counts from 1 to 4 and prints `<5`. That rule usually lives in one line of code that nothing checks after review.

## Approach
- Write the rule as four contracts on the function that decides each cell (`rattle/src/publish.rt`).
- Rattle, Anthropic's research language for verified programs, turns each contract into a proof obligation and refuses to build until all are proved.
- Keep a plain Rust twin (`reference/`) that runs today, tested on every count from 0 to 10,000, the 64-bit limits and a million random counts.

## Guarantee
| Contract | Meaning |
|---|---|
| `never_small` | Any number shown is 0 or at least 5. |
| `exact` | Any number shown is the true count. |
| `hides_only_small` | Only counts from 1 to 4 are hidden. |
| `publish_all` | Every cell goes through the rule, in order. |

## Status
The Rust twin is done and tested. The Rattle contracts are written; proofs are pending a one-time build of the Rattle compiler (`scripts/build-on-cloud.sh`, several hours on a large machine). Rattle is a research preview, unmaintained and not security audited, so this is a demonstration of the method, not a compliance tool.

## Data
`data/synthetic_students.csv` holds 561 invented records. No real people.
