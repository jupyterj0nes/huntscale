//! `hunt_score` and the words of the `hunt` column.
//!
//! `hunt_score` is one quantity in every tool: `-10 · log10` of a probability,
//! 0 to 100, the share of normal rows that show at least this. 13 is one in
//! twenty, 20 one in a hundred, 30 one in a thousand, 60 one in a million.
//!
//! A statistical test gives that probability directly: its p-value against
//! the reference rows ([`points_of`], never the q-value, which is corrected
//! for how many rows were tested and would read an order of magnitude lower
//! than a rule that says the same thing). A rule gives it **measured, not
//! chosen**: the share of clean reference rows its pattern fires on
//! ([`points_for`]). A pattern that never fired on the reference is not
//! "never": the corpus bounds what it can say ([`never_fired`]). A rule
//! measured below [`NOISE_BELOW`] points fires on more than one clean row in
//! ten: noise, it gives no state and no points.

/// The top of the scale.
pub const SCORE_MAX: u32 = 100;

/// A rule measured below this many points is noise: it fires on more than one
/// clean row in ten.
pub const NOISE_BELOW: u32 = 10;

/// The points of a probability, not rounded: `-10 · log10(p)`, 0 for a
/// probability of 1 or more (and for what is not a number), [`SCORE_MAX`] for
/// 0 and for anything rarer than the scale holds.
pub fn points_of(p: f64) -> f64 {
    if p.is_nan() || p >= 1.0 {
        0.0
    } else if p <= 0.0 {
        SCORE_MAX as f64
    } else {
        (-10.0 * p.log10()).min(SCORE_MAX as f64)
    }
}

/// The points of a probability as they are written in `hunt_score`: rounded,
/// 0 to [`SCORE_MAX`].
pub fn points(p: f64) -> u8 {
    points_of(p).round().clamp(0.0, SCORE_MAX as f64) as u8
}

/// The points of a pattern that fired `hits` times on `rows` clean reference
/// rows: `-10 · log10(hits / rows)`, rounded, 0 to [`SCORE_MAX`]; the bound the
/// corpus gives ([`never_fired`]) when it never fired; 0 when there is no
/// reference to measure against.
pub fn points_for(hits: u32, rows: u32) -> u32 {
    if rows == 0 {
        return 0;
    }
    if hits == 0 {
        return never_fired(rows);
    }
    (-10.0 * (hits as f64 / rows as f64).log10()).round().clamp(0.0, SCORE_MAX as f64) as u32
}

/// What a reference of `rows` rows can say of a pattern it never showed: at
/// most one in `rows + 1`, `-10 · log10(1 / (rows + 1))`. 33 points on 2,003
/// rows, 29 on 761.
pub fn never_fired(rows: u32) -> u32 {
    (10.0 * (rows as f64 + 1.0).log10()).round().clamp(0.0, SCORE_MAX as f64) as u32
}

/// The score read back as odds: how many normal rows it takes to see one like
/// this (`30` is one in 1,000). At least 1.
pub fn one_in(score: u32) -> u64 {
    10f64.powf(score.min(SCORE_MAX) as f64 / 10.0).round().max(1.0) as u64
}

/// The `hunt` column: the words of the tail the tools share, and no others.
/// They are ordered: when several apply to a row, the highest wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Hunt {
    /// Hunting off: the column is empty.
    #[default]
    None,
    /// No test could be made of the row (nothing to compare it with) and no
    /// rule fired.
    NotEvaluated,
    /// Written before the date the investigation starts from: reference, not
    /// judged.
    Baseline,
    /// What the system ships with, what a known-good list vouches for, or
    /// what many hosts share: p = 1.
    Habitual,
    /// Tested with q above alpha, or a rule of less weight on an entry nothing
    /// vouches for: nothing passes the bar, but worth a look.
    Candidate,
    /// Tested with q at or below alpha, or a rule of full weight fired.
    Significant,
}

