//! What a sketch started on a face of the part leaves of the view once it is
//! undone, and once it is redone.
//!
//! Closes #1201.
//! - After Cmd+Z of a sketch started on a face, the camera is the one the part
//!   had before `Nouvelle esquisse`, and the breadcrumb no longer reads
//!   `Face de la pièce` —
//!   `undoing_a_sketch_started_on_a_face_gives_back_the_camera_and_the_breadcrumb_of_before`
//! - After redoing it, the plane camera and the breadcrumb come back —
//!   `redoing_a_sketch_started_on_a_face_brings_back_its_plane_camera_and_breadcrumb`
//! - The test sits on the presenter, with no window — no test: it is where the
//!   tests of this file stand, driving `commands::run` and `choose_a_plane` on
//!   a `ViewportState` and reading the breadcrumb off `TitleBar::of`, with no
//!   `egui` context at all
//! - must not break: a sketch started on a face still takes the camera to its
//!   plane — `a_sketch_started_on_a_face_still_takes_the_camera_to_its_plane`
//! - must not break: the undo of any other step leaves the camera as it is
//!   today — `undoing_an_extrusion_leaves_the_camera_where_it_was_turned`
//!
//! Cmd+Z is run as the command it asks for, `Command::Undo`, through
//! `commands::run` as the shell runs it. The click on the face goes through
//! `choose_a_plane`, the one place that starts a sketch on a face; that is why
//! this file sits under `input/planes`, where both it and the camera, which is
//! `pub(super)` to the viewport, can be reached. The view's turn is let land
//! after each gesture, as the frames that follow it would.
//!
//! The section the click turns off is left out: it is outside what #1201
//! asks, and nothing here asserts on it.

use std::path::Path;

use glam::{DVec3, Vec3};
use larissa_prefs::Command;
use larissa_render::OrbitCamera;
use larissa_sketch::PlaneKind;

use super::{a_part_holding_a_block, choose_a_plane};
use crate::lang::Catalogue;
use crate::screens::SketchContext;
use crate::screens::blend::BlendState;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::ribbon::Ribbon;
use crate::screens::sketch::SketchEditor;
use crate::screens::title_bar::TitleBar;
use crate::screens::viewport::{ViewMode, ViewportState};
use larissa_part::PartDocument;

/// How close two directions of the eye are taken to be the same one: the dot
/// product of the two, in `f32`, short of one by no more than this.
const SAME_DIRECTION: f32 = 1e-6;

/// How far apart two aims, or two distances of the eye, may be and still be
/// the same: the camera is held in `f32`, and the views here stand within a
/// few hundred units of the origin.
const SAME_PLACE: f32 = 1e-3;

/// Straight down onto the middle of the block's top, from well above it.
const ONTO_THE_TOP: (DVec3, DVec3) = (DVec3::new(5.0, 5.0, 50.0), DVec3::NEG_Z);

/// The part's screen as the shell holds it from one frame to the next, with
/// no window: the part, the sketch being edited, the extrusion panel, the view.
struct OnTheScreen {
    document: PartDocument,
    editor: SketchEditor,
    extrusion: ExtrusionState,
    state: ViewportState,
}

impl OnTheScreen {
    /// A command run as its button and its shortcut run it, the view's turn
    /// then let land.
    fn asks(&mut self, command: Command) {
        let lang = Catalogue::french();
        crate::commands::run(
            command,
            &mut SketchContext {
                document: &mut self.document,
                editor: &mut self.editor,
                extrusion: &mut self.extrusion,
                lang: &lang,
            },
            &mut Ribbon::default(),
            &mut self.state,
            &mut BlendState::default(),
        );
        self.land();
    }

    /// The cursor brought over a place, then a click there, while a plane is
    /// being chosen, the view's turn then let land. Says whether a sketch was
    /// started.
    fn clicks(&mut self, (origin, direction): (DVec3, DVec3)) -> bool {
        let lang = Catalogue::french();
        let mut context = SketchContext {
            document: &mut self.document,
            editor: &mut self.editor,
            extrusion: &mut self.extrusion,
            lang: &lang,
        };
        choose_a_plane(&mut self.state, &mut context, false, origin, direction);
        let started = choose_a_plane(&mut self.state, &mut context, true, origin, direction);
        self.land();
        started
    }

