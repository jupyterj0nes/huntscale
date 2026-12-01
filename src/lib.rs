//! The scale the hunts of the tools share.
//!
//! masstin, caarea, faramir, allymacb and the others each flag the rows of
//! their timeline that deserve a look, and write three columns for it: `hunt`,
//! `hunt_score` and `hunt_why`. For a timeline that mixes the tools to be read
//! as one, a word and a number must mean the same in every one of them. This
//! crate is where that is kept:
//!
//! * [`stats`]: the tail probabilities the hunts are built on, and the
//!   correction that keeps the rate of false discoveries at alpha across many
//!   rows (Benjamini-Hochberg);
//! * [`score`]: `hunt_score`, one quantity everywhere, `-10 · log10` of the
//!   share of normal rows that show at least this, 0 to 100;
//! * [`Hunt`]: the words of the `hunt` column;
//! * [`paths`]: the families of folders and the shapes of file names rarity
//!   is measured over.
//!
//! No dependency, no `unsafe`, no tuning constant: the only number a hunt
//! chooses from outside is alpha.
//!
//! ```
//! use huntscale::{score, stats, Hunt};
//!
//! // four rows put to the test: their p-values, then their q-values
//! let q = stats::benjamini_hochberg(&[0.001, 0.04, 0.03, 0.2]);
//! let hunt = if q[0] <= 0.05 { Hunt::Significant } else { Hunt::Candidate };
//! assert_eq!(hunt.label(), "significant");
//! // one normal row in a thousand shows this much: 30 points
//! assert_eq!(score::points(0.001), 30);
//! // a rule that fired on 4 of 2,003 clean reference rows
//! assert_eq!(score::points_for(4, 2_003), 27);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod paths;
pub mod score;
pub mod stats;

pub use paths::{DirFamily, NameClass, Os};
pub use score::{Hunt, NOISE_BELOW, SCORE_MAX};

/// The crate version, for the tools to print.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
