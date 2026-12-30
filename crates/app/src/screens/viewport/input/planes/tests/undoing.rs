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
//! - found in review: with another sketch opened from the Part tree since,
//!   undoing the sketch started on a face, then redoing it, leaves the view on
//!   the sketch being edited —
//!   `with_another_sketch_open_undoing_and_redoing_the_face_sketch_leave_the_view_on_it`
//! - found in review: the view is kept by the operation that started the
//!   sketch, not by its place in the list — a sketch on a plane of the origin
//!   laid where an undone one on a face stood leaves the camera alone when it
//!   is undone in turn —
//!   `undoing_a_sketch_on_an_origin_plane_laid_where_an_undone_face_sketch_stood_leaves_the_camera`
//! - decided by Tom: the view given back is the one the part had at the press
//!   of `Nouvelle esquisse`, not the one it was turned to before the click —
//!   `the_view_given_back_is_the_one_at_the_press_of_new_sketch_not_at_the_click`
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

use glam::{DVec3, Vec2, Vec3};
use larissa_part::{Operation, PartDocument, PointRef};
use larissa_prefs::Command;
use larissa_render::OrbitCamera;
use larissa_render::camera::{CubeFace, CubeZone, view_angles_towards};
use larissa_sketch::PlaneKind;

use super::{a_part_holding_a_block, choose_a_plane};
use crate::lang::Catalogue;
use crate::screens::SketchContext;
use crate::screens::blend::BlendState;
use crate::screens::extrusion::ExtrusionState;
use crate::screens::part_tree::TreeAction;
use crate::screens::ribbon::Ribbon;
use crate::screens::sketch::SketchEditor;
use crate::screens::title_bar::TitleBar;
use crate::screens::viewport::{DEFAULT_SKETCH_RADIUS, ViewMode, ViewportState};

/// How close two directions of the eye are taken to be the same one: the dot
/// product of the two, in `f32`, short of one by no more than this.
const SAME_DIRECTION: f32 = 1e-6;

/// How far apart two aims, or two distances of the eye, may be and still be
/// the same: the camera is held in `f32`, and the views here stand within a
/// few hundred units of the origin.
const SAME_PLACE: f32 = 1e-3;

/// How far apart two planes the view lies on may be and still be one: the
/// plane of a face is read off the part's own corners, which lie on round
/// values.
const SAME_PLANE: f64 = 1e-9;

/// Straight down onto the middle of the block's top, from well above it.
const ONTO_THE_TOP: (DVec3, DVec3) = (DVec3::new(5.0, 5.0, 50.0), DVec3::NEG_Z);

/// Where that ray meets the top, which a fresh sketch is framed around.
const THE_MIDDLE_OF_THE_TOP: Vec3 = Vec3::new(5.0, 5.0, 4.0);