    fn land(&mut self) {
        if let Some(mut turn) = self.state.transition.take() {
            while turn.advance(&mut self.state.camera, 1.0) {}
        }
    }

    /// What the pill at the end of the title bar's breadcrumb reads.
    fn breadcrumb(&self) -> String {
        let lang = Catalogue::french();
        TitleBar::of(
            &self.document,
            Path::new("part.lpart"),
            &self.editor,
            &self.state,
            None,
            &lang,
        )
        .view
    }
}

/// The block 10 by 10 by 4 in the free view, the camera turned away from both
/// the view a new part opens with and any view square onto a face: high on
/// one side, aimed beside the block, stood back less far than a sketch frames.
fn the_block_seen_turned_away() -> OnTheScreen {
    let mut state = ViewportState::default();
    state.camera.set_view_angles(0.7, 0.4);
    state.camera.focus_on(Vec3::new(12.0, -7.0, 3.0), 30.0, 1.0);
    OnTheScreen {
        document: a_part_holding_a_block(),
        editor: SketchEditor::default(),
        extrusion: ExtrusionState::default(),
        state,
    }
}

/// How `seen` differs from `wanted`, one sentence each, nothing when they are
/// the same view.
fn differences(seen: &OrbitCamera, wanted: &OrbitCamera) -> Vec<String> {
    let mut found = Vec::new();
    if seen.forward().dot(wanted.forward()) < 1.0 - SAME_DIRECTION {
        found.push(format!(
            "the camera looks along {:?}, not {:?}",
            seen.forward(),
            wanted.forward(),
        ));
    }
    if seen.up().dot(wanted.up()) < 1.0 - SAME_DIRECTION {
        found.push(format!(
            "the camera's up is {:?}, not {:?}",
            seen.up(),
            wanted.up(),
        ));
    }
    if (seen.target() - wanted.target()).length() > SAME_PLACE {
        found.push(format!(
            "the camera aims at {:?}, not {:?}",
            seen.target(),
            wanted.target(),
        ));
    }
    if (seen.distance() - wanted.distance()).abs() > SAME_PLACE {
        found.push(format!(
            "the camera stands {} away, not {}",
            seen.distance(),
            wanted.distance(),
        ));
    }
    found
}

/// The block seen turned away, « Nouvelle esquisse » asked and its top
/// clicked: a sketch started on a face, the camera swung onto its plane.
fn a_sketch_started_on_the_top(screen: &mut OnTheScreen) {
    let before = screen.state.camera;
    screen.asks(Command::NewSketch);
    assert!(
        screen.clicks(ONTO_THE_TOP),
        "a click on the block's top starts no sketch",
    );
    assert!(
        matches!(
            screen.state.mode(),
            ViewMode::Plane(plane) if plane.kind() == PlaneKind::OffOrigin
        ),
        "the fixture wants the view laid on the block's top, and it stands in {:?}",
        screen.state.mode(),
    );
    assert!(
        !differences(&screen.state.camera, &before).is_empty(),
        "the fixture wants the camera on the block's top to differ from the one turned away",
    );
}

#[test]
fn undoing_a_sketch_started_on_a_face_gives_back_the_camera_and_the_breadcrumb_of_before() {
    let mut screen = the_block_seen_turned_away();
    let camera_before = screen.state.camera;
    let mode_before = screen.state.mode();
    let breadcrumb_before = screen.breadcrumb();
    a_sketch_started_on_the_top(&mut screen);

    screen.asks(Command::Undo);

    assert_eq!(
        screen.document.sketches().len(),
        1,
        "the undo left the sketch started on the block's top",
    );
    let mut wrong = differences(&screen.state.camera, &camera_before);
    if screen.state.mode() != mode_before {
        wrong.push(format!(
            "the view lies in {:?}, where it lay in {mode_before:?}",
            screen.state.mode(),
        ));
    }
    let breadcrumb = screen.breadcrumb();
    if breadcrumb == "Face de la pièce" || breadcrumb != breadcrumb_before {
        wrong.push(format!(
            "the breadcrumb reads « {breadcrumb} », where it read « {breadcrumb_before} »",
        ));
    }
    assert!(
        wrong.is_empty(),
        "after undoing the sketch started on the block's top, the part is not seen as it \
         was before « Nouvelle esquisse »:\n{}",
        wrong.join("\n"),
    );
}
