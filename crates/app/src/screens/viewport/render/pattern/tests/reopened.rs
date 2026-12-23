//! What the view shows while a circular pattern already laid is reopened.
//!
//! Closes #931 — the whole transcription is in
//! `crates/app/tests/a_circular_pattern_is_reopened.rs`; this is the slice of
//! the preview.
//! - the trial holds exactly the elements the drawing holds, every copy dashed
//!   and no original —
//!   `reopened_with_its_own_values_the_trial_holds_what_the_drawing_holds_and_dashes_every_copy`
//! - count raised, the kept copies and the new ones are all dashed; lowered,
//!   the dropped copies are in the trial no more —
//!   `a_count_raised_dashes_the_kept_copies_and_the_new_ones`,
//!   `a_count_lowered_drops_the_copies_from_the_trial_and_from_the_frame`
//! - another step or centre, the copies stand at the new places only —
//!   `another_step_stands_the_copies_at_the_new_places_only`,
//!   `another_centre_stands_the_copies_at_the_new_places_only`
//! - a copy deleted by hand is not shown; a dimension or a rule on a copy does
//!   not make it solid —
//!   `a_copy_deleted_by_hand_is_not_shown`,
//!   `a_dimension_and_a_rule_on_a_copy_do_not_make_it_solid`
//! - the frame paints each copy dashed and never solid beneath —
//!   `every_copy_is_painted_dashed_and_none_is_painted_solid_as_well`
//! - the turning guides are those of the values in the panel —
//!   `the_turning_guides_are_those_of_the_values_in_the_panel`
//! - while the values lay nothing, the pattern is shown as it was laid: the
//!   drawing as it stands, no copy lost, none drawn twice —
//!   `values_that_lay_nothing_show_the_pattern_as_it_was_laid`
//! - the document is untouched by the preview —
//!   `the_preview_leaves_the_document_untouched`
//! - a new pattern's preview is as before — no test: held by
//!   `crates/app/src/screens/viewport/input/copying/preview/tests.rs`, which
//!   this slice leaves green

use glam::{DVec2, Vec3};
use larissa_part::{Operation, PartDocument, PointRef, Variables};
use larissa_prefs::config::ViewportConfig;
use larissa_prefs::theme::Theme;
use larissa_render::camera::OrbitCamera;
use larissa_sketch::{
    Constraint, DimensionTarget, Element, PointId, Preview, SegmentId, Sketch, WorkPlane,
};

use super::turning_guides;
use crate::lang::Catalogue;
use crate::screens::SketchContext;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::sketch::{CopySlot, SketchEditor};
use crate::screens::viewport::ViewScale;
use crate::screens::viewport::input::copying::{copy, reopen_pattern};
use crate::screens::viewport::render::drawing::{Shown, what_would_be_laid};
use crate::screens::viewport::visibility::Seen;

const NEAR: f64 = 1e-4;
const FROM: DVec2 = DVec2::new(10.0, 0.0);
const TO: DVec2 = DVec2::new(20.0, 0.0);
const ANOTHER_CENTRE_AT: DVec2 = DVec2::new(0.0, 6.0);
const ANOTHER_CENTRE: PointId = PointId(1);
const ORIGINAL: Element = Element::Segment(SegmentId(0));

/// A trait beside the origin and a second point to turn about, a pattern of
/// five laid about the origin at 60 degrees, and its panel reopened on it.
struct Rig {
    document: PartDocument,
    editor: SketchEditor,
    extrusion: ExtrusionState,
    lang: Catalogue,
    number: u32,
}

impl Rig {
    fn laid() -> Self {
        Self::laid_turning(60.0)
    }

    fn laid_turning(degrees: f64) -> Self {
        let mut document =
            PartDocument::new("Anneau", "2026-01-02T09:00:00Z".parse().expect("date"));
        document.apply(Operation::CreateSketch {
            plane: WorkPlane::XY,
            on: None,
        });
        document.apply(Operation::AddPoint {
            sketch: 0,
            position: ANOTHER_CENTRE_AT,
            on: Vec::new(),
        });
        document.apply(Operation::AddSegment {
            sketch: 0,
            start: PointRef::New(FROM),
            end: PointRef::New(TO),
            construction: false,
        });
        document.apply(Operation::CircularPattern {
            sketch: 0,
            elements: vec![ORIGINAL],
            centre: Sketch::ORIGIN,
            degrees: degrees.into(),
            count: 5.0.into(),
        });
        let number = *document
            .patterns_of(0)
            .last()
            .expect("the pattern is in effect");
        Self {
            document,
            editor: SketchEditor::default(),
            extrusion: ExtrusionState::default(),
            lang: Catalogue::french(),
            number,
        }
    }

