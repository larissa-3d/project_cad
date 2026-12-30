//! What one of the two may do to the part as it stands, drawn from a number.
//!
//! Each drawing comes at a place and of a size of its own, by its rank in the
//! order, so that no two of them could be taken for one another.

use glam::{DVec2, DVec3};
use larissa_part::history::{
    BlendShape, ChamferAsked, CutAsked, CutChange, EllipseResize, FaceAnchor, MirrorAsked,
    RepeatsAsked, SectionAsked, SideDrawing,
};
use larissa_part::{
    ExtrusionMode, Formula, Operation, PartDocument, PointRef, VariableChange, trim_at,
};
use larissa_sketch::{
    ArcId, ChosenAxis, CircleId, Constraint, Corner, CornerCutId, DimensionTarget, Element,
    EllipseId, PointId, SegmentId, Selection, SketchAxis, Support, WorkPlane,
};
use larissa_solid::soundness::Random;

use super::naming::Kind;
use crate::two_at_work::is_there;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum What {
    Line,
    LineFrom,
    Lines,
    Rectangle,
    Circle,
    Arc,
    Ellipse,
    PointOn,
    Size,
    SizeByVariable,
    Rule,
    Erase,
    Move,
    MoveMany,
    MoveSide,
    Turn,
    Resize,
    Round,
    CutCorner,
    Reshape,
    TakeOff,
    Mirror,
    HeldMirror,
    Around,
    AroundByVariable,
    Rows,
    AroundAgain,
    Trim,
    Split,
    Sketch,
    SketchOnFace,
    SketchOnSection,
    Raise,
    PutIn,
    RaiseAgain,
    Blend,
    Variable,
    SetVariable,
    Section,
    MoveSection,
    DropSection,
    Undo,
    Redo,
    Click,
    TakeTaskBack,
    PutTaskBack,
    KeepSome,
    TakeBackAllTheSame,
    SaveAndOpen,
    PutAwayAndOpen,
}

use What::*;

/// Each, and how many times out of all it is drawn.
pub const ODDS: [(What, usize); 50] = [
    (Line, 6),
    (LineFrom, 5),
    (Lines, 2),
    (Rectangle, 8),
    (Circle, 5),
    (Arc, 3),
    (Ellipse, 3),
    (PointOn, 3),
    (Size, 8),
    (SizeByVariable, 3),
    (Rule, 4),
    (Erase, 5),
    (Move, 3),
    (MoveMany, 3),
    (MoveSide, 2),
    (Turn, 2),
    (Resize, 4),
    (Round, 4),
    (CutCorner, 2),
    (Reshape, 4),
    (TakeOff, 4),
    (Mirror, 2),
    (HeldMirror, 2),
    (Around, 3),
    (AroundByVariable, 2),
    (Rows, 2),
    (AroundAgain, 4),
    (Trim, 4),
    (Split, 2),
    (Sketch, 4),
    (SketchOnFace, 7),
    (SketchOnSection, 3),
    (Raise, 9),
    (PutIn, 5),
    (RaiseAgain, 4),
    (Blend, 6),
    (Variable, 3),
    (SetVariable, 3),
    (Section, 3),
    (MoveSection, 1),
    (DropSection, 1),
    (Undo, 20),
    (Redo, 18),
    (Click, 10),
    (TakeTaskBack, 14),
    (PutTaskBack, 10),
    (KeepSome, 10),
    (TakeBackAllTheSame, 6),
    (SaveAndOpen, 5),
    (PutAwayAndOpen, 12),
];

pub struct Acting<'a> {
    pub part: &'a PartDocument,
    pub random: Random,
    /// The rank of this one among all that was asked.
    pub rank: usize,
}

/// The ranks of the elements of that kind that are drawn, in their order.
pub fn drawn(part: &PartDocument, sketch: usize, kind: Kind) -> Vec<usize> {
    let drawing = &part.sketches()[sketch];
    match kind {
        Kind::Point => drawing.live_points().map(|(one, _)| one.0).collect(),
        Kind::Segment => drawing.live_segments().map(|(one, _)| one.0).collect(),
        Kind::Circle => drawing.live_circles().map(|(one, _)| one.0).collect(),
        Kind::Arc => drawing.live_arcs().map(|(one, _)| one.0).collect(),
        Kind::Ellipse => drawing.live_ellipses().map(|(one, _)| one.0).collect(),
        Kind::Cut => drawing.live_corner_cuts().map(|(one, _)| one.0).collect(),
        other => panic!("{other:?} is of no drawing"),
    }
}

