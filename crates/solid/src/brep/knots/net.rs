//! A net of poles over the unit square: a polynomial in Bernstein's form, or
//! the poles of a spline before it is cut into such pieces. What it holds is
//! an average of its poles, so a bound on every pole is one on all of it.

use std::ops::{Add, Mul};

pub trait Pole: Copy + Default + Add<Output = Self> + Mul<f64, Output = Self> {}
impl<T: Copy + Default + Add<Output = T> + Mul<f64, Output = T>> Pole for T {}

/// `counts[0]` rows of `counts[1]` poles, row by row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Net<T> {
    pub counts: [usize; 2],
    pub poles: Vec<T>,
}

impl<T: Pole> Net<T> {
    /// Every line of poles running `way`, each made into another by `of`.
    pub fn along<R: Pole>(&self, way: usize, of: impl Fn(&[T]) -> Vec<R>) -> Net<R> {
        let [rows, columns] = self.counts;
        let row = |row: usize| &self.poles[row * columns..][..columns];
        if way == 1 {
            let lines: Vec<Vec<R>> = (0..rows).map(|at| of(row(at))).collect();
            return Net {
                counts: [rows, lines.first().map_or(0, Vec::len)],
                poles: lines.concat(),
            };
        }
        let lines: Vec<Vec<R>> = (0..columns)
            .map(|column| of(&(0..rows).map(|at| row(at)[column]).collect::<Vec<T>>()))
            .collect();
        let longer = lines.first().map_or(0, Vec::len);
        Net {
            counts: [longer, columns],
            poles: (0..longer)
                .flat_map(|at| lines.iter().map(move |line| line[at]))
                .collect(),
        }
    }

    pub fn map<R>(&self, of: impl Fn(T) -> R) -> Net<R> {
        Net {
            counts: self.counts,
            poles: self.poles.iter().map(|&pole| of(pole)).collect(),
        }
    }

    pub fn at(&self, at: [f64; 2]) -> T {
        let [first, second] = [0, 1].map(|way| shares(self.counts[way], at[way]));
        self.weighed(&first, &second)
    }

    /// The sum of the poles, each times what its row and its column weigh.
    pub fn weighed(&self, first: &[f64], second: &[f64]) -> T {
        (first.iter())
            .flat_map(|one| second.iter().map(move |other| one * other))
            .zip(&self.poles)
            .fold(T::default(), |sum, (share, &pole)| sum + pole * share)
    }

    /// The derivative along `way`; no pole at all where nothing runs that way.
    pub fn run(&self, way: usize) -> Net<T> {
        self.along(way, |line| {
            let degree = line.len().saturating_sub(1) as f64;
            (line.windows(2))
                .map(|pair| (pair[1] + pair[0] * -1.0) * degree)
                .collect()
        })
    }

    /// The side where `way` starts, or ends where `last`.
    pub fn side(&self, way: usize, last: bool) -> Net<T> {
        self.along(way, |line| {
            vec![if last { line[line.len() - 1] } else { line[0] }]
        })
    }

    /// The first half and the second along `way`.
    pub fn halved(&self, way: usize) -> [Net<T>; 2] {
        self.parted(way, 0.5)
    }

    /// What stands before the `share` of the way along `way`, and what stands
    /// after it.
    pub fn parted(&self, way: usize, share: f64) -> [Net<T>; 2] {
        [false, true].map(|after| {
            let mut net = self.clone();
            net.keep(way, share, after);
            net
        })
    }

    /// Keeps only what stands before the `share` of the way along `way`, or
    /// `after` it.
    pub fn keep(&mut self, way: usize, share: f64, after: bool) {
        let [rows, columns] = self.counts;
        let (long, lines, step, next) = if way == 0 {
            (rows, columns, columns, 1)
        } else {
            (columns, rows, 1, columns)
        };
        for line in 0..lines {
            let rank = |at: usize| line * next + at * step;
            for round in 1..long {
                let mean = |poles: &[T], at: usize| {
                    poles[rank(at)] * (1.0 - share) + poles[rank(at + 1)] * share
                };
                if after {
                    for at in 0..long - round {
                        self.poles[rank(at)] = mean(&self.poles, at);
                    }
                } else {
                    for at in (round..long).rev() {
                        self.poles[rank(at)] = mean(&self.poles, at - 1);
                    }
                }
            }
        }
    }

    /// The product, `of` multiplying one value by another.
    pub fn times<U: Pole, R: Pole>(&self, other: &Net<U>, of: impl Fn(T, U) -> R) -> Net<R> {
        let counts = [0, 1].map(|way| self.counts[way] + other.counts[way] - 1);
        let mixed = [0, 1].map(|way| {
            let [one, two, both] = [self.counts[way], other.counts[way], counts[way]]
                .map(|count| binomials(count - 1));
            (0..one.len())
                .map(|i| {
                    (0..two.len())
                        .map(|j| one[i] * two[j] / both[i + j])
                        .collect()
                })
                .collect::<Vec<Vec<f64>>>()
        });
        let mut poles = vec![R::default(); counts[0] * counts[1]];
        for (rank, &one) in self.poles.iter().enumerate() {
            let [i, j] = [rank / self.counts[1], rank % self.counts[1]];
            for (rank, &two) in other.poles.iter().enumerate() {
                let [k, l] = [rank / other.counts[1], rank % other.counts[1]];
                let pole = &mut poles[(i + k) * counts[1] + j + l];
                *pole = *pole + of(one, two) * (mixed[0][i][k] * mixed[1][j][l]);
            }
        }
        Net { counts, poles }
    }

    /// Whether `told` says so of every part of the net, halved each way in
    /// turn as long as it cannot tell, `halvings` times at most.
    pub fn holds(self, halvings: usize, told: impl Fn(&Net<T>) -> Option<bool>) -> bool {
        let mut left = vec![(self, 0)];
        while let Some((net, depth)) = left.pop() {
            match told(&net) {
                Some(true) => {}
                None if depth < halvings => {
                    let way = if net.counts[depth % 2] > 1 {
                        depth % 2
                    } else {
                        1 - depth % 2
                    };
                    left.extend(net.halved(way).map(|half| (half, depth + 1)));
                }
                _ => return false,
            }
        }
        true
    }
}

/// What each of `count` poles weighs at `at`.
fn shares(count: usize, at: f64) -> Vec<f64> {
    let mut held = vec![0.0; count];
    if let Some(first) = held.first_mut() {
        *first = 1.0;
    }
    for degree in 1..count {
        raise(&mut held[..=degree], at);
    }
    held
}

/// The shares of one pole more, the last of `held` being nought.
fn raise(held: &mut [f64], at: f64) {
    for rank in (1..held.len()).rev() {
        held[rank] = held[rank] * (1.0 - at) + held[rank - 1] * at;
    }
    held[0] *= 1.0 - at;
}

/// What each of `count` poles weighs at `at`, and what each of one less does.
pub fn shares_and_under(count: usize, at: f64) -> [Vec<f64>; 2] {
    let under = shares(count - 1, at);
    let mut held = under.clone();
    held.push(0.0);
    if count == 1 {
        held[0] = 1.0;
    } else {
        raise(&mut held, at);
    }
    [held, under]
}

pub fn binomials(degree: usize) -> Vec<f64> {
    (0..=degree)
        .scan(1.0, |held, rank| {
            let here = *held;
            *held *= (degree - rank) as f64 / (rank + 1) as f64;
            Some(here)
        })
        .collect()
}
