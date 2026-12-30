//! One row of the system the drawing has to satisfy, and the buffer it is
//! written into.

use std::cell::RefCell;

use glam::DVec2;

use crate::sketch::PointId;
#[cfg(test)]
use crate::solver::visits;

/// Which family a row of the system belongs to.
///
/// The order is the one the equations are written in, and it is read back in
/// more than one place. Naming it once is what stops a second reader from going
/// on believing there are only dimensions and rules.
pub(crate) enum Row {
    /// A line a drag keeps where it lies. First, so that the sweep lays the
    /// kept lines before any rule reads the shape they give it.
    Kept(usize),
    Dimension(usize),
    Rule(usize),
    Arc(usize),
    Ellipse(usize),
}

/// The row an index names, given how many of the first four families there
/// are.
pub(crate) fn row_at(
    index: usize,
    kept: usize,
    dimensions: usize,
    rules: usize,
    arcs: usize,
) -> Row {
    let Some(index) = index.checked_sub(kept) else {
        return Row::Kept(index);
    };
    let Some(past_dimensions) = index.checked_sub(dimensions) else {
        return Row::Dimension(index);
    };
    let Some(past_rules) = past_dimensions.checked_sub(rules) else {
        return Row::Rule(past_dimensions);
    };
    match past_rules.checked_sub(arcs) {
        Some(ellipse) => Row::Ellipse(ellipse),
        None => Row::Arc(past_rules),
    }
}

/// One equation the drawing has to satisfy, linearised around its current
/// shape: how far off it is, and how each coordinate would change that.
///
/// Gradients are analytic rather than sampled: they are short to write for
/// lengths and angles, exact, and the solver runs them hundreds of times.
pub(crate) struct Equation {
    /// Current value minus the wanted one. Zero when satisfied.
    pub error: f64,
    /// Whether that error is an angle rather than a length. An angle is judged
    /// on its own: dividing radians by the size of the drawing let a big
    /// drawing be declared settled with its corners a tenth of a degree out.
    pub angular: bool,
    /// Change of `error` per unit change of each coordinate, laid out as
    /// x0, y0, x1, y1, …
    ///
    /// Written through `add` and `add_radius`, which list what they touch: a
    /// column written past them is neither corrected nor cleared.
    pub gradient: Vec<f64>,
    pub(crate) columns: Columns,
}

/// The points and the sizes of circles a row speaks of, each once and in the
/// order of its columns: a sum over them adds up, to the last bit, what it
/// would over the whole row.
#[derive(Default)]
pub(crate) struct Columns {
    /// The first points of the drawing, a bit each: on a sketch of a few
    /// curves, keeping a list costs more than it saves.
    near: u64,
    /// The points past those, then the columns of the sizes.
    far: Vec<usize>,
    /// How many of `far` are sizes.
    sizes: usize,
}

impl Columns {
    fn point(&mut self, point: usize) {
        match 1_u64.checked_shl(point as u32) {
            Some(bit) => self.near |= bit,
            None => _ = keep_in_order(&mut self.far, point),
        }
    }

    fn size(&mut self, column: usize) {
        self.sizes += usize::from(keep_in_order(&mut self.far, column));
    }

    pub(crate) fn points(&self) -> Points<'_> {
        Points {
            near: self.near,
            far: self.far[..self.far.len() - self.sizes].iter(),
        }
    }

    /// The columns of the sizes.
    pub(crate) fn sizes(&self) -> &[usize] {
        &self.far[self.far.len() - self.sizes..]
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.near.count_ones() as usize + self.far.len()
    }
}

pub(crate) struct Points<'a> {
    near: u64,
    far: std::slice::Iter<'a, usize>,
}

impl Iterator for Points<'_> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        if self.near == 0 {
            return self.far.next().copied();
        }
        let point = self.near.trailing_zeros() as usize;
        self.near &= self.near - 1;
        Some(point)
    }
}

thread_local! {
    /// Rows the sweep has finished with, cleared, and the lists of the columns
    /// they touched. One correction wants a buffer exactly as long as the last
    /// one did, four hundred times over, and the allocator has nothing to add to
    /// that. Only what writes every row of the drawing in turn gives one back:
    /// everywhere else an equation is short-lived and freeing it is right.
    static SPARE: RefCell<Vec<(Vec<f64>, Vec<usize>)>> = const { RefCell::new(Vec::new()) };
}

/// How many buffers are worth keeping. A correction holds three at once at the
/// most — a tangency asks for the largest number of them.
const SPARES_KEPT: usize = 4;

impl Equation {
    pub(crate) fn new(variables: usize) -> Self {
        let (mut gradient, far) = SPARE
            .with(|spare| spare.borrow_mut().pop())
            .unwrap_or_default();
        #[cfg(test)]
        visits::reading(variables.saturating_sub(gradient.len()));
        gradient.resize(variables, 0.0);
        Self {
            error: 0.0,
            angular: false,
            gradient,
            columns: Columns {
                far,
                ..Columns::default()
            },
        }
    }