/// What the breadcrumb reads while the view lies on a face of the part, the
/// sketch on it closed.
const ON_A_FACE: &str = "Face de la pièce";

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

    /// A sketch opened from the Part tree, as a double-click on its row asks,
    /// the view's turn then let land.
    fn opens_from_the_tree(&mut self, sketch: usize) {
        crate::panels::carry_out(
            TreeAction::EditSketch(sketch),
            &mut self.document,
            &mut self.editor,
            &mut self.extrusion,
            &mut BlendState::default(),
            &mut self.state,
            &mut Ribbon::default(),
        );
        self.land();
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

/// Whether two views lie the same way: both free, or both on one plane.
fn same_mode(seen: ViewMode, wanted: ViewMode) -> bool {
    match (seen, wanted) {
        (ViewMode::Free, ViewMode::Free) => true,
        (ViewMode::Plane(seen), ViewMode::Plane(wanted)) => {
            seen.origin.distance(wanted.origin) < SAME_PLANE
                && seen.u.distance(wanted.u) < SAME_PLANE
                && seen.v.distance(wanted.v) < SAME_PLANE
        }
        _ => false,
    }
}

/// How what `screen` shows differs from `camera`, a view lying as `mode`, and
/// a breadcrumb reading `breadcrumb`, one sentence each, nothing when it is
/// that view.
fn seen_otherwise(
    screen: &OnTheScreen,
    (camera, mode, breadcrumb): (&OrbitCamera, ViewMode, &str),
) -> Vec<String> {
    let mut found = differences(&screen.state.camera, camera);
    if !same_mode(screen.state.mode(), mode) {
        found.push(format!(
            "the view lies in {:?}, not in {mode:?}",
            screen.state.mode(),
        ));
    }
    let read = screen.breadcrumb();
    if read != breadcrumb {
        found.push(format!(
            "the breadcrumb reads « {read} », not « {breadcrumb} »"
        ));
    }
    found
}

/// « Nouvelle esquisse » asked and the block's top clicked: a sketch started
/// on a face, the camera swung onto its plane. Hands back that camera and that
/// view, once the turn has landed.
fn a_sketch_started_on_the_top(screen: &mut OnTheScreen) -> (OrbitCamera, ViewMode) {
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
    (screen.state.camera, screen.state.mode())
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
    if breadcrumb == ON_A_FACE || breadcrumb != breadcrumb_before {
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

#[test]
fn redoing_a_sketch_started_on_a_face_brings_back_its_plane_camera_and_breadcrumb() {
    let mut screen = the_block_seen_turned_away();
    let before = (
        screen.state.camera,
        screen.state.mode(),
        screen.breadcrumb(),
    );
    let (plane_camera, on_the_top) = a_sketch_started_on_the_top(&mut screen);

    for round in ["first", "second"] {
        screen.asks(Command::Undo);
        assert_eq!(
            screen.document.sketches().len(),
            1,
            "undone a {round} time, the sketch started on the block's top is still there",
        );
        let wrong = seen_otherwise(&screen, (&before.0, before.1, &before.2));
        assert!(
            wrong.is_empty(),
            "undone a {round} time, the sketch started on the block's top leaves the part \
             seen otherwise than before « Nouvelle esquisse »:\n{}",
            wrong.join("\n"),
        );

        screen.asks(Command::Redo);
        assert_eq!(
            screen.document.sketches().len(),
            2,
            "redone a {round} time, the sketch started on the block's top is not back",
        );
        let wrong = seen_otherwise(&screen, (&plane_camera, on_the_top, ON_A_FACE));
        assert!(
            wrong.is_empty(),
            "redone a {round} time, the sketch started on the block's top does not bring back \
             the view its click swung onto:\n{}",
            wrong.join("\n"),
        );
    }
}

#[test]
fn a_sketch_started_on_a_face_still_takes_the_camera_to_its_plane() {
    let mut screen = the_block_seen_turned_away();

    screen.asks(Command::NewSketch);
    let started = screen.clicks(ONTO_THE_TOP);

    assert!(started, "a click on the block's top starts no sketch");
    assert_eq!(
        screen.editor.active_sketch(),
        Some(1),
        "the click on the block's top opens no new sketch",
    );
    let ViewMode::Plane(plane) = screen.state.mode() else {
        panic!(
            "a sketch started on the block's top leaves the view in {:?}, on no plane",
            screen.state.mode(),
        );
    };
    assert!(
        plane.normal().z > 1.0 - SAME_PLANE && (plane.origin.z - 4.0).abs() < SAME_PLANE,
        "the view lies on {plane:?}, not on the block's top, facing up at a height of 4",
    );
    let mut square_onto_the_top = OrbitCamera::default();
    let (yaw, pitch) = view_angles_towards(Vec3::Z);
    square_onto_the_top.set_view_angles(yaw, pitch);
    square_onto_the_top.focus_on(THE_MIDDLE_OF_THE_TOP, DEFAULT_SKETCH_RADIUS as f32, 1.0);
    let off = differences(&screen.state.camera, &square_onto_the_top);
    assert!(
        off.is_empty(),
        "a sketch started on the block's top does not take the camera square onto it, \
         framing a fresh sketch around the click:\n{}",
        off.join("\n"),
    );
}

/// Where `a_square_raised_from_a_sketch_on_the_top` leaves the part: the block
/// 10 by 10 by 4, and a square 4 by 4 on its top raised 10.
const THE_BLOCK_S_VOLUME: f64 = 400.0;
const WITH_THE_SQUARE_RAISED: f64 = 560.0;

/// How far from what it should be the part's volume may come: every corner
/// lies on round values.
const SAME_VOLUME: f64 = 1e-6;

/// A sketch started on the block's top, a square from (2, 2) to (6, 6) drawn
/// on it, the sketch finished and the square raised by the extrusion panel's
/// own 10, through the commands the ribbon runs: the camera left where the
/// extrusion turned it.
fn a_square_raised_from_a_sketch_on_the_top() -> OnTheScreen {
    let mut screen = the_block_seen_turned_away();
    a_sketch_started_on_the_top(&mut screen);
    let plane = screen.document.sketches()[1].plane;
    let on_the_top = |x, y| plane.to_local(DVec3::new(x, y, 4.0));
    screen.document.apply(Operation::AddRectangle {
        sketch: 1,
        corner: PointRef::New(on_the_top(2.0, 2.0)),
        opposite: PointRef::New(on_the_top(6.0, 6.0)),
        construction: false,
    });
    screen.asks(Command::FinishSketch);
    screen.asks(Command::ExtrusionAdd);
    screen.extrusion.picks = vec![on_the_top(4.0, 4.0)];
    screen.asks(Command::ExtrusionApply);
    let volume = screen.document.body().volume();
    assert!(
        (volume - WITH_THE_SQUARE_RAISED).abs() < SAME_VOLUME,
        "the fixture wants the square raised 10 on the block, and the part holds {volume}",
    );
    screen
}

#[test]
fn undoing_an_extrusion_leaves_the_camera_where_it_was_turned() {
    let mut screen = a_square_raised_from_a_sketch_on_the_top();
    screen.state.orbit(Vec2::new(150.0, -60.0), 0.01);
    screen.state.camera.set_target(Vec3::new(-3.0, 8.0, 1.0));
    screen.state.camera.zoom_by_factor(1.7);
    let turned = (
        screen.state.camera,
        screen.state.mode(),
        screen.breadcrumb(),
    );

    for (command, volume) in [
        (Command::Undo, THE_BLOCK_S_VOLUME),
        (Command::Redo, WITH_THE_SQUARE_RAISED),
    ] {
        screen.asks(command);

        let held = screen.document.body().volume();
        assert!(
            (held - volume).abs() < SAME_VOLUME,
            "the fixture wants {command:?} to move the square's extrusion, and the part holds \
             {held}",
        );
        let wrong = seen_otherwise(&screen, (&turned.0, turned.1, &turned.2));
        assert!(
            wrong.is_empty(),
            "{command:?} of the extrusion moves the view the camera was turned to:\n{}",
            wrong.join("\n"),
        );
    }
}

#[test]
fn with_another_sketch_open_undoing_and_redoing_the_face_sketch_leave_the_view_on_it() {
    let mut screen = the_block_seen_turned_away();
    a_sketch_started_on_the_top(&mut screen);
    screen.opens_from_the_tree(0);
    assert_eq!(
        screen.editor.active_sketch(),
        Some(0),
        "the fixture wants the block's own sketch opened from the tree",
    );
    let editing = (
        screen.state.camera,
        screen.state.mode(),
        screen.breadcrumb(),
    );

    for (command, sketches) in [(Command::Undo, 1), (Command::Redo, 2)] {
        screen.asks(command);

        assert_eq!(
            screen.document.sketches().len(),
            sketches,
            "the fixture wants {command:?} to move the sketch started on the block's top",
        );
        assert_eq!(
            screen.editor.active_sketch(),
            Some(0),
            "the fixture wants the block's own sketch still open after {command:?}",
        );
        let wrong = seen_otherwise(&screen, (&editing.0, editing.1, &editing.2));
        assert!(
            wrong.is_empty(),
            "with the block's own sketch open, {command:?} of the sketch started on its top \
             moves the view off the sketch being edited:\n{}",
            wrong.join("\n"),
        );
    }
}

/// Straight down onto XY beside the block, inside the patch of plane drawn
/// from the view turned away.
const BESIDE_THE_BLOCK: (DVec3, DVec3) = (DVec3::new(-10.0, -10.0, 50.0), DVec3::NEG_Z);

#[test]
fn undoing_a_sketch_on_an_origin_plane_laid_where_an_undone_face_sketch_stood_leaves_the_camera() {
    let mut screen = the_block_seen_turned_away();
    a_sketch_started_on_the_top(&mut screen);
    screen.asks(Command::Undo);
    let where_it_stood = screen.document.history.in_effect().count();

    screen.asks(Command::NewSketch);
    assert!(
        screen.clicks(BESIDE_THE_BLOCK),
        "a click on XY beside the block starts no sketch",
    );
    assert!(
        matches!(
            screen.state.mode(),
            ViewMode::Plane(plane) if plane.kind() == PlaneKind::OriginXY
        ),
        "the fixture wants the view laid on XY, and it stands in {:?}",
        screen.state.mode(),
    );
    assert_eq!(
        screen.document.history.operations().len(),
        where_it_stood + 1,
        "the fixture wants the sketch on XY to take the place of the one undone on the top",
    );
    let on_xy = (screen.state.camera, screen.state.mode());

    screen.asks(Command::Undo);

    assert_eq!(
        screen.document.sketches().len(),
        1,
        "the undo left the sketch started on XY",
    );
    let wrong = seen_otherwise(&screen, (&on_xy.0, on_xy.1, "Plan XY"));
    assert!(
        wrong.is_empty(),
        "undoing the sketch started on XY, where one started on the block's top was undone \
         before, moves the view off XY:\n{}",
        wrong.join("\n"),
    );
}

#[test]
fn the_view_given_back_is_the_one_at_the_press_of_new_sketch_not_at_the_click() {
    let mut screen = the_block_seen_turned_away();
    let pressed = (
        screen.state.camera,
        screen.state.mode(),
        screen.breadcrumb(),
    );

    screen.asks(Command::NewSketch);
    screen.state.snap_to_zone(CubeZone::Face(CubeFace::PlusZ));
    screen.state.camera.zoom_by_factor(1.5);
    screen.land();
    assert!(
        matches!(screen.state.mode(), ViewMode::Plane(_))
            && !differences(&screen.state.camera, &pressed.0).is_empty(),
        "the fixture wants the view turned, between the press and the click, onto the cube's \
         top, and it stands in {:?}",
        screen.state.mode(),
    );
    assert!(
        screen.clicks(ONTO_THE_TOP),
        "a click on the block's top starts no sketch",
    );
    let swung = (screen.state.camera, screen.state.mode());

    screen.asks(Command::Undo);
    let wrong = seen_otherwise(&screen, (&pressed.0, pressed.1, &pressed.2));
    assert!(
        wrong.is_empty(),
        "undone, the sketch started on the block's top gives back another view than the one \
         « Nouvelle esquisse » was pressed in:\n{}",
        wrong.join("\n"),
    );

    screen.asks(Command::Redo);
    let wrong = seen_otherwise(&screen, (&swung.0, swung.1, ON_A_FACE));
    assert!(
        wrong.is_empty(),
        "redone, the sketch started on the block's top does not bring back the view its \
         click swung onto:\n{}",
        wrong.join("\n"),
    );
}
