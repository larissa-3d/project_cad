//! The swing of the view a sketch started on a face made, kept by the
//! operation that started that sketch: taking the sketch back turns the view
//! back to the one a sketch was asked from, bringing it back swings the view
//! onto its plane again, and taking back or bringing back any other step, or
//! any step while a sketch stays open, leaves the camera alone.

use std::collections::HashMap;

use glam::DVec3;
use larissa_part::PartDocument;
use larissa_part::history::History;
use larissa_prefs::Command;
use larissa_render::{OrbitCamera, ViewTransition};
use larissa_sketch::WorkPlane;

use super::state::{ViewMode, ViewportState};

/// Each swing a sketch started on a face made, by the number of the operation
/// that started it. A number is never handed out twice, so one kept for a step
/// dropped since names no other.
#[derive(Default)]
pub(super) struct Swings {
    kept: HashMap<u32, Swing>,
    /// The view at the last press of `Command::NewSketch`. Every choice of a
    /// plane starts at that press, so the one a click finds is its own.
    asked_from: Option<View>,
}

/// A view as it stood: the camera, and whether it lay on a plane.
#[derive(Clone, Copy)]
struct View {
    camera: OrbitCamera,
    mode: ViewMode,
}

/// The view a sketch was asked from, and the plane it swung square onto,
/// framing `radius` around `center`.
#[derive(Clone, Copy)]
struct Swing {
    from: View,
    onto: (WorkPlane, DVec3, f64),
}

impl Swings {
    /// The swing kept for the operation at that place in the part's list.
    fn at(&self, history: &History, position: usize) -> Option<Swing> {
        let number = history.number_at(position)?;
        self.kept.get(&number).copied()
    }
}

impl ViewportState {
    /// Keeps the view as it stands, for the sketch the plane chosen next
    /// starts, as `Command::NewSketch` is pressed.
    pub(crate) fn keep_the_view_before_a_sketch(&mut self) {
        self.swings.asked_from = Some(self.view());
    }

    /// Keeps, for the operation just recorded on the part, the view the
    /// sketch was asked from — the one standing now when none was kept — and
    /// the plane it is about to look square onto: what its undo turns back
    /// to, and what its redo swings onto again.
    pub(super) fn keep_the_swing(
        &mut self,
        document: &PartDocument,
        plane: WorkPlane,
        center: DVec3,
        radius: f64,
    ) {
        let from = self.swings.asked_from.take().unwrap_or(self.view());
        let history = &document.history;
        let Some(number) = history
            .applied()
            .checked_sub(1)
            .and_then(|last| history.number_at(last))
        else {
            return;
        };
        let swing = Swing {
            from,
            onto: (plane, center, radius),
        };
        self.swings.kept.insert(number, swing);
    }

    /// Follows the part once `moved`, an undo or a redo, has moved it and the
    /// editor has caught up, `open` being the sketch it still edits. With
    /// none open, the undo of a sketch started on a face turns the view back
    /// to the one the sketch was asked from, and its redo swings the view
    /// onto its plane again, the sketch left closed. Any other step, or any
    /// step while a sketch is open, leaves the view where it is.
    pub(crate) fn history_moved(
        &mut self,
        document: &PartDocument,
        moved: Command,
        open: Option<usize>,
    ) {
        if open.is_some() {
            return;
        }
        let history = &document.history;
        match moved {
            Command::Undo => {
                if let Some(swing) = self.swings.at(history, history.applied()) {
                    self.turn_back_to(swing.from);
                }
            }
            Command::Redo => {
                let brought_back = history.applied().checked_sub(1);
                if let Some(Swing {
                    onto: (plane, center, radius),
                    ..
                }) = brought_back.and_then(|last| self.swings.at(history, last))
                {
                    self.look_at_plane(plane, center, radius);
                }
            }
            _ => {}
        }
    }

    fn view(&self) -> View {
        View {
            camera: self.camera,
            mode: self.mode,
        }
    }

    /// Stands the camera where it stood and turns it to the angles it had,
    /// as a turn rather than a jump.
    fn turn_back_to(&mut self, View { camera, mode }: View) {
        let (yaw, pitch) = (self.camera.yaw(), self.camera.pitch());
        self.camera = camera;
        self.camera.set_view_angles(yaw, pitch);
        self.transition = Some(ViewTransition::to_angles(
            &self.camera,
            camera.yaw(),
            camera.pitch(),
        ));
        self.mode = mode;
    }
}