    fn reopened() -> Self {
        let mut rig = Self::laid();
        rig.reopen();
        rig
    }

    fn reopen(&mut self) {
        self.editor.begin_editing(0, WorkPlane::XY);
        let number = self.number;
        reopen_pattern(&mut self.context(), number);
        assert!(
            self.editor.copy_panel().is_some(),
            "the panel is reopened on the pattern"
        );
    }

    fn context(&mut self) -> SketchContext<'_> {
        SketchContext {
            document: &mut self.document,
            editor: &mut self.editor,
            extrusion: &mut self.extrusion,
            lang: &self.lang,
        }
    }

    fn type_value(&mut self, rank: usize, text: &str) {
        self.editor.live.field(rank).text = text.to_string();
        self.editor.live.take(rank, &Variables::default(), None);
    }

    fn the_centre_clicked_at(&mut self, at: DVec2) {
        self.editor
            .copy_panel_mut()
            .expect("the panel is open")
            .activate(CopySlot::Target);
        copy(&mut self.context(), 0, at, 0.5, 0.05);
    }

    fn copies(&self) -> Vec<Element> {
        self.document.copies_of(self.number)
    }

    fn drawing(&self) -> Sketch {
        self.document.sketches()[0].clone()
    }

    /// What the view shows over the drawing: the trial of the panel if it has
    /// one.
    fn trial(&mut self) -> Option<Preview> {
        let sketch = self.drawing();
        what_would_be_laid(&sketch, &self.context(), a_view())
    }

    /// The trial, which the panel is asked to have.
    fn the_trial(&mut self) -> Preview {
        self.trial()
            .expect("the values lay copies: a trial is shown")
    }
}

fn a_view() -> ViewScale {
    ViewScale::of(
        &OrbitCamera::default(),
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0)),
        1.0,
        &ViewportConfig::default(),
        1.0,
    )
}

fn traits_of(elements: &[Element]) -> Vec<SegmentId> {
    let mut traits: Vec<SegmentId> = elements
        .iter()
        .filter_map(|element| match element {
            Element::Segment(id) => Some(*id),
            _ => None,
        })
        .collect();
    traits.sort();
    traits
}

fn live_traits(sketch: &Sketch) -> Vec<SegmentId> {
    let mut traits: Vec<SegmentId> = sketch.live_segments().map(|(id, _)| id).collect();
    traits.sort();
    traits
}

fn turned(about: DVec2, place: DVec2, degrees: f64) -> DVec2 {
    about + DVec2::from_angle(degrees.to_radians()).rotate(place - about)
}

/// The places the live traits of a sketch stand at, ends in order of
/// position, whichever way round each is drawn.
fn stands(sketch: &Sketch) -> Vec<[DVec2; 2]> {
    let mut stands: Vec<[DVec2; 2]> = sketch
        .live_segments()
        .map(|(id, _)| {
            let (from, to) = sketch.endpoints(id);
            let key = |place: DVec2| (place.x, place.y);
            if key(from) <= key(to) {
                [from, to]
            } else {
                [to, from]
            }
        })
        .collect();
    stands.sort_by(|a, b| {
        (a[0].x, a[0].y)
            .partial_cmp(&(b[0].x, b[0].y))
            .expect("numbers")
    });
    stands
}

fn rings(about: DVec2, step: f64, count: usize) -> Vec<[DVec2; 2]> {
    let mut expected: Vec<[DVec2; 2]> = (0..count)
        .map(|rank| {
            let (from, to) = (
                turned(about, FROM, step * rank as f64),
                turned(about, TO, step * rank as f64),
            );
            if (from.x, from.y) <= (to.x, to.y) {
                [from, to]
            } else {
                [to, from]
            }
        })
        .collect();
    expected.sort_by(|a, b| {
        (a[0].x, a[0].y)
            .partial_cmp(&(b[0].x, b[0].y))
            .expect("numbers")
    });
    expected
}

