//! The view a sketch started on a face swung the camera away from, kept by
//! the operation that started that sketch: taking the sketch back turns the
//! view back to it, and taking back any other step leaves the camera alone.

use std::collections::HashMap;

use larissa_part::PartDocument;
use larissa_render::{OrbitCamera, ViewTransition};

use super::state::{ViewMode, ViewportState};

/// Each view a sketch started on a face swung away from, by the number of the
/// operation that started it. A number is never handed out twice, so one kept
/// for a step dropped since names no other.
#[derive(Default)]
pub(super) struct Swings(HashMap<u32, Left>);

/// The view as it stood: the camera, and whether it lay on a plane.
#[derive(Clone, Copy)]
struct Left {
    camera: OrbitCamera,
    mode: ViewMode,
}

impl ViewportState {
    /// Keeps the view as it stands for the operation just recorded on the
    /// part, to turn back to when that operation is taken back.
    pub(super) fn keep_the_view_to_come_back_to(&mut self, document: &PartDocument) {
        let history = &document.history;
        let Some(number) = history
            .applied()
            .checked_sub(1)
            .and_then(|last| history.number_at(last))
        else {
            return;
        };
        let left = Left {
            camera: self.camera,
            mode: self.mode,
        };
        self.swings.0.insert(number, left);
    }

    /// Takes the part's last step back. When that step started a sketch on a
    /// face, the view turns back to the one the sketch swung away from; after
    /// any other, it stays where it is. Says whether the part changed.
    pub(crate) fn undo(&mut self, document: &mut PartDocument) -> bool {
        if !document.undo() {
            return false;
        }
        let history = &document.history;
        let left = history
            .number_at(history.applied())
            .and_then(|number| self.swings.0.get(&number).copied());
        if let Some(left) = left {
            self.turn_back_to(left);
        }
        true
    }

    /// Stands the camera where it stood and turns it to the angles it had,
    /// as a turn rather than a jump.
    fn turn_back_to(&mut self, Left { camera, mode }: Left) {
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
