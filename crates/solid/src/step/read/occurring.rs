//! Which of the two representations of a relationship is placed in the other,
//! as the product structure tells it: the relationship is the shape of an
//! occurrence of one product definition in another, and each definition's
//! shape is a representation.

use std::collections::{BTreeMap, BTreeSet};

use super::Exchange;

/// The names of the representations of the product a relationship places, and
/// of the one it places it in.
pub(super) type Occurrence = [BTreeSet<usize>; 2];

/// Whether `occurrence` places the second of `ends` in the first: not where it
/// says nothing of them, which leaves the first placed in the second, and none
/// where it names them neither way.
pub(super) fn backwards(occurrence: Option<&Occurrence>, ends: [usize; 2]) -> Option<bool> {
    let Some([child, parent]) = occurrence else {
        return Some(false);
    };
    let says = |placed, within| child.contains(&placed) && parent.contains(&within);
    let [first, second] = ends;
    if says(first, second) {
        Some(false)
    } else {
        says(second, first).then_some(true)
    }
}

impl Exchange {
    /// The occurrence each relationship is the shape of, where both its
    /// definitions have a representation, each by the name `names` gives it.
    pub(super) fn occurrences(
        &self,
        names: &BTreeMap<usize, usize>,
    ) -> BTreeMap<usize, Occurrence> {
        let mut shapes: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for &number in self.instances.keys() {
            let Some(shape) = self.part(number, "SHAPE_DEFINITION_REPRESENTATION") else {
                continue;
            };
            let definition = shape.reference(0).ok().and_then(|of| self.defined(of));
            if let (Some(definition), Ok(representation)) = (definition, shape.reference(1)) {
                let name = names.get(&representation).unwrap_or(&representation);
                shapes.entry(definition).or_default().insert(*name);
            }
        }
        let mut occurrences = BTreeMap::new();
        for &number in self.instances.keys() {
            let Some(dependent) = self.part(number, "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION")
            else {
                continue;
            };
            let usage = (dependent.reference(1).ok())
                .and_then(|of| self.defined(of))
                .and_then(|usage| self.part(usage, "NEXT_ASSEMBLY_USAGE_OCCURRENCE"));
            let (Ok(relationship), Some(usage)) = (dependent.reference(0), usage) else {
                continue;
            };
            // The related definition, the child, comes after the relating one.
            let ends = [4, 3].map(|rank| shapes.get(&usage.reference(rank).ok()?).cloned());
            if let [Some(child), Some(parent)] = ends {
                occurrences.insert(relationship, [child, parent]);
            }
        }
        occurrences
    }

    /// What a property definition, a shape's among them, is the property of.
    fn defined(&self, property: usize) -> Option<usize> {
        self.entity(property).ok()?.reference(2).ok()
    }
}