fn assert_stand_at(sketch: &Sketch, expected: Vec<[DVec2; 2]>, what: &str) {
    let found = stands(sketch);
    let same = found.len() == expected.len()
        && found
            .iter()
            .zip(&expected)
            .all(|(a, b)| a[0].distance(b[0]) < NEAR && a[1].distance(b[1]) < NEAR);
    assert!(
        same,
        "{what}: expected {expected:?}, the trial stands at {found:?}"
    );
}

/// One straight step of a frame, in the coordinates of the drawing.
fn frame_of(shown: &Shown<'_>, rig: &mut Rig) -> Vec<(DVec2, DVec2)> {
    let (mut lines, mut surfaces) = (Vec::new(), Vec::new());
    Seen::default().draw(
        &mut lines,
        &mut surfaces,
        shown,
        &Theme::default(),
        a_view(),
        &rig.context(),
    );
    let place = |vertex: &larissa_render::Vertex| {
        shown
            .sketch
            .plane
            .to_local(Vec3::from(vertex.position).as_dvec3())
    };
    lines
        .chunks(2)
        .map(|ends| (place(&ends[0]), place(&ends[1])))
        .filter(|(from, to)| from.distance(*to) > NEAR)
        .collect()
}

/// The steps a frame paints along the stretch, both their ends on it.
fn painted_along(frame: &[(DVec2, DVec2)], from: DVec2, to: DVec2) -> Vec<f64> {
    let span = to - from;
    let on_it = |at: DVec2| {
        let offset = at - from;
        let reach = offset.dot(span) / span.length_squared();
        (offset - span * reach).length() < NEAR && (-NEAR..=1.0 + NEAR).contains(&reach)
    };
    frame
        .iter()
        .filter(|(a, b)| on_it(*a) && on_it(*b))
        .map(|(a, b)| a.distance(*b))
        .collect()
}

/// How a stretch of the frame reads: none, one unbroken stroke, or dashes.
#[derive(Debug, PartialEq)]
enum Painted {
    Nothing,
    Solid,
    Dashed,
    Both,
}

fn how_painted(frame: &[(DVec2, DVec2)], from: DVec2, to: DVec2) -> Painted {
    let whole = from.distance(to);
    let steps = painted_along(frame, from, to);
    let solid = steps.iter().filter(|step| **step > whole * 0.9).count();
    let dashes = steps.iter().filter(|step| **step <= whole * 0.9).count();
    match (solid, dashes) {
        (0, 0) => Painted::Nothing,
        (_, 0) => Painted::Solid,
        (0, _) => Painted::Dashed,
        _ => Painted::Both,
    }
}

fn the_frame(rig: &mut Rig, preview: Option<&Preview>) -> Vec<(DVec2, DVec2)> {
    let drawing = rig.drawing();
    let shown = match preview {
        Some(trial) => Shown {
            sketch: &trial.sketch,
            laid: &trial.laid,
            cuts: &trial.cuts,
            going: None,
            active: true,
        },
        None => Shown {
            sketch: &drawing,
            laid: &[],
            cuts: &[],
            going: None,
            active: true,
        },
    };
    frame_of(&shown, rig)
}

fn copy_stretch(sketch: &Sketch, copy: Element) -> (DVec2, DVec2) {
    let Element::Segment(id) = copy else {
        panic!("a trait expected, got {copy:?}")
    };
    sketch.endpoints(id)
}

#[test]
fn reopened_with_its_own_values_the_trial_holds_what_the_drawing_holds_and_dashes_every_copy() {
    let mut rig = Rig::reopened();
    let copies = rig.copies();
    assert_eq!(traits_of(&copies).len(), 4, "five stand, four are copies");
    let drawn = rig.drawing();

    let trial = rig.the_trial();

    assert_eq!(
        live_traits(&trial.sketch),
        live_traits(&drawn),
        "the trial holds the traits the drawing holds, and no more"
    );
    assert_eq!(
        trial.sketch.points().len(),
        drawn.points().len(),
        "nor does it hold more points"
    );
    assert_eq!(
        traits_of(&trial.laid),
        traits_of(&copies),
        "every copy is dashed, and nothing else is"
    );
    assert!(
        !trial.laid.contains(&ORIGINAL),
        "the original is no copy: {:?}",
        trial.laid
    );
}

