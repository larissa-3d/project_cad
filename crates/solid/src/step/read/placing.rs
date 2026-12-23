//! Where a file places what it holds. A solid stands where its representation
//! writes it, then is taken up by each item-defined transformation placing
//! that representation, or one sharing its coordinates, in another: from the
//! frame it names among the placed one's items onto the one among the other's.
//! A solid stands once for each way up from its representation to one placed
//! in nothing. A placement by any other operator, between frames the two do
//! not hold, against what the product structure says, or coming back on itself
//! is not read. Nothing applies a mapped item either, so a file is declined
//! where one takes elsewhere a representation on a solid's way up, or one
//! holding a mapped item of such a representation however far, or takes one
//! into another where either is placed in a third, rather than read with that
//! solid where it does not stand or missing where it does. A mapped item's two
//! frames are read as written, each in the units of its own representation,
//! and a map of any other kind than a representation map is not read. One whose
//! map starts from a camera is a saved view, which places nothing. A solid
//! is read from the first representation listing it: one listed by another
//! too, either placed, is declined as well.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use glam::{DAffine3, DMat3, DVec3};

use super::Exchange;
use super::occurring::backwards;
use super::text::Value;
use super::units::Holders;
use crate::step::Unread;

/// The placements of a file, each representation going by one name with all
/// those sharing its coordinates.
pub(super) struct Placements {
    names: BTreeMap<usize, usize>,
    /// Those placing each representation in another, in the order of their
    /// relationships.
    above: BTreeMap<usize, Vec<Placement>>,
}

struct Placement {
    parent: usize,
    /// None where the product structure names neither end as the one placed.
    written: Option<Written>,
}

/// What a relationship writes of a placement: its two representations, its
/// operator, and whether it is the second that is placed.
#[derive(Clone, Copy)]
struct Written {
    between: [usize; 2],
    operator: usize,
    backwards: bool,
}

/// A step of the walk up the placements: onto a representation, moved there by
/// what was walked, and back off it.
enum Step {
    Up(usize, DAffine3),
    Back(usize),
}

impl Exchange {
    /// The motions from the coordinates of `representation` to where the file
    /// places them, one for each way up to a representation placed in nothing,
    /// those through an earlier relationship first. None where a placement on
    /// a way is not read or comes back on itself, or where there are more ways
    /// than `most`. Each representation on a way is added to `walked`, by its
    /// name.
    pub(super) fn placed_from(
        &mut self,
        placements: &Placements,
        representation: usize,
        most: usize,
        walked: &mut BTreeSet<usize>,
    ) -> Result<Option<Vec<DAffine3>>, Unread> {
        let mut placed = Vec::new();
        let mut way = BTreeSet::new();
        let start = placements.name(representation);
        let mut steps = vec![Step::Up(start, DAffine3::IDENTITY)];
        while let Some(step) = steps.pop() {
            let (representation, motion) = match step {
                Step::Up(representation, motion) => (representation, motion),
                Step::Back(representation) => {
                    way.remove(&representation);
                    continue;
                }
            };
            if !way.insert(representation) {
                return Ok(None);
            }
            steps.push(Step::Back(representation));
            walked.insert(representation);
            let Some(above) = placements.above.get(&representation) else {
                if placed.len() == most {
                    return Ok(None);
                }
                placed.push(motion);
                continue;
            };
            for placement in above.iter().rev() {
                let Some(written) = placement.written else {
                    return Ok(None);
                };
                let Some(further) = self.motion(written)? else {
                    return Ok(None);
                };
                steps.push(Step::Up(placement.parent, further * motion));
            }
        }
        Ok(Some(placed))
    }

