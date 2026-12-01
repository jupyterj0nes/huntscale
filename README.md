# huntscale

[![crates.io](https://img.shields.io/crates/v/huntscale.svg)](https://crates.io/crates/huntscale) [![docs.rs](https://img.shields.io/docsrs/huntscale)](https://docs.rs/huntscale)

The scale the hunts of my DFIR tools share, as a Rust library.

Each tool flags the rows of its timeline that deserve a look and writes three columns for it: `hunt`, `hunt_score` and `hunt_why`. For a timeline that mixes tools to be read as one, a word and a number must mean the same in all of them. This crate is where that is kept, so no tool carries its own copy.

No dependency, no `unsafe`, no tuning constant: the only number a hunt chooses from outside is alpha, the rate of false discoveries it accepts.

## What is in it

| Module | What it gives |
|---|---|
| `stats` | Tail probabilities (`empirical_p`, `upper_tail`, `share`, `binom_upper`, `hypergeom_upper`, `poisson_tail`), `simes` to join several tests of one row, and `benjamini_hochberg` to keep the rate of false discoveries at alpha across rows. |
| `score` | `hunt_score`: `-10 · log10` of a probability, 0 to 100. `points` for a p-value, `points_for(hits, rows)` for a rule measured on clean reference rows, `never_fired(rows)` for a pattern the reference never showed, `NOISE_BELOW`. |
| `Hunt` | The words of the `hunt` column: `significant`, `candidate`, `habitual`, `baseline`, `not_evaluated`, or empty. Ordered, so the highest wins. |
| `paths` | The family of folder a program lives in (`DirFamily`: System32, Program Files, a user's AppData, a temp folder, a share, `/usr/bin`, `/tmp`, a hidden folder of a home…), the shape of its file name (`NameClass`), and the masks that make an entry read the same on every machine (`<user>`, `<sid>`, `<guid>`, `<ver>`). |

## The score

`hunt_score` is one quantity: the share of normal rows that show at least this, on a logarithmic scale.

| Score | One normal row in |
|---|---|
| 10 | 10 |
| 13 | 20 |
| 20 | 100 |
| 30 | 1,000 |
| 60 | 1,000,000 |

A statistical test gives that share directly: its p-value against the reference rows. A rule gives it measured, not chosen: the share of clean reference rows its pattern fires on. A pattern that never fired on a reference of 2,003 rows is not "never", it is at most one in 2,004: 33 points. A rule that fires on more than one clean row in ten (under 10 points) is noise and gives nothing.

## Use

```toml
[dependencies]
huntscale = "0.1"
```

```rust
use huntscale::{paths, score, stats, DirFamily, Hunt};

// four rows put to the test: their p-values, then their q-values
let q = stats::benjamini_hochberg(&[0.001, 0.04, 0.03, 0.2]);
let hunt = if q[0] <= 0.05 { Hunt::Significant } else { Hunt::Candidate };
assert_eq!(hunt.label(), "significant");

// what goes in hunt_score: the p-value, never the q-value
assert_eq!(score::points(0.001), 30);
// a rule that fired on 4 of 2,003 clean reference rows
assert_eq!(score::points_for(4, 2_003), 27);

// paths are compared in lower case
assert_eq!(paths::windows_family("c:\\users\\bob\\appdata\\local\\temp\\a1b2.exe"), DirFamily::Temp);
assert_eq!(paths::linux_family("/dev/shm/x"), DirFamily::DevShm);
```

## License

AGPL-3.0-only. See [LICENSE](LICENSE).