impl Acting<'_> {
    /// How far this drawing stands from the others, and how much larger it is.
    fn own(&self) -> f64 {
        self.rank as f64
    }

    /// A corner of the place this drawing has to itself.
    fn place(&self) -> DVec2 {
        let (column, row) = (self.rank % 6, self.rank / 6);
        DVec2::new(
            60.0 + 70.0 * column as f64,
            20.0 + 80.0 * row as f64 + 0.3 * self.own(),
        )
    }

    fn sketch(&mut self) -> Option<usize> {
        let there = 0..self.part.sketches().len();
        let there: Vec<usize> = there.filter(|one| is_there(self.part, *one)).collect();
        // The one drawn last is worked in more often than any.
        match self.random.chance(0.5) {
            true => there.last().copied(),
            false => self.one_of(&there),
        }
    }

    /// A drawing that has some of these, and which.
    fn having(&mut self, kind: Kind) -> Option<(usize, Vec<usize>)> {
        let first = self.sketch()?;
        let count = self.part.sketches().len();
        let all = (first..count).chain(0..first);
        let there = all.filter(|sketch| is_there(self.part, *sketch));
        let with = there.map(|sketch| {
            let mut ranks = drawn(self.part, sketch, kind);
            // The origin is no one's.
            ranks.retain(|rank| kind != Kind::Point || *rank != 0);
            (sketch, ranks)
        });
        let mut with = with.filter(|(_, ranks)| !ranks.is_empty());
        with.next()
    }

    fn one_of<T: Copy>(&mut self, all: &[T]) -> Option<T> {
        (!all.is_empty()).then(|| *self.random.pick(all))
    }

    fn one(&mut self, kind: Kind) -> Option<(usize, usize)> {
        let (sketch, ranks) = self.having(kind)?;
        Some((sketch, self.one_of(&ranks)?))
    }

    fn two(&mut self, kind: Kind) -> Option<(usize, usize, usize)> {
        let (sketch, mut ranks) = self.having(kind)?;
        let first = ranks.remove(self.random.below(ranks.len()));
        Some((sketch, first, self.one_of(&ranks)?))
    }

    fn at(&self, sketch: usize, point: PointId) -> DVec2 {
        self.part.sketches()[sketch].points()[point.0]
    }

    fn line(&self, sketch: usize, up: f64) -> Operation {
        let from = self.place() + DVec2::new(0.0, up);
        Operation::AddSegment {
            sketch,
            start: PointRef::New(from),
            end: PointRef::New(from + DVec2::new(30.0 + 0.7 * self.own(), 3.0)),
            construction: self.rank.is_multiple_of(5),
        }
    }

    /// A piece of a drawing something can be repeated from.
    fn element(&mut self) -> Option<(usize, Element)> {
        let kind = *self.random.pick(&[Kind::Segment, Kind::Circle, Kind::Arc]);
        if let Some((sketch, rank)) = self.one(kind) {
            let element = match kind {
                Kind::Circle => Element::Circle(CircleId(rank)),
                Kind::Arc => Element::Arc(ArcId(rank)),
                _ => Element::Segment(SegmentId(rank)),
            };
            return Some((sketch, element));
        }
        let (sketch, rank) = self.one(Kind::Segment)?;
        let element = Element::Segment(SegmentId(rank));
        Some((sketch, element))
    }

    fn a_variable(&mut self) -> Option<Formula> {
        let all: Vec<_> = self.part.variables().live().map(|(one, _)| one).collect();
        self.one_of(&all).map(Formula::Variable)
    }

    fn a_section(&self) -> SectionAsked {
        SectionAsked {
            plane: WorkPlane::XY,
            on: None,
            offset: 2.0 + 0.9 * self.own(),
            behind: SideDrawing::SeeThrough,
            in_front: SideDrawing::Opaque,
            tilt_about_u_degrees: 0.0,
            tilt_about_v_degrees: 0.0,
            pivot: DVec3::ZERO,
        }
    }

    /// What to record, or nothing when the part has nothing to do it to.
    pub fn operation(&mut self, what: What) -> Option<Operation> {
        let (place, own) = (self.place(), self.own());
        let new = |x: f64, y: f64| PointRef::New(place + DVec2::new(x, y));
        Some(match what {
            // `AroundAgain` and `RaiseAgain` are written again from what was
            // recorded, where the orders are played.
            Undo | Redo | Click | TakeTaskBack | PutTaskBack | KeepSome | TakeBackAllTheSame
            | SaveAndOpen | PutAwayAndOpen | AroundAgain | RaiseAgain => {
                return None;
            }
            Line => {
                let sketch = self.sketch()?;
                self.line(sketch, 0.0)
            }
            Lines => {
                let sketch = self.sketch()?;
                Operation::Gesture(vec![self.line(sketch, 0.0), self.line(sketch, 9.0)])
            }
            LineFrom => {
                let (sketch, point) = self.one(Kind::Point)?;
                Operation::AddSegment {
                    sketch,
                    start: PointRef::Existing(PointId(point)),
                    end: new(0.0, 0.0),
                    construction: false,
                }
            }
            Rectangle => Operation::AddRectangle {
                sketch: self.sketch()?,
                corner: new(0.0, 0.0),
                opposite: new(30.0 + 0.7 * own, 20.0 + 0.4 * own),
                construction: false,
            },
            Circle => {
                let radius = 8.0 + 0.3 * own;
                let on_the_rim = [new(radius, 0.0), new(0.0, radius), new(-radius, 0.0)];
                Operation::AddCircle {
                    sketch: self.sketch()?,
                    center: new(0.0, 0.0),
                    radius,
                    rim: on_the_rim[..self.random.below(4)].to_vec(),
                    construction: false,
                }
            }
            Arc => {
                let radius = 9.0 + 0.3 * own;
                Operation::AddArc {
                    sketch: self.sketch()?,
                    center: new(0.0, 0.0),
                    start: new(radius, 0.0),
                    end: new(0.0, radius),
                    construction: false,
                }
            }
            Ellipse => {
                let (long, short) = (14.0 + 0.3 * own, 6.0 + 0.2 * own);
                Operation::AddEllipse {
                    sketch: self.sketch()?,
                    center: new(0.0, 0.0),
                    first: [new(-long, 0.0), new(long, 0.0)],
                    second: [new(0.0, -short), new(0.0, short)],
                    construction: false,
                    drawn: None,
                }
            }
            PointOn => {
                let (sketch, segment) = self.one(Kind::Segment)?;
                let segment = SegmentId(segment);
                let (from, to) = self.part.sketches()[sketch].endpoints(segment);
                Operation::AddPoint {
                    sketch,
                    position: from.lerp(to, 0.3 + 0.01 * own),
                    on: vec![Support::Segment(segment)],
                }
            }
            Size | SizeByVariable => {
                let kind =
                    *self
                        .random
                        .pick(&[Kind::Segment, Kind::Segment, Kind::Circle, Kind::Arc]);
                let (sketch, rank) = self.one(kind)?;
                let target = match kind {
                    Kind::Circle => DimensionTarget::Radius(CircleId(rank)),
                    Kind::Arc => DimensionTarget::ArcRadius(ArcId(rank)),
                    _ => DimensionTarget::Length(SegmentId(rank)),
                };
                let now = self.part.measured(sketch, target)?;
                let value = match what {
                    Size => (now * 1.1 + 0.1 * own).into(),
                    _ => self.a_variable()?,
                };
                Operation::SetDimension {
                    sketch,
                    target,
                    value,
                    placement: None,
                }
            }
            Rule => {
                let kind = *self
                    .random
                    .pick(&[Kind::Segment, Kind::Segment, Kind::Circle]);
                let (sketch, first, second) = self.two(kind)?;
                let sides = (SegmentId(first), SegmentId(second));
                let constraint = match (kind, self.random.below(3)) {
                    (Kind::Circle, _) => Constraint::EqualRadius {
                        first: CircleId(first),
                        second: CircleId(second),
                    },
                    (_, 0) => Constraint::Parallel {
                        first: sides.0,
                        second: sides.1,
                    },
                    (_, 1) => Constraint::Perpendicular {
                        first: sides.0,
                        second: sides.1,
                    },
                    _ => Constraint::Equal {
                        first: sides.0,
                        second: sides.1,
                    },
                };
                Operation::Constrain { sketch, constraint }
            }
            Erase => {
                let (sketch, first) = self.element()?;
                let others = drawn(self.part, sketch, Kind::Segment);
                let other = self
                    .one_of(&others)
                    .map(|one| Element::Segment(SegmentId(one)));
                let mut elements = vec![first];
                elements.extend(other.filter(|one| *one != first && self.rank % 2 == 1));
                let sizes = self.part.sketches()[sketch].dimensions().iter();
                let sizes = sizes.map(|size| size.target).filter(is_asked_for);
                let sizes: Vec<_> = sizes.collect();
                Operation::EraseMany {
                    sketch,
                    elements,
                    dimensions: self.one_of(&sizes).into_iter().collect(),
                    constraints: Vec::new(),
                }
            }
            Move => {
                let (sketch, point) = self.one(Kind::Point)?;
                let point = PointId(point);
                Operation::MovePoint {
                    sketch,
                    point,
                    position: self.at(sketch, point) + DVec2::new(1.5 + 0.1 * own, -2.5),
                    merged_into: None,
                    on: Vec::new(),
                    let_go: false,
                }
            }
            MoveMany | Turn => {
                let (sketch, first, second) = self.two(Kind::Point)?;
                let points = vec![PointId(first), PointId(second)];
                match what {
                    Turn => Operation::TurnShape {
                        sketch,
                        about: self
                            .at(sketch, points[0])
                            .midpoint(self.at(sketch, points[1])),
                        points,
                        angle: 0.1 + 0.01 * own,
                    },
                    _ => Operation::MoveMany {
                        sketch,
                        points,
                        by: DVec2::new(-1.0, 2.0 + 0.1 * own),
                    },
                }
            }
            MoveSide => {
                let (sketch, segment) = self.one(Kind::Segment)?;
                let segment = SegmentId(segment);
                let (from, to) = self.part.sketches()[sketch].endpoints(segment);
                Operation::MoveSegment {
                    sketch,
                    segment,
                    by: (to - from).normalize_or_zero().perp() * (1.0 + 0.1 * own),
                }
            }
            Resize => {
                let kind = *self.random.pick(&[Kind::Circle, Kind::Arc, Kind::Ellipse]);
                let (sketch, rank) = self.one(kind)?;
                let drawing = &self.part.sketches()[sketch];
                match kind {
                    Kind::Circle => Operation::ResizeCircle {
                        sketch,
                        circle: CircleId(rank),
                        reach: drawing.circles()[rank].radius * 1.1,
                    },
                    Kind::Arc => {
                        let arc = drawing.arcs()[rank];
                        let radius = self
                            .at(sketch, arc.center)
                            .distance(self.at(sketch, arc.start));
                        Operation::ResizeArc {
                            sketch,
                            arc: ArcId(rank),
                            reach: radius * 1.1,
                        }
                    }
                    _ => Operation::ResizeEllipse(EllipseResize {
                        sketch,
                        ellipse: EllipseId(rank),
                        reach: 1.1,
                    }),
                }
            }
            Round | CutCorner => {
                let (sketch, points) = self.having(Kind::Point)?;
                let drawing = &self.part.sketches()[sketch];
                let is_a_corner = |point: &PointId| {
                    let sides = drawing.live_segments().filter(|(_, side)| {
                        (side.start == *point || side.end == *point) && !side.construction
                    });
                    let is_cut = drawing
                        .live_corner_cuts()
                        .any(|(_, cut)| cut.corner == *point);
                    sides.count() == 2 && !is_cut
                };
                let corners = points.into_iter().map(PointId).filter(is_a_corner);
                let corners: Vec<PointId> = corners.collect();
                let corners = vec![Corner::At(self.one_of(&corners)?)];
                match what {
                    Round => Operation::Fillet {
                        sketch,
                        corners,
                        radius: (2.0 + 0.05 * own).into(),
                        construction: false,
                    },
                    _ => Operation::Chamfer {
                        sketch,
                        corners,
                        mode: ChamferAsked::Equal((1.5 + 0.05 * own).into()),
                        construction: false,
                    },
                }
            }
            Reshape | TakeOff => {
                let (sketch, cut) = self.one(Kind::Cut)?;
                let cut = CornerCutId(cut);
                Operation::CutChange(match what {
                    TakeOff => CutChange::TakeOff {
                        sketch,
                        cuts: vec![cut],
                    },
                    _ => CutChange::Reshape {
                        sketch,
                        cut,
                        value: CutAsked::Fillet((3.0 + 0.05 * own).into()),
                    },
                })
            }
            Mirror | HeldMirror => {
                let (sketch, element) = self.element()?;
                let elements = vec![element];
                let axis = ChosenAxis::Sketch(SketchAxis::V);
                match what {
                    Mirror => Operation::Mirror {
                        sketch,
                        elements,
                        axis,
                    },
                    _ => Operation::HeldMirror(MirrorAsked {
                        sketch,
                        elements,
                        axis,
                    }),
                }
            }
            Around | AroundByVariable => {
                let (sketch, element) = self.element()?;
                let centres = self.away_from(sketch, element);
                Operation::CircularPattern {
                    sketch,
                    elements: vec![element],
                    centre: self.one_of(&centres)?,
                    degrees: (31.0 + own).into(),
                    count: match what {
                        Around => 3.0.into(),
                        _ => self.a_count()?,
                    },
                }
            }
            Rows => {
                let (sketch, element) = self.element()?;
                let repeats = |step: f64| RepeatsAsked {
                    step: step.into(),
                    count: 2.0.into(),
                };
                Operation::RectangularPattern {
                    sketch,
                    elements: vec![element],
                    direction: ChosenAxis::Sketch(SketchAxis::U),
                    along: repeats(520.0 + own),
                    across: repeats(610.0 + own),
                }
            }
            Trim => {
                let kind = *self.random.pick(&[
                    Kind::Circle,
                    Kind::Circle,
                    Kind::Segment,
                    Kind::Arc,
                    Kind::Ellipse,
                ]);
                let (sketch, rank) = self.one(kind)?;
                let drawing = &self.part.sketches()[sketch];
                let (curve, place) = match kind {
                    Kind::Circle => {
                        let circle = drawing.circles()[rank];
                        let across = DVec2::from_angle(0.7) * circle.radius;
                        let center = self.at(sketch, circle.center);
                        (Element::Circle(CircleId(rank)), center + across)
                    }
                    Kind::Segment => {
                        let (from, to) = drawing.endpoints(SegmentId(rank));
                        (Element::Segment(SegmentId(rank)), from.lerp(to, 0.05))
                    }
                    Kind::Arc => {
                        let start = self.at(sketch, drawing.arcs()[rank].start);
                        (Element::Arc(ArcId(rank)), start)
                    }
                    _ => {
                        let on = drawing.ellipse_draft(EllipseId(rank)).at(0.7);
                        (Element::Ellipse(EllipseId(rank)), on)
                    }
                };
                trim_at(drawing, sketch, curve, place)?
            }
            Split => {
                let (sketch, segment) = self.one(Kind::Segment)?;
                let segment = SegmentId(segment);
                let (from, to) = self.part.sketches()[sketch].endpoints(segment);
                Operation::Split {
                    sketch,
                    segments: vec![segment],
                    arcs: Vec::new(),
                    at: from.lerp(to, 0.4),
                }
            }
            Sketch => Operation::CreateSketch {
                plane: WorkPlane {
                    origin: DVec3::Z * 50.0 * own,
                    ..WorkPlane::XY
                },
                on: None,
            },
            SketchOnFace => {
                let body = self.part.body();
                let flat = (0..body.faces_end()).filter(|face| body.has_face(*face));
                let flat: Vec<usize> = flat.filter(|face| body.plane_of(*face).is_some()).collect();
                let face = self.one_of(&flat)?;
                let side = body.plane_of(face)?;
                let up = match side.normal.z.abs() < 0.5 {
                    true => DVec3::Z,
                    false => DVec3::Y,
                };
                Operation::CreateSketch {
                    plane: WorkPlane::from_face(&side.corners, side.normal, up),
                    on: Some(FaceAnchor { face, up }),
                }
            }
            SketchOnSection => {
                let sections = self.part.sections();
                let one = sections.get(self.random.below(sections.len()))?;
                Operation::CreateSketchOnSection {
                    section: one.id,
                    plane: one.cutting_plane()?,
                }
            }
            Raise | PutIn => {
                let (sketch, inside) = self.an_area()?;
                let areas = self.part.areas_at(sketch, &[inside]);
                (areas.len() == 1).then_some(())?;
                Operation::Extrude {
                    sketch,
                    areas,
                    distance: match self.random.below(4) {
                        0 => self.a_variable()?,
                        _ => (5.0 + 0.5 * own).into(),
                    },
                    mode: match self.random.below(6) {
                        0 => ExtrusionMode::Cut,
                        _ => ExtrusionMode::Add,
                    },
                }
            }
            Blend => {
                let edges = self.part.body().edge_names();
                let edge = edges.get(self.random.below(edges.len()))?;
                Operation::Blend {
                    edges: vec![edge.clone()],
                    shape: *self.random.pick(&[BlendShape::Fillet, BlendShape::Chamfer]),
                    size: (0.5 + 0.02 * own).into(),
                }
            }
            Variable => Operation::Variable(VariableChange::Added {
                name: format!("v{}", self.rank),
                formula: (17.0 + own).into(),
            }),
            SetVariable => {
                let all = self.part.variables().live();
                let all: Vec<_> = all.map(|(id, one)| (id, one.name().to_string())).collect();
                let (variable, name) = all.get(self.random.below(all.len()))?.clone();
                Operation::Variable(VariableChange::Edited {
                    variable,
                    name,
                    formula: (19.0 + own).into(),
                })
            }
            Section => Operation::SaveSection(self.a_section()),
            MoveSection | DropSection => {
                let sections = self.part.sections();
                let section = sections.get(self.random.below(sections.len()))?.id;
                match what {
                    DropSection => Operation::DeleteSection { section },
                    _ => Operation::EditSection {
                        section,
                        to: self.a_section(),
                    },
                }
            }
        })
    }

    /// The key step an extrusion of that drawing is put in after: its own, or a
    /// later one, and never the last.
    pub fn among(&mut self, raised: &Operation) -> Option<usize> {
        let Operation::Extrude { sketch, .. } = raised else {
            return None;
        };
        let history = &self.part.history;
        let own = history.key_step_of_sketch(*sketch)?;
        let after = history.key_steps().count().checked_sub(own + 1)?;
        (after > 0).then(|| own + self.random.below(after))
    }

    /// A count of three or so that a variable says: set again, it stays one.
    fn a_count(&mut self) -> Option<Formula> {
        let all = self.part.variables().live().map(|(_, one)| one.name());
        let all: Vec<&str> = all.collect();
        let name = self.one_of(&all)?;
        let written = format!("2 + {name} / {name}");
        self.part.variables().read(&written).ok()
    }

    /// The points an element can be turned about without falling on itself.
    fn away_from(&self, sketch: usize, element: Element) -> Vec<PointId> {
        let drawing = &self.part.sketches()[sketch];
        let own = drawing.points_of(&[Selection::Element(element)]);
        let points = drawing.live_points().filter(|(point, at)| {
            let is_clear = |one: &PointId| self.at(sketch, *one).distance(*at) > 12.0;
            point.0 != 0 && own.iter().all(is_clear)
        });
        points.map(|(point, _)| point).collect()
    }

    /// A drawing, and a place that falls in one area of it.
    fn an_area(&mut self) -> Option<(usize, DVec2)> {
        let first = self.sketch()?;
        let count = self.part.sketches().len();
        for sketch in (first..count).chain(0..first) {
            if !is_there(self.part, sketch) {
                continue;
            }
            let regions = self.part.sketches()[sketch].regions();
            let inside = regions.iter().filter_map(|region| {
                let [a, b, c] = *region.face_triangles().first()?;
                Some((a + b + c) / 3.0)
            });
            let inside: Vec<DVec2> = inside.collect();
            if let Some(inside) = self.one_of(&inside) {
                return Some((sketch, inside));
            }
        }
        None
    }
}

/// A size the campaign knows how to name again.
fn is_asked_for(target: &DimensionTarget) -> bool {
    matches!(
        target,
        DimensionTarget::Length(_) | DimensionTarget::Radius(_) | DimensionTarget::ArcRadius(_)
    )
}
