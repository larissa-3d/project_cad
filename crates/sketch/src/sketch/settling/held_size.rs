//! The size of the curve a tangency touches, held while the rule lands: a
//! circle's radius column takes no correction, and an arc, which keeps no
//! size of its own, is held to its reach by a row of its own.

use super::Sketch;
use crate::arc::ArcId;
use crate::constraints::Constraint;
use crate::equation::Equation;
use crate::laid_from::LaidFrom;

impl Sketch {
    /// Holds the size of the circle `rule` touches, unless it was laid from
    /// nowhere, as the circle tool lays its own, which shares the gap with it.
    pub(super) fn hold_the_size(&mut self, rule: Constraint) {
        if let Constraint::Tangent { circle, from, .. } = rule
            && from != LaidFrom::Nowhere
        {
            self.held.sizes.push(circle);
        }
    }

    /// The same for the arc `rule` touches, and whether there is one.
    pub(super) fn hold_the_arc_size(&mut self, rule: Constraint) -> bool {
        let Constraint::ArcTangent { arc, from, .. } = rule else {
            return false;
        };
        if from == LaidFrom::Nowhere {
            return false;
        }
        let radius = self.arc_radius(arc);
        self.held.arcs.push((arc, radius));
        true
    }

    pub(super) fn let_go_of_the_sizes(&mut self) {
        self.held.sizes.clear();
        self.held.arcs.clear();
    }

    /// Takes the correction away from the sizes of the circles held while a
    /// rule lands: a pin speaks of a point, and a circle's size is not one.
    pub(crate) fn hold_sizes(&self, equation: &mut Equation) {
        #[cfg(test)]
        crate::solver::visits::correcting(self.held.sizes.len());
        for circle in &self.held.sizes {
            if let Some(column) = self.radius_column(*circle) {
                equation.gradient[column] = 0.0;
            }
        }
    }

    /// The reach an arc is held to while a rule lands, if it is.
    pub(crate) fn held_arc_size(&self, arc: ArcId) -> Option<f64> {
        self.held
            .arcs
            .iter()
            .find(|(held, _)| *held == arc)
            .map(|(_, radius)| *radius)
    }
}
