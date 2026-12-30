//! Which operation laid what another names, in a part replayed then drawn in.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use larissa_sketch::{Sketch, WorkPlane};

use crate::history::{Count, NamesIn, Operation, SectionAsked, face_ranked};
use crate::state::PartState;

/// The first of the operations listed that number was folded in: itself but for
/// what was drawn, then made one gesture.
fn folded_in(listed: &[u32], number: u32) -> Option<u32> {
    let after = listed.partition_point(|one| *one <= number);
    after.checked_sub(1).map(|at| listed[at])
}

fn counted((number, laid): &(u32, Range<usize>)) -> (u32, usize) {
    (*number, laid.len())
}

impl PartState {
    /// The operations that laid the elements and the faces the one of that number
    /// names; `listed` are the numbers of the history.
    pub(crate) fn laid_what_is_named(
        &self,
        (number, operation): (u32, &Operation),
        listed: &[u32],
    ) -> BTreeSet<u32> {
        let named = operation.as_it_changes();
        let faces = named.faces_named().into_iter();
        let mut laid: BTreeSet<u32> = faces
            .filter_map(|face| self.face_laid_by(number, face))
            .collect();
        if let Some(sketch) = named.drawing() {
            named.clone().renamed(&mut |kind, rank| {
                let by = self.element_laid_by(number, sketch, kind as usize, rank);
                laid.extend(by.and_then(|by| folded_in(listed, by)));
                Some(rank)
            });
        }
        laid
    }

    /// How many things each operation laid there, in the order of the part. What a
    /// drawing holds that none is known to have laid, all of it in a part opened on
    /// its cached geometry, is under nought.
    pub(crate) fn laid_there(&self, names: NamesIn, listed: &[u32]) -> Vec<(u32, Count)> {
        let NamesIn::Drawing(sketch) = names else {
            let pieces: BTreeMap<u32, usize> = self.replay.pieces.iter().map(counted).collect();
            let made = self.made.iter().map(counted);
            let made = made.map(|(number, faces)| {
                let pieces = pieces.get(&number).copied().unwrap_or_default();
                (number, [faces, pieces, 0, 0, 0, 0])
            });
            return made.collect();
        };
        let mut left = self.sketches.get(sketch).map(Sketch::places);
        let mut there: BTreeMap<u32, Count> = BTreeMap::new();
        let laid = self.replay.laid.iter().chain(&self.replay.drawn);
        for laid in laid.filter(|laid| laid.sketch == sketch) {
            let Some(number) = folded_in(listed, laid.number) else {
                continue;
            };
            let count = there.entry(number).or_default();
            for (kind, laid) in laid.places().into_iter().enumerate() {
                count[kind] += laid;
                if let Some(left) = &mut left {
                    left[kind] = left[kind].saturating_sub(laid);
                }
            }
        }
        there.insert(0, left.unwrap_or_default());
        there.into_iter().collect()
    }

    fn element_laid_by(
        &self,
        recorded: u32,
        sketch: usize,
        kind: usize,
        rank: usize,
    ) -> Option<u32> {
        let past = rank.checked_sub(Sketch::new(WorkPlane::XY).places()[kind])?;
        if let Some(named) =
            self.replay
                .under
                .named_by(recorded, NamesIn::Drawing(sketch), kind, past)
        {
            return named.ok().map(|(by, _)| by);
        }
        let mut laid = self.replay.laid.iter().chain(&self.replay.drawn);
        let laid = laid.find(|laid| {
            laid.sketch == sketch && (laid.before[kind]..laid.after[kind]).contains(&rank)
        });
        laid.map(|laid| laid.number)
    }

    fn face_laid_by(&self, recorded: u32, face: usize) -> Option<u32> {
        let (kind, rank) = face_ranked(face);
        let under = &self.replay.under;
        if let Some(named) = under.named_by(recorded, NamesIn::Matter, kind, rank) {
            return named.ok().map(|(by, _)| by);
        }
        let now = self.face_named_by(face, recorded)?;
        let mut laid = self.made.iter().chain(&self.replay.pieces);
        laid.find(|(_, faces)| faces.contains(&now))
            .map(|(by, _)| *by)
    }
}

impl Operation {
    /// The same, and those at the ends of its edges, which may be gone.
    pub(crate) fn every_face_named(&self) -> Vec<usize> {
        let mut faces = self.faces_named();
        if let Self::Blend { edges, .. } = self {
            let ends = edges.iter().flat_map(|edge| edge.ends.iter().flatten());
            faces.extend(ends.flatten().map(|face| *face as usize));
        }
        faces
    }

    /// The same with each face it names as `say` gives it.
    pub(crate) fn with_its_faces(mut self, say: &mut dyn FnMut(usize) -> usize) -> Self {
        match &mut self {
            Self::EditMatter { to, .. } => {
                **to = (**to).clone().with_its_faces(say);
            }
            Self::CreateSketch { on: Some(on), .. }
            | Self::SaveSection(SectionAsked { on: Some(on), .. })
            | Self::EditSection {
                to: SectionAsked { on: Some(on), .. },
                ..
            } => on.face = say(on.face),
            Self::Blend { edges, .. } => {
                for edge in edges {
                    let ends = edge.ends.iter_mut().flatten();
                    for face in edge.between.iter_mut().chain(ends).flatten() {
                        *face = say(*face as usize) as u32;
                    }
                }
            }
            _ => {}
        }
        self
    }

    /// The faces it names, as they were numbered when it was recorded.
    fn faces_named(&self) -> Vec<usize> {
        match self {
            Self::CreateSketch { on, .. } => on.iter().map(|on| on.face).collect(),
            Self::SaveSection(asked) | Self::EditSection { to: asked, .. } => {
                asked.on.iter().map(|on| on.face).collect()
            }
            Self::Blend { edges, .. } => {
                let sides = edges.iter().flat_map(|edge| &edge.between);
                sides.flatten().map(|face| *face as usize).collect()
            }
            _ => Vec::new(),
        }
    }
}
