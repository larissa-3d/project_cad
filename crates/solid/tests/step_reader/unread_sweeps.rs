//! Solids one face of which may be written on a swept or an offset surface
//! the reader does not take, beside the same solid with every face plain.

use std::f64::consts::TAU;

use glam::DVec3;

use super::hand_written::{Draft, flag};

/// How the cone of [`a_cone_turned_from_its_side`] is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cone {
    /// Its ground a plane, its side bounded by its rim.
    Plain,
    /// Its ground a whole line square to the axis, turned.
    GroundOfAWholeLine,
    /// Its ground a stretch of that line, its middle `beside` the axis, turned.
    GroundOfAStretchAcrossTheAxis { beside: f64 },
    /// Its side bounded by nothing but its apex.
    SideOfItsApexAlone,
    /// Its side bounded by nothing but its apex, and turned from a stretch of
    /// its line that has its middle where the line stands `beside` the axis:
    /// under the apex where that is more than nought, and past it where less.
    SideOfAStretchAcrossItsApex { beside: f64 },
}

/// The cone of radius 3 on the ground and height 4, its side the whole line
/// through (3, 0, 0) and its apex, 5 along it, turned about Z.
pub fn a_cone_turned_from_its_side(cone: Cone) -> String {
    a_cone_cornered_off_its_apex(cone, 0.0)
}

/// [`a_cone_turned_from_its_side`], the corner of a side bounded by nothing
/// but its apex written `off` it along the axis.
pub fn a_cone_cornered_off_its_apex(cone: Cone, off: f64) -> String {
    let of_its_apex_alone = matches!(
        cone,
        Cone::SideOfItsApexAlone | Cone::SideOfAStretchAcrossItsApex { .. }
    );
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
    let mut side = line(&mut draft, foot, (top - foot).normalize());
    if let Cone::SideOfAStretchAcrossItsApex { beside } = cone {
        side = draft.stretch(side, [0.0, 10.0 * (1.0 - beside / 3.0)]);
    }
    let side = draft.add(format!("SURFACE_OF_REVOLUTION('',#{side},#{axis})"));
    let ground = if cone == Cone::Plain || of_its_apex_alone {
        draft.level_plane(DVec3::ZERO)
    } else {
        let mut across = line(&mut draft, DVec3::ZERO, DVec3::X);
        if let Cone::GroundOfAStretchAcrossTheAxis { beside } = cone {
            across = draft.stretch(across, [-3.0, 3.0 + 2.0 * beside]);
        }
        draft.add(format!("SURFACE_OF_REVOLUTION('',#{across},#{axis})"))
    };
    let side = if of_its_apex_alone {
        draft.face_of_corners(side, true, &[top + DVec3::Z * off])
    } else {
        draft.face(side, true, &[&[(rim, true)]])
    };
    let ground = draft.face(ground, false, &[&[(rim, false)]]);
    draft.file(&[side, ground])
}

/// The spindle a circle of radius 3 about (2, 0, 0) turns about Z between the
/// two points it crosses Z at, its one face bounded by those two alone and
/// facing as its surface does or not, the circle trimmed to the stretch that
/// has its middle `beside` the axis at the upper one, on the side of the
/// circle's centre where that is more than nought, and ends at the lower.
pub fn a_spindle_turned_from_a_stretch_across_an_apex(beside: f64, same_sense: bool) -> String {
    a_spindle_cornered_off_its_apexes(Some(beside), same_sense, [0.0, 0.0])
}

/// [`a_spindle_turned_from_a_stretch_across_an_apex`], or the one its whole
/// circle turns where no middle is given, its two corners written `aside` of
/// the axis, the way of the circle's centre, and `past` their apexes along it.
pub fn a_spindle_cornered_off_its_apexes(
    beside: Option<f64>,
    same_sense: bool,
    [aside, past]: [f64; 2],
) -> String {
    let mut draft = Draft::new();
    let placement = draft.placement(DVec3::X * 2.0, DVec3::NEG_Y, DVec3::X);
    let mut turned = draft.add(format!("CIRCLE('',#{placement},3.)"));
    if let Some(beside) = beside {
        let upper = |off: f64| ((off - 2.0) / 3.0).acos();
        let lower = TAU - upper(0.0);
        turned = draft.stretch(turned, [2.0 * upper(beside) - lower, lower]);
    }
    let (origin, up) = (draft.point(DVec3::ZERO), draft.direction(DVec3::Z));
    let axis = draft.add(format!("AXIS1_PLACEMENT('',#{origin},#{up})"));
    let turned = draft.add(format!("SURFACE_OF_REVOLUTION('',#{turned},#{axis})"));
    let corner = |way: f64| DVec3::new(aside, 0.0, way * (5f64.sqrt() + past));
    let face = draft.face_of_corners(turned, same_sense, &[corner(-1.0), corner(1.0)]);
    draft.file(&[face])
}

impl Draft {
    /// `curve` trimmed from one of its parameters to another, the way it runs.
    fn stretch(&mut self, curve: usize, [from, to]: [f64; 2]) -> usize {
        self.add(format!(
            "TRIMMED_CURVE('',#{curve},(PARAMETER_VALUE({from:?})),(PARAMETER_VALUE({to:?})),.T.,\
             .PARAMETER.)"
        ))
    }

    /// A face bounded by nothing but points of its surface.
    fn face_of_corners(&mut self, surface: usize, same_sense: bool, corners: &[DVec3]) -> usize {
        let bounds: Vec<String> = (corners.iter().enumerate())
            .map(|(rank, &corner)| {
                let vertex = self.vertex(corner);
                let around = self.add(format!("VERTEX_LOOP('',#{vertex})"));
                let kind = if rank == 0 {
                    "FACE_OUTER_BOUND"
                } else {
                    "FACE_BOUND"
                };
                format!("#{}", self.add(format!("{kind}('',#{around},.T.)")))
            })
            .collect();
        self.add(format!(
            "ADVANCED_FACE('',({}),#{surface},{})",
            bounds.join(","),
            flag(same_sense)
        ))
    }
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