    /// Each relationship of the file that carries a transformation, as a
    /// placement of one of its representations in the other.
    pub(super) fn placements(&self) -> Result<Placements, Unread> {
        let names = self.names();
        let occurrences = self.occurrences(&names);
        let mut placements = Placements {
            names,
            above: BTreeMap::new(),
        };
        for &number in self.instances.keys() {
            let Some(related) =
                self.part(number, "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION")
            else {
                continue;
            };
            // The operator comes last, and the two representations are in the
            // record itself where the instance is not a complex one.
            let operator = related.reference(related.values.len().saturating_sub(1))?;
            let between = (self.part(number, "REPRESENTATION_RELATIONSHIP")).unwrap_or(related);
            let between = [between.reference(2)?, between.reference(3)?];
            let ends = between.map(|end| placements.name(end));
            let said = backwards(occurrences.get(&number), ends);
            // Where neither way is the one, both ends are held to be placed.
            for placed in [false, true] {
                if said.is_some_and(|said| said != placed) {
                    continue;
                }
                let [child, parent] = if placed { [ends[1], ends[0]] } else { ends };
                let written = said.map(|backwards| Written {
                    between,
                    operator,
                    backwards,
                });
                let above = placements.above.entry(child).or_default();
                above.push(Placement { parent, written });
            }
        }
        Ok(placements)
    }

    /// The name of each representation sharing its coordinates with others:
    /// those a relationship with no transformation links, however far, go by
    /// one.
    fn names(&self) -> BTreeMap<usize, usize> {
        let mut linked: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for records in self.instances.values() {
            if let [record] = records.as_slice()
                && matches!(
                    record.keyword.as_str(),
                    "SHAPE_REPRESENTATION_RELATIONSHIP" | "REPRESENTATION_RELATIONSHIP"
                )
                && let [_, _, Value::Reference(one), Value::Reference(other)] =
                    record.values.as_slice()
            {
                linked.entry(*one).or_default().push(*other);
                linked.entry(*other).or_default().push(*one);
            }
        }
        let mut names = BTreeMap::new();
        for &name in linked.keys() {
            let mut reached = vec![name];
            while let Some(representation) = reached.pop() {
                if let Entry::Vacant(unnamed) = names.entry(representation) {
                    unnamed.insert(name);
                    reached.extend(linked.get(&representation).into_iter().flatten());
                }
            }
        }
        names
    }

    /// The motion taking the placed frame onto the other, each read in the
    /// units of the representation holding it, whichever of the two the
    /// operator names first: none for an operator not read.
    fn motion(&mut self, written: Written) -> Result<Option<DAffine3>, Unread> {
        let Some(operator) = self.part(written.operator, "ITEM_DEFINED_TRANSFORMATION") else {
            return Ok(None);
        };
        let (first, second) = (operator.reference(2)?, operator.reference(3)?);
        for (one, other) in [(first, second), (second, first)] {
            if let (Some(one), Some(other)) = (
                self.frame(written.between[0], one)?,
                self.frame(written.between[1], other)?,
            ) {
                let (from, onto) = if written.backwards {
                    (other, one)
                } else {
                    (one, other)
                };
                return Ok(Some(onto * from.inverse()));
            }
        }
        Ok(None)
    }

    /// The frame of the placement `item` of `representation`, in its units:
    /// none where it holds no such item, or one that is no placement read.
    fn frame(&mut self, representation: usize, item: usize) -> Result<Option<DAffine3>, Unread> {
        let representation = self.entity(representation)?;
        if !representation.references(1)?.contains(&item) {
            return Ok(None);
        }
        let context = representation.reference(2)?;
        Ok(self.seat_in(context, item)?.map(|[origin, axis, across]| {
            let turned = DMat3::from_cols(across, axis.cross(across), axis);
            DAffine3::from_mat3_translation(turned, origin)
        }))
    }

