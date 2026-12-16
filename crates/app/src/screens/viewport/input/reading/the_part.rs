//! What a click of the measure tool reads off the part while no sketch is
//! open: the area of the face under the cursor, worked out by the kernel on
//! the part's whole body, said in the top bar. Like a sketch's reading, it
//! writes nothing, and hands back `false` on every path.

use glam::DVec3;

use crate::screens::SketchContext;
use crate::screens::sketch::Tool;
use crate::screens::viewport::ViewportState;
use crate::wording;

pub(in crate::screens::viewport::input) fn read_the_part(
    state: &ViewportState,
    context: &mut SketchContext<'_>,
    clicked: bool,
    (origin, direction): (DVec3, DVec3),
) -> bool {
    if !clicked || context.editor.tool != Tool::Measure {
        return false;
    }
    let body = context.document.body();
    let Some(area) = body
        .ray_hit(origin, direction)
        .and_then(|hit| body.area_of(hit.face))
    else {
        return false;
    };
    let scale = context.document.scale();
    context.editor.message = Some(wording::measure::area_of_a_face(
        context.lang,
        area * scale * scale,
        state.config.unit,
        state.config.measure_figures,
    ));
    false
}