    /// Hands the buffers back to whoever writes the next equation.
    pub(crate) fn recycle(mut self) {
        self.clear();
        SPARE.with(|spare| {
            let mut spare = spare.borrow_mut();
            if spare.len() < SPARES_KEPT {
                spare.push((self.gradient, self.columns.far));
            }
        });
    }

    fn clear(&mut self) {
        #[cfg(test)]
        visits::reading(self.columns.len());
        for point in self.columns.points() {
            self.gradient[point * 2] = 0.0;
            self.gradient[point * 2 + 1] = 0.0;
        }
        #[cfg(test)]
        visits::reading(self.columns.sizes);
        for &column in self.columns.sizes() {
            self.gradient[column] = 0.0;
        }
        self.columns.near = 0;
        self.columns.far.clear();
        self.columns.sizes = 0;
    }

    /// How far off this equation is, in a unit that means the same thing for
    /// every kind of dimension: a share of the drawing's size. An angular
    /// error of a radian displaces the far side of the drawing by about the
    /// drawing's size, so radians unscaled already read as that share, and
    /// one stop line holds lengths and angles alike.
    pub(crate) fn off_by(&self, scale: f64) -> f64 {
        match self.angular {
            true => self.error.abs(),
            false => self.error.abs() / scale,
        }
    }

    pub(crate) fn add(&mut self, point: PointId, value: DVec2) {
        self.gradient[point.0 * 2] += value.x;
        self.gradient[point.0 * 2 + 1] += value.y;
        self.columns.point(point.0);
    }

    /// Leaves the correction to one point, and takes it away from everything
    /// else the equation speaks of.
    ///
    /// What a rule holding a point on a curve asks: the point follows the
    /// curve, and never the other way round.
    pub(crate) fn hold_to(&mut self, point: PointId) {
        #[cfg(test)]
        visits::correcting(self.columns.len());
        let kept = DVec2::new(self.gradient[point.0 * 2], self.gradient[point.0 * 2 + 1]);
        self.clear();
        self.add(point, kept);
    }

    /// The size of a circle is an unknown like any other: the columns after the
    /// coordinates are the radii, one apiece.
    pub(crate) fn add_radius(&mut self, at: usize, value: f64) {
        self.gradient[at] += value;
        self.columns.size(at);
    }

    /// Takes the correction away from the points that must not move.
    pub(crate) fn pin(&mut self, pinned: &[bool]) {
        #[cfg(test)]
        visits::reading(self.columns.len());
        for point in self.columns.points().filter(|point| pinned[*point]) {
            self.gradient[point * 2] = 0.0;
            self.gradient[point * 2 + 1] = 0.0;
        }
    }

    /// The squared gradient below which the equation has nothing left to push
    /// on, in the units its own gradient is written in.
    ///
    /// A length reads as a length over a length and does not answer to the size
    /// of the drawing; an angle reads as radians over a length and does, so the
    /// same corner in a drawing a million units across is written with a
    /// gradient a million times smaller. An absolute figure here declares the
    /// large drawing's angles flat and leaves them where they are.
    pub(crate) fn flat_below(&self, scale: f64) -> f64 {
        match self.angular {
            true => 1e-12 / (scale * scale),
            false => 1e-12,
        }
    }

    /// How moving `point` changes the error.
    pub(crate) fn slope(&self, point: usize) -> DVec2 {
        DVec2::from_slice(&self.gradient[point * 2..])
    }

    /// Whether the equation has anything to ask of `point`.
    pub(crate) fn pushes(&self, point: usize) -> bool {
        let slope = self.slope(point);
        slope.x.abs() > 1e-12 || slope.y.abs() > 1e-12
    }

    pub(crate) fn norm_squared(&self) -> f64 {
        let mut norm = 0.0;
        #[cfg(test)]
        visits::correcting(self.columns.len());
        for point in self.columns.points() {
            let slope = self.slope(point);
            norm = norm + slope.x * slope.x + slope.y * slope.y;
        }
        #[cfg(test)]
        visits::correcting(self.columns.sizes);
        for &column in self.columns.sizes() {
            norm += self.gradient[column] * self.gradient[column];
        }
        norm
    }
}

/// Appends a row to those of its entry. Not `extend`, which moves the row once
/// more: a drawing of a few curves pays a twentieth of its solve for that.
pub(crate) fn write(row: Option<Equation>, into: &mut Vec<Equation>) {
    if let Some(row) = row {
        into.push(row);
    }
}

/// Lays `one` where it goes and says so, unless it is there already. Out of
/// line: a row of the first points never comes here.
#[inline(never)]
pub(crate) fn keep_in_order(list: &mut Vec<usize>, one: usize) -> bool {
    match list.binary_search(&one) {
        Ok(_) => false,
        Err(seat) => {
            list.insert(seat, one);
            true
        }
    }
}