#[test]
fn a_count_raised_dashes_the_kept_copies_and_the_new_ones() {
    let mut rig = Rig::reopened();
    let kept = traits_of(&rig.copies());
    rig.type_value(0, "6");

    let trial = rig.the_trial();

    let dashed = traits_of(&trial.laid);
    assert_eq!(dashed.len(), 5, "six stand, five are copies: {dashed:?}");
    assert!(
        kept.iter().all(|copy| dashed.contains(copy)),
        "the copies laid already are dashed, under the ranks they have: {dashed:?}"
    );
    assert_eq!(
        live_traits(&trial.sketch).len(),
        6,
        "the original and five copies, none twice"
    );
    assert!(!trial.laid.contains(&ORIGINAL));
}

#[test]
fn a_count_lowered_drops_the_copies_from_the_trial_and_from_the_frame() {
    let mut rig = Rig::reopened();
    let copies = traits_of(&rig.copies());
    let (kept, dropped) = copies.split_at(1);
    let dropped_at: Vec<(DVec2, DVec2)> = dropped
        .iter()
        .map(|id| rig.drawing().endpoints(*id))
        .collect();
    rig.type_value(0, "2");

    let trial = rig.the_trial();

    assert_eq!(traits_of(&trial.laid), kept, "the first copy stays, dashed");
    assert_eq!(
        live_traits(&trial.sketch).len(),
        2,
        "the original and one copy"
    );
    for id in dropped {
        assert!(
            !trial.sketch.is_drawn(Element::Segment(*id)),
            "a copy the count drops is no more in the trial"
        );
    }
    let frame = the_frame(&mut rig, Some(&trial));
    for (from, to) in dropped_at {
        assert_eq!(
            how_painted(&frame, from, to),
            Painted::Nothing,
            "a dropped copy is drawn neither dashed nor solid"
        );
    }
}

#[test]
fn another_step_stands_the_copies_at_the_new_places_only() {
    let mut rig = Rig::reopened();
    rig.type_value(1, "50");

    let trial = rig.the_trial();

    assert_stand_at(
        &trial.sketch,
        rings(DVec2::ZERO, 50.0, 5),
        "the original and four copies, a step of fifty degrees apart",
    );
    assert_eq!(
        traits_of(&trial.laid),
        traits_of(&rig.copies()),
        "the same copies, moved: dashed all"
    );
}

#[test]
fn another_centre_stands_the_copies_at_the_new_places_only() {
    let mut rig = Rig::reopened();
    rig.the_centre_clicked_at(ANOTHER_CENTRE_AT);
    assert_eq!(
        rig.editor.copy_panel().and_then(|panel| panel.target()),
        Some(crate::screens::sketch::CopyTarget::Centre(ANOTHER_CENTRE)),
        "the centre the panel holds is the point clicked"
    );

    let trial = rig.the_trial();

    assert_stand_at(
        &trial.sketch,
        rings(ANOTHER_CENTRE_AT, 60.0, 5),
        "the original and four copies, turned about the new centre",
    );
}

#[test]
fn a_copy_deleted_by_hand_is_not_shown() {
    for count in ["5", "6"] {
        let mut rig = Rig::laid();
        let deleted = rig.copies()[1];
        let (from, to) = copy_stretch(&rig.drawing(), deleted);
        rig.document.apply(Operation::EraseMany {
            sketch: 0,
            elements: vec![deleted],
            dimensions: Vec::new(),
            constraints: Vec::new(),
        });
        rig.reopen();
        rig.type_value(0, count);

        let trial = rig.the_trial();

        assert!(
            !trial.sketch.is_drawn(deleted) && !trial.laid.contains(&deleted),
            "a copy deleted by hand stays deleted in the trial, count {count}"
        );
        let frame = the_frame(&mut rig, Some(&trial));
        assert_eq!(
            how_painted(&frame, from, to),
            Painted::Nothing,
            "and is painted nowhere, count {count}"
        );
    }
}

#[test]
fn a_dimension_and_a_rule_on_a_copy_do_not_make_it_solid() {
    let mut rig = Rig::laid();
    let copies = traits_of(&rig.copies());
    rig.document.apply(Operation::SetDimension {
        sketch: 0,
        target: DimensionTarget::Length(copies[1]),
        value: 10.0.into(),
        placement: None,
    });
    rig.document.apply(Operation::Constrain {
        sketch: 0,
        constraint: Constraint::Equal {
            first: copies[0],
            second: copies[2],
        },
    });
    rig.reopen();

    let trial = rig.the_trial();

    assert_eq!(
        traits_of(&trial.laid),
        copies,
        "every copy is dashed, those a dimension or a rule sits on included"
    );
    let frame = the_frame(&mut rig, Some(&trial));
    for id in copies {
        let (from, to) = rig.drawing().endpoints(id);
        assert_eq!(how_painted(&frame, from, to), Painted::Dashed);
    }
}

