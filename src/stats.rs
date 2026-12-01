//! Tail probabilities and their correction across many rows.
//!
//! The primitives the hunts of the tools are built on, applied to counts
//! measured in the run itself:
//!
//! * [`empirical_p`] / [`upper_tail`]: the tail probability of an observation
//!   against the values the same statistic took on reference rows;
//! * [`share`]: a count as a share of a total, as a tail probability;
//! * [`binom_upper`], [`hypergeom_upper`], [`poisson_tail`]: exact upper tails,
//!   summed in log space;
//! * [`simes`]: one p-value for several tests of the same row;
//! * [`benjamini_hochberg`]: false-discovery-rate control across rows.
//!
//! No tuning constant lives here. The only number a hunt chooses from outside
//! is alpha, the rate of false discoveries it accepts.

/// Empirical p-value with the add-one correction:
/// (1 + #null values at least as extreme) / (1 + N). Never 0; with an
/// empty null it is 1 (nothing to compare with = no evidence).
pub fn empirical_p(at_least_as_extreme: usize, n_null: usize) -> f64 {
    (1.0 + at_least_as_extreme as f64) / (1.0 + n_null as f64)
}

/// Upper-tail empirical p of `x` against an ascending-sorted null sample.
pub fn upper_tail(sorted_null: &[f64], x: f64) -> f64 {
    let idx = sorted_null.partition_point(|v| *v < x);
    empirical_p(sorted_null.len() - idx, sorted_null.len())
}

/// Benjamini-Hochberg adjusted p-values (q-values), in input order.
pub fn benjamini_hochberg(ps: &[f64]) -> Vec<f64> {
    let m = ps.len();
    if m == 0 {
        return Vec::new();
    }
    let mut idx: Vec<usize> = (0..m).collect();
    idx.sort_by(|&a, &b| ps[a].partial_cmp(&ps[b]).unwrap_or(std::cmp::Ordering::Equal));
    let mut q = vec![1.0; m];
    let mut running = 1.0f64;
    for rank in (0..m).rev() {
        let i = idx[rank];
        let v = (ps[i] * m as f64 / (rank as f64 + 1.0)).min(1.0);
        running = running.min(v);
        q[i] = running;
    }
    q
}

/// Share of `total` that `count` is, as a tail probability: never 0, at most 1.
pub fn share(count: usize, total: usize) -> f64 {
    if total == 0 {
        return 1.0;
    }
    (count.max(1) as f64 / total as f64).min(1.0)
}

/// Simes combination of m p-values (valid under independence and positive
/// dependence): min_i m * p_(i) / i.
pub fn simes(ps: &[f64]) -> f64 {
    if ps.is_empty() {
        return 1.0;
    }
    let mut v: Vec<f64> = ps.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let m = v.len() as f64;
    v.iter()
        .enumerate()
        .map(|(i, p)| m * p / (i as f64 + 1.0))
        .fold(1.0, f64::min)
}

fn log_add(a: f64, b: f64) -> f64 {
    if a == f64::NEG_INFINITY {
        return b;
    }
    if b == f64::NEG_INFINITY {
        return a;
    }
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    hi + (lo - hi).exp().ln_1p()
}

fn ln_gamma(x: f64) -> f64 {
    // Lanczos approximation (g = 7, n = 9), ~1e-15 relative accuracy
    const G: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let mut a = G[0];
    let t = x + 7.5;
    for (i, g) in G.iter().enumerate().skip(1) {
        a += g / (x + i as f64);
    }
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}

fn ln_choose(n: u64, k: u64) -> f64 {
    if k > n {
        return f64::NEG_INFINITY;
    }
    ln_gamma(n as f64 + 1.0) - ln_gamma(k as f64 + 1.0) - ln_gamma((n - k) as f64 + 1.0)
}

/// P(X >= k) for X ~ Binomial(n, p), summed in log space.
pub fn binom_upper(n: u64, k: u64, p: f64) -> f64 {
    if k == 0 {
        return 1.0;
    }
    if k > n || p <= 0.0 {
        return 0.0;
    }
    if p >= 1.0 {
        return 1.0;
    }
    let (lp, lq) = (p.ln(), (1.0 - p).ln());
    let mut acc = f64::NEG_INFINITY;
    for i in k..=n {
        acc = log_add(acc, ln_choose(n, i) + i as f64 * lp + (n - i) as f64 * lq);
    }
    acc.exp().min(1.0)
}

/// P(X >= k) for X ~ Hypergeometric(population, successes, draws).
pub fn hypergeom_upper(pop: u64, succ: u64, draws: u64, k: u64) -> f64 {
    let hi = succ.min(draws);
    if k > hi {
        return 0.0;
    }
    let lo = k.max((draws + succ).saturating_sub(pop));
    let denom = ln_choose(pop, draws);
    let mut acc = f64::NEG_INFINITY;
    for i in lo..=hi {
        acc = log_add(acc, ln_choose(succ, i) + ln_choose(pop - succ, draws - i) - denom);
    }
    acc.exp().min(1.0)
}

