//! What a set of equations genuinely says, and what it leaves free.
//!
//! Gram–Schmidt over the gradients answers both questions. It reads nothing of
//! an equation but its gradient — never the error, never what is drawn — so it
//! is kept apart from the solver that runs it, and tested on its own.

use crate::equation::Equation;

/// The columns of a row that are not nought and what they hold, in ascending
/// order: sums over them come to the same as over the whole row, to the bit.
type Touched = Vec<(usize, f64)>;

/// An equation, or a gauge, read once to be held against many: its columns that
/// are not nought, and its length.
pub(crate) struct Reading<'a> {
    gradient: &'a [f64],
    pub(crate) touched: Touched,
    norm: f64,
}

impl<'a> Reading<'a> {
    pub(crate) fn of(equation: &'a Equation) -> Self {
        Self {
            gradient: &equation.gradient,
            touched: touched(&equation.gradient),
            norm: norm(&equation.gradient),
        }
    }

    /// What [`turns_nothing`] says of the two, to the bit while every slope is finite.
    pub(crate) fn turns_nothing(&self, gauge: &Reading) -> bool {
        #[cfg(test)]
        counting::read(self.touched.len());
        let projection: f64 = (self.touched.iter())
            .map(|&(column, value)| value * gauge.gradient[column])
            .sum();
        is_square_to(projection, self.norm * gauge.norm)
    }
}

fn touched(row: &[f64]) -> Touched {
    #[cfg(test)]
    counting::read(row.len());
    (row.iter().copied().enumerate())
        .filter(|(_, value)| *value != 0.0)
        .collect()
}

/// How many of a set of equations are genuinely independent.
///
/// Gram–Schmidt: each row is stripped of whatever the earlier rows already
/// said; what is left over, if anything, is new information. This is what tells
/// a constraint that adds nothing from one that pins a shape down further —
/// counting constraints could never see that a triangle's third side follows
/// from its other sides and angles.
pub(crate) fn rank(equations: &[Equation]) -> usize {
    independent_rows(equations, None).0
}

/// The ways the drawing can still move without breaking anything.
///
/// Each returned vector is a direction the coordinates may travel in. Where a
/// point has no component in any of them, it cannot move at all: that point is
/// settled, whatever the rest of the drawing is doing. This is what lets one
/// line be shown as fixed while its neighbour is still loose.
pub(crate) fn null_space(
    equations: &[Equation],
    pinned: &[bool],
    variables: usize,
) -> Vec<Vec<f64>> {
    let mut basis: Vec<Touched> = Vec::new();
    for equation in equations {
        if let Some(row) = reduce(&equation.gradient, &basis) {
            basis.push(row);
        }
    }

    // Anything left once the constraints have had their say is free movement.
    // The free directions join the basis they are reduced against, which is
    // why one growing array does for both: the two are never read apart.
    let held = basis.len();
    for index in 0..variables {
        // A pinned point cannot move, so it is not a direction to consider.
        if pinned.get(index / 2).copied().unwrap_or(false) {
            continue;
        }
        let mut candidate = vec![0.0; variables];
        candidate[index] = 1.0;

        if let Some(direction) = reduce(&candidate, &basis) {
            basis.push(direction);
        }
    }
    (basis[held..].iter())
        .map(|touched| {
            let mut direction = vec![0.0; variables];
            for &(column, value) in touched {
                direction[column] = value;
            }
            direction
        })
        .collect()
}

/// True when `candidate` says nothing the others do not already say.
pub(crate) fn is_dependent(equations: &[Equation], candidate: &Equation) -> bool {
    independent_rows(equations, Some(candidate)).1
}

/// Whether an equation says nothing about which way round the drawing sits.
///
/// A dimension taken against an axis already fixes the orientation; adding the
/// implicit rule on top of it would take away a freedom twice and report a
/// drawing as more settled than it is.
pub(crate) fn turns_nothing(equation: &Equation, gauge: &Equation) -> bool {
    #[cfg(test)]
    counting::read(equation.gradient.len());
    let projection: f64 = equation
        .gradient
        .iter()
        .zip(&gauge.gradient)
        .map(|(a, b)| a * b)
        .sum();
    is_square_to(projection, norm(&equation.gradient) * norm(&gauge.gradient))
}

fn is_square_to(projection: f64, sizes: f64) -> bool {
    sizes < 1e-12 || (projection / sizes).abs() < 1e-3
}

fn independent_rows(equations: &[Equation], candidate: Option<&Equation>) -> (usize, bool) {
    let mut basis: Vec<Touched> = Vec::new();

    for equation in equations {
        if let Some(row) = reduce(&equation.gradient, &basis) {
            basis.push(row);
        }
    }

    let dependent = match candidate {
        Some(candidate) => reduce(&candidate.gradient, &basis).is_none(),
        None => false,
    };
    (basis.len(), dependent)
}

/// Removes from `row` everything the basis already covers, returning what is
/// left once normalised, or `None` when nothing is.
fn reduce(row: &[f64], basis: &[Touched]) -> Option<Touched> {
    let mut residual = row.to_vec();
    let original = norm(&residual);
    if original < 1e-9 {
        return None;
    }

    for existing in basis {
        #[cfg(test)]
        counting::read(existing.len());
        let projection: f64 = (existing.iter())
            .map(|&(column, base)| residual[column] * base)
            .sum();
        if projection == 0.0 {
            continue;
        }
        #[cfg(test)]
        counting::read(existing.len());
        for &(column, base) in existing {
            residual[column] -= projection * base;
        }
    }

    let length = norm(&residual);
    // Relative to the original: a row a thousand times shorter than it started
    // is numerical dust, not information.
    if length / original < 1e-4 {
        return None;
    }
    #[cfg(test)]
    counting::read(residual.len());
    for value in &mut residual {
        *value /= length;
    }
    Some(touched(&residual))
}

pub(crate) fn norm(row: &[f64]) -> f64 {
    #[cfg(test)]
    counting::read(row.len());
    row.iter().map(|value| value * value).sum::<f64>().sqrt()
}

/// The columns of rows gone through on this thread, for the tests that hold how
/// the work grows. What is counted is said in `independence/tests.rs`.
#[cfg(test)]
pub(crate) mod counting {
    use std::cell::Cell;

    thread_local!(static READ: Cell<usize> = const { Cell::new(0) });

    pub(crate) fn read(columns: usize) {
        READ.set(READ.get() + columns);
    }

    pub(crate) fn so_far() -> usize {
        READ.get()
    }
}

#[cfg(test)]
mod tests;
