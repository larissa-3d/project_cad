//! Integrals worked out apart from the kernel's own rule.

/// The places and the weights of the rule of Gauss on 24 points over `[0, 1]`:
/// where Legendre's polynomial of that degree is nought, by Newton's method.
fn gauss() -> Vec<(f64, f64)> {
    const POINTS: usize = 24;
    let legendre = |x: f64| {
        let (mut before, mut here) = (1.0, x);
        for degree in 2..=POINTS {
            let degree = degree as f64;
            (before, here) = (
                here,
                ((2.0 * degree - 1.0) * x * here - (degree - 1.0) * before) / degree,
            );
        }
        let slope = POINTS as f64 * (x * here - before) / (x * x - 1.0);
        (here, slope)
    };
    (0..POINTS)
        .map(|rank| {
            let turn = std::f64::consts::PI * (rank as f64 + 0.75) / (POINTS as f64 + 0.5);
            let mut x = turn.cos();
            for _ in 0..8 {
                let (value, slope) = legendre(x);
                x -= value / slope;
            }
            let slope = legendre(x).1;
            let weight = 2.0 / ((1.0 - x * x) * slope * slope);
            ((x + 1.0) / 2.0, weight / 2.0)
        })
        .collect()
}

/// `∫ f` from `from` to `to`, over eight equal parts.
pub(crate) fn integral(from: f64, to: f64, f: impl Fn(f64) -> f64) -> f64 {
    let rule = gauss();
    let part = (to - from) / 8.0;
    (0..8)
        .flat_map(|rank| rule.iter().map(move |&(at, weight)| (rank, at, weight)))
        .map(|(rank, at, weight)| part * weight * f(from + part * (f64::from(rank) + at)))
        .sum()
}