/// `P(X >= k)` for `X ~ Poisson(lambda)`: 1 for `k = 0`; otherwise the
/// terms from `k` up, summed directly when `k` lies above the rate (so a
/// count far above it gets its tiny probability, not a rounding of 1), and
/// the complement of the terms below `k` when it does not. All in log space,
/// so a count in the thousands does not overflow.
pub fn poisson_tail(k: usize, lambda: f64) -> f64 {
    if k == 0 {
        return 1.0;
    }
    if lambda <= 0.0 {
        return 0.0;
    }
    // ln of the terms i = 0 .. k, and their sum below k
    let mut below = 0.0f64;
    let mut log_term = -lambda;
    for i in 0..k {
        if i > 0 {
            log_term += lambda.ln() - (i as f64).ln();
        }
        below += log_term.exp();
    }
    if (k as f64) <= lambda {
        return (1.0 - below).clamp(0.0, 1.0);
    }
    log_term += lambda.ln() - (k as f64).ln(); // the term at k
    let mut tail = 0.0f64;
    let mut i = k;
    loop {
        let term = log_term.exp();
        tail += term;
        if term == 0.0 || term < tail * 1e-17 {
            break;
        }
        i += 1;
        log_term += lambda.ln() - (i as f64).ln();
    }
    tail.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bh_known() {
        let q = benjamini_hochberg(&[0.01, 0.04, 0.03, 0.2]);
        assert!((q[0] - 0.04).abs() < 1e-12);
        assert!((q[1] - 0.053_333_3).abs() < 1e-6);
        assert!((q[2] - 0.053_333_3).abs() < 1e-6);
        assert!((q[3] - 0.2).abs() < 1e-12);
        assert!(benjamini_hochberg(&[]).is_empty());
    }

    #[test]
    fn bh_monotone_and_bounded() {
        let ps = [0.5, 0.001, 0.2, 0.001, 0.9, 1.0];
        let q = benjamini_hochberg(&ps);
        for (p, qq) in ps.iter().zip(&q) {
            assert!(*qq >= *p - 1e-12 && *qq <= 1.0, "{p} -> {qq}");
        }
        // tied p-values get the same q whatever their order
        assert_eq!(q[1], q[3]);
    }

    #[test]
    fn empirical() {
        let null = vec![0.0, 0.0, 1.0, 2.0, 5.0];
        assert!((upper_tail(&null, 5.0) - 2.0 / 6.0).abs() < 1e-12);
        assert!((upper_tail(&null, 6.0) - 1.0 / 6.0).abs() < 1e-12);
        assert!((upper_tail(&null, 0.0) - 1.0).abs() < 1e-12);
        assert!((upper_tail(&[], 3.0) - 1.0).abs() < 1e-12);
        assert!((empirical_p(0, 0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn shares() {
        assert_eq!(share(0, 0), 1.0);
        assert_eq!(share(0, 10), 0.1);
        assert_eq!(share(5, 10), 0.5);
        assert_eq!(share(20, 10), 1.0);
    }

    #[test]
    fn exact_tails() {
        assert!((binom_upper(1, 1, 0.3) - 0.3).abs() < 1e-12);
        assert!((binom_upper(3, 2, 0.5) - 0.5).abs() < 1e-12);
        assert_eq!(binom_upper(5, 0, 0.1), 1.0);
        assert_eq!(binom_upper(5, 6, 0.1), 0.0);
        // one white ball of two in an urn of four, two drawn: 1 - C(2,2)/C(4,2)
        assert!((hypergeom_upper(4, 2, 2, 1) - 5.0 / 6.0).abs() < 1e-9);
        assert_eq!(hypergeom_upper(10, 2, 3, 3), 0.0);
        assert!((simes(&[0.01, 0.5, 0.9]) - 0.03).abs() < 1e-12);
        assert_eq!(simes(&[]), 1.0);
    }

    #[test]
    fn poisson() {
        assert_eq!(poisson_tail(0, 3.0), 1.0);
        assert_eq!(poisson_tail(2, 0.0), 0.0);
        assert!((poisson_tail(1, 1.0) - (1.0 - (-1.0f64).exp())).abs() < 1e-12);
        assert!((poisson_tail(3, 2.0) - 0.323_323_6).abs() < 1e-6);
        // far above the rate: its tiny probability, not a rounding of 1
        assert!(poisson_tail(300, 20.0) < 1e-100);
        assert!(poisson_tail(5, 2000.0) > 1.0 - 1e-12);
        assert!(poisson_tail(2, 2.0) > 0.5);
    }
}
