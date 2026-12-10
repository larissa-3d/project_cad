//! The swing of the view a sketch started on a face made, kept by the
//! operation that started that sketch: taking the sketch back turns the view
//! back to the one it left, bringing it back swings the view onto its plane
//! again, and taking back or bringing back any other step leaves the camera
//! alone.

use std::collections::HashMap;

use glam::DVec3;
use larissa_part::PartDocument;
use larissa_part::history::History;
use larissa_render::{OrbitCamera, ViewTransition};
use larissa_sketch::WorkPlane;

use super::state::{ViewMode, ViewportState};

/// Each swing a sketch started on a face made, by the number of the operation
/// that started it. A number is never handed out twice, so one kept for a step
/// dropped since names no other.
#[derive(Default)]
pub(super) struct Swings(HashMap<u32, Swing>);

/// The view as it stood — the camera, and whether it lay on a plane — and
/// the plane it swung square onto, framing `radius` around `center`.
#[derive(Clone, Copy)]
struct Swing {
    camera: OrbitCamera,
    mode: ViewMode,
    onto: (WorkPlane, DVec3, f64),
}

impl Swings {
    /// The swing kept for the operation at that place in the part's list.
    fn at(&self, history: &History, position: usize) -> Option<Swing> {
        let number = history.number_at(position)?;
        self.0.get(&number).copied()
    }
}

impl ViewportState {
    /// Keeps the view as it stands, and the plane it is about to look square
    /// onto, for the operation just recorded on the part: what its undo turns
    /// back to, and what its redo swings onto again.
    pub(super) fn keep_the_swing(
        &mut self,
        document: &PartDocument,
        plane: WorkPlane,
        center: DVec3,
        radius: f64,
    ) {
        let history = &document.history;
        let Some(number) = history
            .applied()
            .checked_sub(1)
            .and_then(|last| history.number_at(last))
        else {
            return;
        };
        let swing = Swing {
            camera: self.camera,
            mode: self.mode,
            onto: (plane, center, radius),
        };
        self.swings.0.insert(number, swing);
    }

    /// Takes the part's last step back. When that step started a sketch on a
    /// face, the view turns back to the one the sketch swung away from; after
    /// any other, it stays where it is. Says whether the part changed.
    pub(crate) fn undo(&mut self, document: &mut PartDocument) -> bool {
        if !document.undo() {
            return false;
        }
        let history = &document.history;
        if let Some(swing) = self.swings.at(history, history.applied()) {
            self.turn_back_to(swing);
        }
        true
    }

    /// Brings the part's next step back. When that step started a sketch on a
    /// face, the view swings onto its plane again, as the click did, the
    /// sketch left closed; after any other, it stays where it is. Says whether
    /// the part changed.
    pub(crate) fn redo(&mut self, document: &mut PartDocument) -> bool {
        if !document.redo() {
            return false;
        }
        let history = &document.history;
        let swing = history
            .applied()
            .checked_sub(1)
            .and_then(|last| self.swings.at(history, last));
        if let Some(Swing {
            onto: (plane, center, radius),
            ..
        }) = swing
        {
            self.look_at_plane(plane, center, radius);
        }
        true
    }

    /// Stands the camera where it stood and turns it to the angles it had,
    /// as a turn rather than a jump.
    fn turn_back_to(&mut self, Swing { camera, mode, .. }: Swing) {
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
