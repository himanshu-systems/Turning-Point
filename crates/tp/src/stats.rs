//! Just enough statistics to know when to say nothing.

use serde::{Deserialize, Serialize};

/// So many successes in so many valid tries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    pub passed: u32,
    pub of: u32,
}

impl Count {
    pub fn add(&mut self, pass: bool) {
        self.passed += u32::from(pass);
        self.of += 1;
    }

    /// The 95% Wilson interval of the rate behind the count.
    pub fn wilson(self) -> (f64, f64) {
        if self.of == 0 {
            return (0.0, 1.0);
        }
        let (n, p, z) = (f64::from(self.of), f64::from(self.passed) / f64::from(self.of), 1.959_964);
        let middle = p + z * z / (2.0 * n);
        let spread = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt();
        let whole = 1.0 + z * z / n;
        (((middle - spread) / whole).max(0.0), ((middle + spread) / whole).min(1.0))
    }
}

impl std::fmt::Display for Count {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} of {}", self.passed, self.of)
    }
}

/// How likely counts at least this far apart are when both have the same rate behind them: Fisher's exact test, both
/// sides. Exact is what small numbers need.
pub fn fisher(a: Count, b: Count) -> f64 {
    let (n, passed) = (a.of + b.of, a.passed + b.passed);
    let ln: Vec<f64> = std::iter::once(0.0)
        .chain((1..=n).scan(0.0, |sum, k| {
            *sum += f64::from(k).ln();
            Some(*sum)
        }))
        .collect();
    let choose = |n: u32, k: u32| ln[n as usize] - ln[k as usize] - ln[(n - k) as usize];
    let chance = |k: u32| (choose(a.of, k) + choose(b.of, passed - k) - choose(n, passed)).exp();
    let seen = chance(a.passed);
    let ways = passed.saturating_sub(b.of)..=passed.min(a.of);
    ways.map(chance).filter(|p| *p <= seen * (1.0 + 1e-9)).sum::<f64>().min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(passed: u32, of: u32) -> Count {
        Count { passed, of }
    }

    #[test]
    fn intervals_are_the_known_ones() {
        let (low, high) = count(8, 10).wilson();
        assert!((low - 0.490).abs() < 0.001 && (high - 0.943).abs() < 0.001, "{low} {high}");
        let (low, high) = count(2, 10).wilson();
        assert!((low - 0.057).abs() < 0.001 && (high - 0.510).abs() < 0.001, "{low} {high}");
        assert_eq!(count(0, 0).wilson(), (0.0, 1.0));
    }

    #[test]
    fn fisher_gives_the_known_values() {
        assert!((fisher(count(0, 5), count(5, 5)) - 2.0 / 252.0).abs() < 1e-9);
        assert!((fisher(count(0, 5), count(4, 5)) - 12.0 / 252.0).abs() < 1e-3 + 1e-9);
        assert!((fisher(count(3, 5), count(3, 5)) - 1.0).abs() < 1e-9);
        assert!((fisher(count(1, 1), count(0, 1)) - 1.0).abs() < 1e-9, "one try each proves nothing");
        assert!((fisher(count(0, 0), count(0, 0)) - 1.0).abs() < 1e-9);
    }
}