#[test]
fn every_copy_is_painted_dashed_and_none_is_painted_solid_as_well() {
    let mut rig = Rig::reopened();
    let copies = traits_of(&rig.copies());
    let trial = rig.the_trial();

    let frame = the_frame(&mut rig, Some(&trial));

    for id in copies {
        let (from, to) = rig.drawing().endpoints(id);
        assert_eq!(
            how_painted(&frame, from, to),
            Painted::Dashed,
            "the copy {id:?} is in dashes, and not also in one stroke beneath"
        );
    }
    assert_eq!(
        how_painted(&frame, FROM, TO),
        Painted::Solid,
        "the original is one stroke, not dashed"
    );
}

#[test]
fn the_turning_guides_are_those_of_the_values_in_the_panel() {
    let mut rig = Rig::reopened();
    rig.type_value(1, "50");

    let guides = turning_guides(&rig.context()).expect("a pattern reopened turns its guides");

    assert!(
        guides.centre.distance(DVec2::ZERO) < NEAR,
        "the circle's centre"
    );
    assert!(
        guides.source.distance((FROM + TO) / 2.0) < NEAR,
        "the radius runs out to what is copied: {}",
        guides.source
    );
    assert!(
        (guides.typed_degrees - 50.0).abs() < NEAR,
        "the step written"
    );
    let arc = super::step_arc(
        guides.centre,
        guides.source,
        50.0,
        guides.source.length() * 0.5,
    );
    assert_eq!(guides.arc.len(), arc.len());
    assert!(
        guides
            .arc
            .iter()
            .zip(&arc)
            .all(|(a, b)| a.distance(*b) < NEAR),
        "the arc turns by fifty degrees from the side of the original"
    );
}

#[test]
fn values_that_lay_nothing_show_the_pattern_as_it_was_laid() {
    for (rank, text) in [(0, "1"), (0, ""), (1, "")] {
        let mut rig = Rig::reopened();
        let copies = traits_of(&rig.copies());
        let drawn = rig.drawing();
        rig.type_value(rank, text);

        let trial = rig.trial();

        let sketch = trial.as_ref().map_or(&drawn, |trial| &trial.sketch);
        assert_eq!(
            live_traits(sketch),
            live_traits(&drawn),
            "no copy lost, none added, field {rank} written {text:?}"
        );
        let frame = the_frame(&mut rig, trial.as_ref());
        for id in &copies {
            let (from, to) = drawn.endpoints(*id);
            let how = how_painted(&frame, from, to);
            assert!(
                matches!(how, Painted::Solid | Painted::Dashed),
                "each copy is drawn once, not twice and not lost: {how:?}, field {rank} written {text:?}"
            );
        }
    }
}

#[test]
fn the_preview_leaves_the_document_untouched() {
    let mut rig = Rig::reopened();
    let before = format!("{:?}", rig.drawing());
    let operations = rig.document.history.applied_operations().len();
    rig.type_value(0, "7");
    rig.type_value(1, "50");

    let trial = rig.the_trial();
    let _ = the_frame(&mut rig, Some(&trial));

    assert_eq!(
        format!("{:?}", rig.drawing()),
        before,
        "the drawing is as it was"
    );
    assert_eq!(
        rig.document.history.applied_operations().len(),
        operations,
        "and so is the history"
    );
}

#[test]
fn a_clockwise_pattern_reopened_shows_its_copies_where_the_drawing_has_them() {
    let mut rig = Rig::laid_turning(-60.0);
    let copies = traits_of(&rig.copies());
    rig.reopen();
    let drawn = rig.drawing();

    let trial = rig.the_trial();

    assert_eq!(live_traits(&trial.sketch), live_traits(&drawn));
    assert_eq!(traits_of(&trial.laid), copies, "every copy dashed");
    assert_stand_at(
        &trial.sketch,
        rings(DVec2::ZERO, -60.0, 5),
        "the copies stand clockwise, on the drawing's own places",
    );
}
