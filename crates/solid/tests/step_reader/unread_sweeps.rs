//! Solids one face of which may be written on a swept or an offset surface
//! the reader does not take, beside the same solid with every face plain.

use glam::DVec3;

use super::hand_written::{Draft, flag};

/// How the cone of [`a_cone_turned_from_its_side`] is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cone {
    /// Its ground a plane, its side bounded by its rim.
    Plain,
    /// Its ground a whole line square to the axis, turned.
    GroundOfAWholeLine,
    /// Its ground a stretch of that line, as long either side of the axis,
    /// turned.
    GroundOfAStretchAcrossTheAxis,
    /// Its side bounded by nothing but its apex.
    SideOfItsApexAlone,
}

/// The cone of radius 3 on the ground and height 4, its side the whole line
/// through (3, 0, 0) and its apex, turned about Z.
pub fn a_cone_turned_from_its_side(cone: Cone) -> String {
    let mut draft = Draft::new();
    let (foot, top) = (DVec3::X * 3.0, DVec3::Z * 4.0);
    let rim = draft.circle(DVec3::ZERO, 3.0);
    let (origin, up) = (draft.point(DVec3::ZERO), draft.direction(DVec3::Z));
    let axis = draft.add(format!("AXIS1_PLACEMENT('',#{origin},#{up})"));
    let line = |draft: &mut Draft, from: DVec3, way: DVec3| {
        let (point, along) = (draft.point(from), draft.direction(way));
        let vector = draft.add(format!("VECTOR('',#{along},1.)"));
        draft.add(format!("LINE('',#{point},#{vector})"))
    };
    let side = line(&mut draft, foot, (top - foot).normalize());
    let side = draft.add(format!("SURFACE_OF_REVOLUTION('',#{side},#{axis})"));
    let ground = if matches!(cone, Cone::Plain | Cone::SideOfItsApexAlone) {
        draft.level_plane(DVec3::ZERO)
    } else {
        let mut across = line(&mut draft, DVec3::ZERO, DVec3::X);
        if cone == Cone::GroundOfAStretchAcrossTheAxis {
            across = draft.add(format!(
                "TRIMMED_CURVE('',#{across},(PARAMETER_VALUE(-3.)),(PARAMETER_VALUE(3.)),.T.,\
                 .PARAMETER.)"
            ));
        }
        draft.add(format!("SURFACE_OF_REVOLUTION('',#{across},#{axis})"))
    };
    let side = if cone == Cone::SideOfItsApexAlone {
        let apex = draft.vertex(top);
        let around = draft.add(format!("VERTEX_LOOP('',#{apex})"));
        let bound = draft.add(format!("FACE_OUTER_BOUND('',#{around},.T.)"));
        draft.add(format!("ADVANCED_FACE('',(#{bound}),#{side},.T.)"))
    } else {
        draft.face(side, true, &[&[(rim, true)]])
    };
    let ground = draft.face(ground, false, &[&[(rim, false)]]);
    draft.file(&[side, ground])
}

/// The post 10 high over the ellipse reaching 5 along X and 3 along Y, its
/// wall the ellipse raised, or the surface standing `off` that one.
pub fn an_elliptic_post(off: Option<f64>) -> String {
    let mut draft = Draft::new();
    let mut ellipse = |height: f64| {
        let up = DVec3::Z * height;
        let start = draft.vertex(DVec3::X * 5.0 + up);
        let placement = draft.placement(up, DVec3::Z, DVec3::X);
        let ellipse = draft.add(format!("ELLIPSE('',#{placement},5.,3.)"));
        let edge = draft.add(format!("EDGE_CURVE('',#{start},#{start},#{ellipse},.T.)"));
        (ellipse, edge)
    };
    let ((ellipse, low), (_, high)) = (ellipse(0.0), ellipse(10.0));
    let up = draft.direction(DVec3::Z);
    let vector = draft.add(format!("VECTOR('',#{up},10.)"));
    let mut wall = draft.add(format!(
        "SURFACE_OF_LINEAR_EXTRUSION('',#{ellipse},#{vector})"
    ));
    if let Some(off) = off {
        wall = draft.add(format!(
            "OFFSET_SURFACE('',#{wall},{off:?},{})",
            flag(false)
        ));
    }
    let (ground, lid) = (
        draft.level_plane(DVec3::ZERO),
        draft.level_plane(DVec3::Z * 10.0),
    );
    let faces = [
        draft.face(ground, false, &[&[(low, false)]]),
        draft.face(wall, true, &[&[(low, true)], &[(high, false)]]),
        draft.face(lid, true, &[&[(high, true)]]),
    ];
    draft.file(&faces)
}