    /// Whether a mapped item of the file takes from its own placement onto
    /// one that stands elsewhere one of the representations `walked` names,
    /// or one holding a mapped item of those, however far, or takes one of
    /// them into a representation where either is placed in another, the
    /// representations holding each item being those `holders` lists.
    pub(super) fn maps_elsewhere(
        &mut self,
        placements: &Placements,
        holders: &Holders,
        walked: &BTreeSet<usize>,
    ) -> Result<bool, Unread> {
        let mut mapping: BTreeMap<usize, Vec<[usize; 3]>> = BTreeMap::new();
        for &number in self.instances.keys() {
            let Some(mapped) = self.part(number, "MAPPED_ITEM") else {
                continue;
            };
            let map = mapped.reference(1)?;
            if self.starts_from_a_camera(map) {
                continue;
            }
            let of = placements.name(self.entity(map)?.reference(1)?);
            let item = [number, map, mapped.reference(2)?];
            mapping.entry(of).or_default().push(item);
        }
        let mut counted = walked.clone();
        let mut counting: Vec<usize> = walked.iter().copied().collect();
        while let Some(representation) = counting.pop() {
            for &[item, map, target] in mapping.get(&representation).into_iter().flatten() {
                let held = holders.get(&item).map_or(&[][..], Vec::as_slice);
                // Even in place, where either end is placed the holder stands
                // the solid somewhere its own way up, the only one read, does
                // not lead.
                if placements.placed(representation)
                    || held.iter().any(|&(holder, _)| placements.placed(holder))
                    || self.maps_away(map, target, held)?
                {
                    return Ok(true);
                }
                let names = held.iter().map(|&(holder, _)| placements.name(holder));
                counting.extend(names.filter(|&holder| counted.insert(holder)));
            }
        }
        Ok(false)
    }

    fn starts_from_a_camera(&self, map: usize) -> bool {
        (self.entity(map))
            .and_then(|map| self.entity(map.reference(0)?))
            .is_ok_and(|origin| origin.keyword.starts_with("CAMERA_MODEL"))
    }

    /// Whether the mapped item onto `target` by `map` takes what it maps from
    /// its own frame onto one standing elsewhere in any of the representations
    /// `held` lists with their contexts, each frame read in the units of the
    /// representation it is in. A map of any other kind is not read, and does.
    fn maps_away(
        &mut self,
        map: usize,
        target: usize,
        held: &[(usize, usize)],
    ) -> Result<bool, Unread> {
        let map = self.entity(map)?;
        if map.keyword != "REPRESENTATION_MAP" {
            return Ok(true);
        }
        let (origin, mapped) = (map.reference(0)?, map.reference(1)?);
        let context = self.entity(mapped)?.reference(2)?;
        let from = self.seat_in(context, origin)?;
        for &(_, context) in held {
            if from.is_none() || self.seat_in(context, target)? != from {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The seat of `item` in the units `context` assigns, where the file
    /// writes it rather than where it places the solid read last.
    fn seat_in(&mut self, context: usize, item: usize) -> Result<Option<[DVec3; 3]>, Unread> {
        self.read_in(context)?;
        self.placed = DAffine3::IDENTITY;
        Ok(self.seat(item))
    }

    /// The origin of a placement, its axis, and its reference direction made
    /// square to the axis, a direction left unset being the standard's own.
    fn seat(&self, number: usize) -> Option<[DVec3; 3]> {
        let placement = self.expect(number, "AXIS2_PLACEMENT_3D").ok()?;
        let along = |rank: usize, unset: DVec3| match placement.value(rank) {
            Ok(Value::Unset) => Some(unset),
            _ => self.direction(placement.reference(rank).ok()?).ok(),
        };
        let origin = self.point(placement.reference(1).ok()?).ok()?;
        let axis = along(2, DVec3::Z)?;
        let reference = along(3, DVec3::X)?;
        let across = (reference - axis * axis.dot(reference)).try_normalize()?;
        Some([origin, axis, across])
    }
}

impl Placements {
    /// The names of the representations `held` lists a solid in, with their
    /// contexts: none where there are several, one of them placed in another,
    /// for the solid is read from the first alone.
    pub(super) fn listing(&self, held: &[(usize, usize)]) -> Option<BTreeSet<usize>> {
        let names: BTreeSet<usize> = held.iter().map(|&(holder, _)| self.name(holder)).collect();
        (names.len() == 1 || !names.iter().any(|&name| self.placed(name))).then_some(names)
    }

    fn placed(&self, representation: usize) -> bool {
        self.above.contains_key(&self.name(representation))
    }

    fn name(&self, representation: usize) -> usize {
        *self.names.get(&representation).unwrap_or(&representation)
    }
}
