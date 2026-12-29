//! What a trait taken to be copied brings with it: its two ends, taken and let
//! go with it.

use crate::element::Element;
use crate::sketch::{PointId, Sketch};

impl Sketch {
    /// The ends an element brings in with it: a trait's two, nothing for
    /// anything else, whose points follow it unasked.
    pub fn ends_brought_by(&self, element: Element) -> Vec<PointId> {
        match element {
            Element::Segment(side) => self
                .segments()
                .get(side.0)
                .map_or_else(Vec::new, |side| vec![side.start, side.end]),
            _ => Vec::new(),
        }
    }

    /// What taking `element` adds to what is `held`: the element first, then
    /// the ends it brings in that are not held already. Nothing for one that is
    /// held.
    pub fn taken_with(&self, element: Element, held: &[Element]) -> Vec<Element> {
        if held.contains(&element) {
            return Vec::new();
        }
        let mut taken = vec![element];
        for end in self
            .ends_brought_by(element)
            .into_iter()
            .map(Element::Point)
        {
            if !held.contains(&end) && !taken.contains(&end) {
                taken.push(end);
            }
        }
        taken
    }

    /// The elements of a pattern still drawn, without the ends a trait brought
    /// in that is gone, unless a trait still drawn stands on them.
    pub fn still_taken(&self, elements: Vec<Element>) -> Vec<Element> {
        let (drawn, gone): (Vec<Element>, Vec<Element>) = elements
            .into_iter()
            .partition(|element| self.is_drawn(*element));
        let ends_of = |element: &Element| self.ends_brought_by(*element);
        let held: Vec<PointId> = drawn.iter().flat_map(ends_of).collect();
        let left: Vec<PointId> = gone
            .iter()
            .flat_map(ends_of)
            .filter(|end| !held.contains(end))
            .collect();
        drawn
            .into_iter()
            .filter(|element| !matches!(element, Element::Point(end) if left.contains(end)))
            .collect()
    }
}