impl Hunt {
    /// Every word, lowest first.
    pub const ALL: [Hunt; 6] = [Hunt::None, Hunt::NotEvaluated, Hunt::Baseline, Hunt::Habitual, Hunt::Candidate, Hunt::Significant];

    /// The word as it is written in the column (empty for [`Hunt::None`]).
    pub fn label(self) -> &'static str {
        match self {
            Hunt::None => "",
            Hunt::NotEvaluated => "not_evaluated",
            Hunt::Baseline => "baseline",
            Hunt::Habitual => "habitual",
            Hunt::Candidate => "candidate",
            Hunt::Significant => "significant",
        }
    }

    /// The word read back from a column (any case, spaces around it ignored).
    pub fn parse(s: &str) -> Option<Hunt> {
        let s = s.trim().to_ascii_lowercase();
        Hunt::ALL.iter().copied().find(|h| h.label() == s)
    }

    /// The row is one a hunt flagged: `significant` or `candidate`.
    pub fn is_flagged(self) -> bool {
        matches!(self, Hunt::Significant | Hunt::Candidate)
    }
}

impl std::fmt::Display for Hunt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_points_of_a_probability() {
        assert_eq!(points_of(1.0), 0.0);
        assert_eq!(points_of(2.0), 0.0);
        assert_eq!(points_of(f64::NAN), 0.0);
        assert!((points_of(0.05) - 13.01).abs() < 0.01);
        assert!((points_of(0.01) - 20.0).abs() < 1e-9);
        assert!((points_of(0.001) - 30.0).abs() < 1e-9);
        assert!((points_of(1e-6) - 60.0).abs() < 1e-9);
        assert_eq!(points_of(1e-12), 100.0);
        assert_eq!(points_of(0.0), 100.0);
        assert_eq!(points_of(-1.0), 100.0);
        assert_eq!((points(0.05), points(0.01), points(1e-6), points(0.0), points(1.0)), (13, 20, 60, 100, 0));
    }

    #[test]
    fn the_points_of_a_measured_pattern() {
        // fired on every row: no points; on one in ten: ten
        assert_eq!(points_for(100, 100), 0);
        assert_eq!(points_for(10, 100), 10);
        assert_eq!(points_for(4, 2_003), 27);
        assert_eq!(points_for(1, 1_000_000), 60);
        // never fired: the bound the corpus gives, not the top of the scale
        assert_eq!(points_for(0, 2_003), 33);
        assert_eq!(points_for(0, 761), 29);
        assert_eq!(never_fired(2_003), 33);
        assert_eq!(never_fired(0), 0);
        // no reference: nothing to say
        assert_eq!(points_for(3, 0), 0);
        assert_eq!(points_for(0, 0), 0);
        // more hits than rows cannot go below zero
        assert_eq!(points_for(200, 100), 0);
        assert!(points_for(0, u32::MAX) <= SCORE_MAX);
        assert_eq!((one_in(0), one_in(13), one_in(20), one_in(30), one_in(60)), (1, 20, 100, 1_000, 1_000_000));
    }

    #[test]
    fn the_words_of_the_column() {
        for h in Hunt::ALL {
            assert_eq!(Hunt::parse(h.label()), Some(h));
            assert_eq!(h.to_string(), h.label());
        }
        assert_eq!(Hunt::parse(" Significant "), Some(Hunt::Significant));
        assert_eq!(Hunt::parse("suspicious"), None);
        assert_eq!(Hunt::default(), Hunt::None);
        // the highest wins
        assert!(Hunt::Significant > Hunt::Candidate && Hunt::Candidate > Hunt::Habitual && Hunt::Habitual > Hunt::Baseline && Hunt::Baseline > Hunt::NotEvaluated && Hunt::NotEvaluated > Hunt::None);
        assert_eq!(Hunt::Candidate.max(Hunt::Habitual), Hunt::Candidate);
        assert!(Hunt::Significant.is_flagged() && Hunt::Candidate.is_flagged() && !Hunt::Habitual.is_flagged() && !Hunt::None.is_flagged());
    }
}
