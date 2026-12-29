//! A model holds a step of the part while it works on it: by hand, neither that
//! step nor what it rests on is changed, and the rest of the part is free.
//!
//! Slice 1 of #1370, its criteria "The lock covers the step and what it depends
//! on, is widened to the whole part on request" and "The user can always take
//! it back", as the part keeps them; what the model and the user read of it is
//! `larissa_mcp`'s and `larissa_app`'s. What a step rests on is in
//! `what_a_step_rests_on.rs`.
//!
//! The names asserted, exported by `larissa_part`:
//! - `Holder(pub u64)`: which model, `Copy`, `Eq`; the caller hands them out;
//! - `Hold { Step(u32), WholePart }`, `Copy`, `Eq`: a step by the number of the
//!   operation that opened it, a blend as much as a key step;
//! - `PartDocument::hold(&mut self, by: Holder, held: Hold) -> Result<(),
//!   NotHeld>`: one hold a model, the last one taken replacing the one before.
//!   `NotHeld::Gone`: no step in effect was opened by that number.
//!   `NotHeld::HeldByAnother(Holder)`: another holds the whole part, or a step
//!   that is this one, rests on it or is rested on by it; and the whole part is
//!   refused while another holds anything. Two steps that only stand on the
//!   same one are held side by side. Refused, the hold there was stays;
//! - `PartDocument::release(&mut self, by: Holder)`, which does nothing for one
//!   that holds nothing;
//! - `PartDocument::held_by(&self, by: Holder) -> Option<Hold>`;
//! - `PartDocument::who_holds(&self, step: u32) -> Option<HeldOff>`: whose hold
//!   covers that step, as the one held or as one it rests on; for the screen;
//! - `HeldOff { by: Holder, hold: Hold }`: what stands in the way, the hold
//!   itself and not the step under it that was touched;
//! - `PartDocument::take_held_off(&mut self) -> Option<HeldOff>`: why the last
//!   gesture was refused, given once. It is the one place to read it: `undo`,
//!   `redo` and `lay_in_place_of` answer `false` as well, `change_variable`
//!   `Err(Refused::Held(HeldOff))`, and the others nothing in particular;
//! - `PartDocument::copy_to_work_on(&self) -> PartDocument`: the part with no
//!   hold on it, for a model to work in. A `clone` keeps the holds;
//! - `PartDocument::take_holds_of(&mut self, before: &PartDocument)`: the holds
//!   of the part this one takes the place of, but for those whose step is gone.
//!
//! The holds are in memory: in no file, in nothing that tells two parts apart,
//! and neither taking nor releasing one raises the version.
//!
//! Refused, a gesture is refused whole: the part, what can be redone, the eyes
//! of the sections and the version stay as they were. Every way there is to
//! change a part by hand is tried on both sides:
//! - what touches a held step of matter, its sketch or a variable under them,
//!   and what does not —
//!   `what_touches_a_held_extrusion_its_sketch_or_its_variables_is_refused_whole`,
//!   `what_touches_nothing_held_goes_through`
//! - what touches a held sketch or the section under it, and what does not —
//!   `what_touches_a_held_sketch_or_the_section_under_it_is_refused_whole`,
//!   `the_other_section_and_its_eye_are_free`
//! - matter put in under a held blend, which stands on all the matter before
//!   it — `matter_is_not_put_in_under_a_held_blend_and_goes_in_after_it`
//! - a rule laid in the place of a dimension —
//!   `a_rule_takes_the_place_of_a_dimension_only_in_a_sketch_nobody_holds`
//! - undo, redo and going back in the history, judged on every operation they
//!   would cross —
//!   `an_undo_further_down_is_free_and_one_that_touches_what_is_held_is_refused`,
//!   `a_redo_further_down_is_free_and_one_that_touches_what_is_held_is_refused`,
//!   `going_back_past_what_is_held_is_refused_whole`
//! - compacting writes every step again, and is refused while anything is held —
//!   `the_history_is_not_compacted_while_a_step_is_held`
//! - the whole part — `the_whole_part_held_nothing_is_changed`
//! - taken back — `released_the_part_is_free_again`
//! - the step going away, and one not there —
//!   `a_step_that_is_not_there_is_not_held`,
//!   `a_hold_lands_with_the_model_s_work_and_ends_with_its_step`
//! - the model's own work — `a_model_works_freely_in_its_own_copy`
//! - several models — `two_models_do_not_hold_the_same_steps`
//! - not kept — `a_hold_is_in_no_file_no_comparison_and_no_version`

use std::cell::RefCell;
use std::io::{Cursor, Read};
use std::path::Path;

use glam::{DVec2, DVec3};
use larissa_part::history::{BlendShape, SectionAsked, SideDrawing};
use larissa_part::{
    ExtrusionMode, FileError, Files, HeldOff, Hold, Holder, NotHeld, Operation, PartDocument,
    PointRef, Refused, VariableChange, VariableId,
};
use larissa_sketch::{Constraint, DimensionTarget, InPlace, SegmentId, Sketch, WorkPlane};

const A_MODEL: Holder = Holder(1);
const ANOTHER: Holder = Holder(2);

const BASE: VariableId = VariableId(0);
const WIDTH: VariableId = VariableId(1);
const SPARE: VariableId = VariableId(2);

fn long_ago() -> chrono::DateTime<chrono::Utc> {
    "2026-12-29T09:00:00Z".parse().expect("a date")
}

/// Records an operation, and says its number.
fn done(part: &mut PartDocument, operation: Operation) -> u32 {
    let number = part.history.next_number();
    part.apply(operation);
    assert_eq!(
        part.history.next_number(),
        number + 1,
        "the fixture wants its operation recorded",
    );
    number
}

fn on(plane: WorkPlane) -> Operation {
    Operation::CreateSketch { plane, on: None }
}

fn a_rectangle(sketch: usize, from: f64, width: f64) -> Operation {
    Operation::AddRectangle {
        sketch,
        corner: PointRef::New(DVec2::new(from, 0.0)),
        opposite: PointRef::New(DVec2::new(from + width, 10.0)),
        construction: false,
    }
}

fn a_line(sketch: usize) -> Operation {
    Operation::AddSegment {
        sketch,
        start: PointRef::New(DVec2::new(0.0, 60.0)),
        end: PointRef::New(DVec2::new(30.0, 60.0)),
        construction: false,
    }
}

fn raised(part: &PartDocument, sketch: usize, at: f64, distance: f64) -> Operation {
    Operation::Extrude {
        sketch,
        areas: part.areas_at(sketch, &[DVec2::new(at, 5.0)]),
        distance: distance.into(),
        mode: ExtrusionMode::Add,
    }
}

fn a_section(plane: WorkPlane, offset: f64) -> SectionAsked {
    SectionAsked {
        plane,
        on: None,
        offset,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    }
}

fn added(part: &PartDocument, name: &str, formula: &str) -> VariableChange {
    VariableChange::Added {
        name: name.to_string(),
        formula: part.variables().read(formula).expect("it reads"),
    }
}

fn set(variable: VariableId, name: &str, value: f64) -> VariableChange {
    VariableChange::Edited {
        variable,
        name: name.to_string(),
        formula: value.into(),
    }
}

/// The part every gesture is tried on, and the steps its tests name.
struct Bracket {
    part: PartDocument,
    /// The extrusion of sketch 0, a rectangle as wide as `width`, which is
    /// written from `base`.
    block: u32,
    /// Sketch 1, on XY beside the block, and its extrusion.
    beside: u32,
    post: u32,
    /// Section 0, along XZ, and sketch 2 laid on it.
    section: u32,
    on_the_cut: u32,
}

/// `base`, `width` and `spare`, the last one used by nothing; two sketches on
/// XY each raised; two sections; a sketch on the first; and a sketch on YZ,
/// sketch 3, where nothing stands.
fn a_bracket() -> Bracket {
    let mut part = PartDocument::new("Bracket", long_ago());
    for (name, formula) in [("base", "4"), ("width", "base * 5"), ("spare", "3")] {
        let change = added(&part, name, formula);
        part.change_variable(change).expect("nothing to refuse");
    }
    done(&mut part, on(WorkPlane::XY));
    done(&mut part, a_rectangle(0, 0.0, 20.0));
    let width = part.variables().read("width").expect("it reads");
    done(
        &mut part,
        Operation::SetDimension {
            sketch: 0,
            target: DimensionTarget::Length(SegmentId(0)),
            value: width,
            placement: None,
        },
    );
    let extrusion = raised(&part, 0, 5.0, 10.0);
    let block = done(&mut part, extrusion);
    let beside = done(&mut part, on(WorkPlane::XY));
    done(&mut part, a_rectangle(1, 40.0, 10.0));
    let extrusion = raised(&part, 1, 45.0, 5.0);
    let post = done(&mut part, extrusion);
    let section = done(
        &mut part,
        Operation::SaveSection(a_section(WorkPlane::XZ, -5.0)),
    );
    done(
        &mut part,
        Operation::SaveSection(a_section(WorkPlane::YZ, 5.0)),
    );
    let plane = part.sections()[0].cutting_plane().expect("it cuts");
    let on_the_cut = done(
        &mut part,
        Operation::CreateSketchOnSection { section: 0, plane },
    );
    done(&mut part, on(WorkPlane::YZ));
    Bracket {
        part,
        block,
        beside,
        post,
        section,
        on_the_cut,
    }
}

fn held(part: &PartDocument, step: u32) -> PartDocument {
    let mut part = part.clone();
    part.hold(A_MODEL, Hold::Step(step))
        .expect("the step is there, and nobody holds it");
    assert_eq!(part.held_by(A_MODEL), Some(Hold::Step(step)));
    part
}

/// What of a part a refused gesture has to leave alone.
#[derive(Debug, PartialEq)]
struct Standing {
    drawings: String,
    volume: f64,
    eyes: [Option<bool>; 2],
    version: u64,
    hold: Option<Hold>,
}

fn standing(part: &PartDocument) -> Standing {
    Standing {
        drawings: format!("{:?}", part.sketches()),
        volume: part.body().volume(),
        eyes: [part.section_choice(0), part.section_choice(1)],
        version: part.version(),
        hold: part.held_by(A_MODEL),
    }
}

type Gesture<'a> = (&'a str, Box<dyn Fn(&mut PartDocument) + 'a>);

fn gesture<'a>(what: &'a str, does: impl Fn(&mut PartDocument) + 'a) -> Gesture<'a> {
    (what, Box::new(does))
}

fn applied<'a>(what: &'a str, operation: Operation) -> Gesture<'a> {
    gesture(what, move |part| {
        part.apply(operation.clone());
    })
}

/// Each gesture is made on the part as it stands, held, and changes nothing.
fn assert_refused(part: &PartDocument, hold: Hold, gestures: Vec<Gesture>) {
    for (what, does) in gestures {
        let mut tried = part.clone();
        assert_eq!(tried.take_held_off(), None, "{what}: before it is made");

        does(&mut tried);

        assert_eq!(
            tried.take_held_off(),
            Some(HeldOff { by: A_MODEL, hold }),
            "{what}: what stood in the way",
        );
        assert_eq!(tried.take_held_off(), None, "{what}: said twice");
        assert_eq!(tried.history, part.history, "{what}: the history");
        assert_eq!(standing(&tried), standing(part), "{what}: the part");
    }
}

/// Each gesture is made on the part as it stands, held, and changes it, and the
/// hold stays.
fn assert_free(part: &PartDocument, gestures: Vec<Gesture>) {
    for (what, does) in gestures {
        let mut tried = part.clone();

        does(&mut tried);

        assert_eq!(tried.take_held_off(), None, "{what} was refused");
        assert!(
            !tried.is_unchanged_since(part),
            "{what} was not refused, and changed nothing",
        );
        assert_eq!(
            tried.held_by(A_MODEL),
            part.held_by(A_MODEL),
            "{what}: the hold"
        );
    }
}

fn change(what: &str, change: VariableChange) -> Gesture<'_> {
    gesture(what, move |part| {
        let _ = part.change_variable(change.clone());
    })
}

#[test]
fn what_touches_a_held_extrusion_its_sketch_or_its_variables_is_refused_whole() {
    let bracket = a_bracket();
    let mut part = held(&bracket.part, bracket.block);
    part.release(A_MODEL);
    done(&mut part, a_line(3));
    part.undo();
    let part = held(&part, bracket.block);
    assert!(
        part.history.can_redo(),
        "the fixture wants something to redo, which a refused gesture must leave",
    );

    let erased = Operation::EraseMany {
        sketch: 0,
        elements: Vec::new(),
        dimensions: vec![DimensionTarget::Length(SegmentId(0))],
        constraints: Vec::new(),
    };
    assert_refused(
        &part,
        Hold::Step(bracket.block),
        vec![
            applied("a line in its sketch", a_line(0)),
            applied("a dimension of its sketch erased", erased),
            applied(
                "a gesture whose last stroke is in its sketch",
                Operation::Gesture(vec![a_line(1), a_line(0)]),
            ),
            gesture("a line in its sketch, the part read to a step", |part| {
                part.insert_after(3, a_line(0));
            }),
            applied(
                "its depth",
                Operation::EditMatter {
                    raised_by: bracket.block,
                    to: Box::new(raised(&part, 0, 5.0, 12.0)),
                },
            ),
            change(
                "the variable its sketch is written from",
                set(WIDTH, "width", 25.0),
            ),
            change(
                "a variable that one is written from",
                set(BASE, "base", 5.0),
            ),
            change(
                "the name of a variable under it",
                VariableChange::Edited {
                    variable: WIDTH,
                    name: "breadth".to_string(),
                    formula: part.variables().read("base * 5").expect("it reads"),
                },
            ),
            change(
                "a variable under it erased",
                VariableChange::Erased { variable: BASE },
            ),
            applied(
                "a variable under it, as an operation",
                Operation::Variable(set(BASE, "base", 5.0)),
            ),
        ],
    );

    let mut asked = part.clone();
    assert_eq!(
        asked.change_variable(set(BASE, "base", 5.0)),
        Err(Refused::Held(HeldOff {
            by: A_MODEL,
            hold: Hold::Step(bracket.block),
        })),
        "the variables' panel is told as well",
    );
}

#[test]
fn what_touches_nothing_held_goes_through() {
    let bracket = a_bracket();
    let part = held(&bracket.part, bracket.block);

    assert_free(
        &part,
        vec![
            applied("a line in another sketch", a_line(1)),
            applied(
                "the depth of another extrusion",
                Operation::EditMatter {
                    raised_by: bracket.post,
                    to: Box::new(raised(&part, 1, 45.0, 8.0)),
                },
            ),
            applied("a new sketch at the end", on(WorkPlane::XZ)),
            applied(
                "the held extrusion's sketch raised again, at the end",
                raised(&part, 0, 5.0, 3.0),
            ),
            gesture("a sketch put in before what is held", |part| {
                part.insert_after(0, on(WorkPlane::XZ));
            }),
            gesture("a sketch put in after what is held", |part| {
                part.insert_after(1, on(WorkPlane::XZ));
            }),
            change("a variable nothing held uses", set(SPARE, "spare", 7.0)),
            change("a variable added", added(&part, "more", "base + 1")),
            change(
                "a variable nothing uses erased",
                VariableChange::Erased { variable: SPARE },
            ),
        ],
    );
}

#[test]
fn what_touches_a_held_sketch_or_the_section_under_it_is_refused_whole() {
    let bracket = a_bracket();
    let mut part = bracket.part.clone();
    part.open_section_by_hand(0);
    let part = held(&part, bracket.on_the_cut);
    assert_eq!(
        standing(&part).eyes,
        [Some(true), None],
        "the fixture wants the eye of the section under the held sketch opened by hand",
    );

    assert_refused(
        &part,
        Hold::Step(bracket.on_the_cut),
        vec![
            applied("a line in it", a_line(2)),
            applied(
                "its section moved",
                Operation::EditSection {
                    section: 0,
                    to: a_section(WorkPlane::XZ, -7.0),
                },
            ),
            applied(
                "its section deleted",
                Operation::DeleteSection { section: 0 },
            ),
            gesture("the eye of its section shut", |part| {
                part.set_section_choice(0, Some(false));
            }),
            gesture("the eye of its section left to the rule", |part| {
                part.set_section_choice(0, None);
            }),
            gesture(
                "the eye of the other section opened, which gives this one back to the rule",
                |part| part.open_section_by_hand(1),
            ),
        ],
    );

    let shut = held(&bracket.part, bracket.on_the_cut);
    assert_refused(
        &shut,
        Hold::Step(bracket.on_the_cut),
        vec![gesture("the eye of its section opened", |part| {
            part.open_section_by_hand(0);
        })],
    );
}

#[test]
fn the_other_section_and_its_eye_are_free() {
    let bracket = a_bracket();
    let part = held(&bracket.part, bracket.on_the_cut);

    assert_free(
        &part,
        vec![
            applied(
                "the other section moved",
                Operation::EditSection {
                    section: 1,
                    to: a_section(WorkPlane::YZ, 7.0),
                },
            ),
            applied(
                "the other section deleted",
                Operation::DeleteSection { section: 1 },
            ),
            gesture("the eye of the other section shut", |part| {
                part.set_section_choice(1, Some(false));
            }),
            gesture("the eye of the other section opened", |part| {
                part.open_section_by_hand(1);
            }),
            applied("a line in the block's sketch", a_line(0)),
            change("a variable under the block", set(BASE, "base", 5.0)),
        ],
    );
}

#[test]
fn matter_is_not_put_in_under_a_held_blend_and_goes_in_after_it() {
    let bracket = a_bracket();
    let mut part = bracket.part.clone();
    let top = part
        .body()
        .ray_hit(DVec3::new(45.0, 5.0, 100.0), DVec3::NEG_Z)
        .expect("the post's top")
        .face as u32;
    let edge = part
        .body()
        .edge_names()
        .into_iter()
        .find(|name| name.between.iter().any(|side| side.contains(&top)))
        .expect("an edge of the post's top");
    let fillet = done(
        &mut part,
        Operation::Blend {
            edges: vec![edge],
            shape: BlendShape::Fillet,
            size: 1.0.into(),
        },
    );
    let part = held(&part, fillet);
    let higher = |sketch, at| raised(&part, sketch, at, 15.0);

    assert_refused(
        &part,
        Hold::Step(fillet),
        vec![
            gesture("an extrusion put in before it", |part| {
                part.insert_after(1, higher(0, 5.0));
            }),
            applied("a line in a sketch raised before it", a_line(1)),
            applied(
                "the depth of an extrusion before it",
                Operation::EditMatter {
                    raised_by: bracket.block,
                    to: Box::new(higher(0, 5.0)),
                },
            ),
            change("a variable under matter before it", set(BASE, "base", 5.0)),
        ],
    );
    assert_free(
        &part,
        vec![
            gesture("a sketch put in before it", |part| {
                part.insert_after(1, on(WorkPlane::XZ));
            }),
            applied("an extrusion at the end", higher(0, 5.0)),
            applied("a line in a sketch no matter is made from", a_line(3)),
        ],
    );
}

/// Two lines from the origin at 60°, and the angle between them given.
fn a_corner_in(part: &mut PartDocument, sketch: usize) -> DimensionTarget {
    let first = part.sketches()[sketch].segments().len();
    let (first, second) = (SegmentId(first), SegmentId(first + 1));
    for angle in [0.0, std::f64::consts::FRAC_PI_3] {
        done(
            part,
            Operation::AddSegment {
                sketch,
                start: PointRef::Existing(Sketch::ORIGIN),
                end: PointRef::New(DVec2::from_angle(angle) * 10.0),
                construction: false,
            },
        );
    }
    let target = DimensionTarget::corner(first, second);
    done(
        part,
        Operation::SetDimension {
            sketch,
            target,
            value: 60.0.into(),
            placement: None,
        },
    );
    target
}

#[test]
fn a_rule_takes_the_place_of_a_dimension_only_in_a_sketch_nobody_holds() {
    let bracket = a_bracket();
    let mut part = bracket.part.clone();
    let on_the_cut = a_corner_in(&mut part, 2);
    let aside = a_corner_in(&mut part, 3);
    let right_angle = || InPlace {
        rule: Constraint::Perpendicular {
            first: SegmentId(0),
            second: SegmentId(1),
        },
        erased: Vec::new(),
    };
    let part = held(&part, bracket.on_the_cut);

    assert_refused(
        &part,
        Hold::Step(bracket.on_the_cut),
        vec![gesture("a right angle in the held sketch", |part| {
            assert!(!part.lay_in_place_of(2, on_the_cut, right_angle()));
        })],
    );
    assert_free(
        &part,
        vec![gesture("a right angle in another sketch", |part| {
            assert!(part.lay_in_place_of(3, aside, right_angle()));
        })],
    );
}

#[test]
fn an_undo_further_down_is_free_and_one_that_touches_what_is_held_is_refused() {
    let bracket = a_bracket();
    let mut further_down = bracket.part.clone();
    done(&mut further_down, a_line(1));
    let further_down = held(&further_down, bracket.block);
    assert_free(
        &further_down,
        vec![gesture("a line of another sketch undone", |part| {
            assert!(part.undo());
        })],
    );

    let undone = || {
        gesture("the last thing done undone", |part| {
            assert!(!part.undo());
        })
    };
    for touching in [
        a_line(0),
        Operation::EditMatter {
            raised_by: bracket.block,
            to: Box::new(raised(&bracket.part, 0, 5.0, 12.0)),
        },
        Operation::Variable(set(BASE, "base", 5.0)),
    ] {
        let mut part = bracket.part.clone();
        done(&mut part, touching);
        let part = held(&part, bracket.block);
        assert_refused(&part, Hold::Step(bracket.block), vec![undone()]);
    }

    let mut last = bracket.part.clone();
    let opened = done(&mut last, on(WorkPlane::XZ));
    let last = held(&last, opened);
    assert_refused(&last, Hold::Step(opened), vec![undone()]);

    let mut spare = bracket.part.clone();
    done(&mut spare, Operation::Variable(set(SPARE, "spare", 7.0)));
    assert_free(
        &held(&spare, bracket.block),
        vec![gesture("a variable nothing held uses undone", |part| {
            assert!(part.undo());
        })],
    );
}

#[test]
fn a_redo_further_down_is_free_and_one_that_touches_what_is_held_is_refused() {
    let bracket = a_bracket();
    let undone = |operation: Operation| {
        let mut part = bracket.part.clone();
        done(&mut part, operation);
        part.undo();
        held(&part, bracket.block)
    };

    for touching in [a_line(0), Operation::Variable(set(BASE, "base", 5.0))] {
        assert_refused(
            &undone(touching),
            Hold::Step(bracket.block),
            vec![gesture("what was undone redone", |part| {
                assert!(!part.redo());
            })],
        );
    }
    for further_down in [a_line(1), on(WorkPlane::XZ)] {
        assert_free(
            &undone(further_down),
            vec![gesture("what was undone redone", |part| {
                assert!(part.redo());
            })],
        );
    }
}

#[test]
fn going_back_past_what_is_held_is_refused_whole() {
    let bracket = a_bracket();
    let mut part = bracket.part.clone();
    done(&mut part, a_line(0));
    done(&mut part, a_line(1));
    done(&mut part, a_line(3));
    let whole = part.history.applied();
    let part = held(&part, bracket.block);

    assert_free(
        &part,
        vec![gesture("back over the last two lines", move |part| {
            part.rewind_to(whole - 2);
        })],
    );
    assert_refused(
        &part,
        Hold::Step(bracket.block),
        vec![
            gesture("back over the line of the held sketch too", move |part| {
                part.rewind_to(whole - 3);
            }),
            gesture("back to the start", |part| part.rewind_to(0)),
        ],
    );

    let mut back = part.clone();
    back.release(A_MODEL);
    back.rewind_to(whole - 3);
    let back = held(&back, bracket.block);
    assert_refused(
        &back,
        Hold::Step(bracket.block),
        vec![gesture(
            "forward again, over the line of the held sketch",
            move |part| part.rewind_to(whole),
        )],
    );
}

#[test]
fn the_history_is_not_compacted_while_a_step_is_held() {
    let bracket = a_bracket();
    let part = held(&bracket.part, bracket.on_the_cut);

    assert_refused(
        &part,
        Hold::Step(bracket.on_the_cut),
        vec![gesture("compacting", PartDocument::compact_history)],
    );
}

#[test]
fn the_whole_part_held_nothing_is_changed() {
    let mut part = a_bracket().part;
    done(&mut part, a_line(1));
    done(&mut part, a_line(1));
    part.undo();
    part.hold(A_MODEL, Hold::WholePart)
        .expect("nobody holds it");

    assert_refused(
        &part,
        Hold::WholePart,
        vec![
            applied("a line", a_line(1)),
            applied("a new sketch at the end", on(WorkPlane::XZ)),
            gesture("a sketch put in", |part| {
                part.insert_after(0, on(WorkPlane::XZ));
            }),
            gesture("an undo", |part| {
                assert!(!part.undo());
            }),
            gesture("a redo", |part| {
                assert!(!part.redo());
            }),
            gesture("going back", |part| part.rewind_to(3)),
            gesture("compacting", PartDocument::compact_history),
            change("a variable nothing uses", set(SPARE, "spare", 7.0)),
            change("a variable added", added(&part, "more", "1")),
            gesture("the eye of a section", |part| {
                part.set_section_choice(1, Some(false));
            }),
            gesture("the eye of a section opened", |part| {
                part.open_section_by_hand(1);
            }),
        ],
    );
}

#[test]
fn released_the_part_is_free_again() {
    let bracket = a_bracket();
    let mut part = held(&bracket.part, bracket.block);
    part.apply(a_line(0));
    assert_eq!(
        part.history, bracket.part.history,
        "the fixture wants a line in the held sketch refused",
    );

    part.release(ANOTHER);
    assert_eq!(
        part.held_by(A_MODEL),
        Some(Hold::Step(bracket.block)),
        "released by one that holds nothing",
    );
    part.release(A_MODEL);
    part.take_held_off();

    assert_eq!(part.held_by(A_MODEL), None);
    for step in [bracket.block, bracket.post] {
        assert_eq!(part.who_holds(step), None);
    }
    done(&mut part, a_line(0));
    assert_eq!(part.take_held_off(), None);
}

#[test]
fn a_step_that_is_not_there_is_not_held() {
    let bracket = a_bracket();
    let mut part = bracket.part.clone();
    let a_stroke = done(&mut part, a_line(1));
    let opened = done(&mut part, on(WorkPlane::XZ));
    part.undo();
    part.hold(A_MODEL, Hold::Step(bracket.post))
        .expect("the step is there");

    for (what, number) in [
        ("a sketch undone", opened),
        ("a line, which opens no step", a_stroke),
        ("a number never given", opened + 40),
    ] {
        assert_eq!(
            part.hold(A_MODEL, Hold::Step(number)),
            Err(NotHeld::Gone),
            "{what}"
        );
    }
    assert_eq!(
        part.held_by(A_MODEL),
        Some(Hold::Step(bracket.post)),
        "the hold there was"
    );
}

#[test]
fn a_model_works_freely_in_its_own_copy() {
    let bracket = a_bracket();
    let part = held(&bracket.part, bracket.block);

    assert_eq!(
        part.clone().held_by(A_MODEL),
        Some(Hold::Step(bracket.block)),
        "a plain copy keeps the hold",
    );
    let mut copy = part.copy_to_work_on();
    assert_eq!(copy.held_by(A_MODEL), None);
    assert!(copy.is_unchanged_since(&part));
    assert_eq!(copy.version(), part.version());
    done(&mut copy, a_line(0));
    assert_eq!(copy.take_held_off(), None);
}

#[test]
fn a_hold_lands_with_the_model_s_work_and_ends_with_its_step() {
    let bracket = a_bracket();
    let mut part = bracket.part.clone();
    let opened = done(&mut part, on(WorkPlane::XZ));
    let part = held(&part, opened);

    let mut drawn = part.copy_to_work_on();
    done(&mut drawn, a_line(4));
    drawn.take_holds_of(&part);
    assert_eq!(drawn.held_by(A_MODEL), Some(Hold::Step(opened)));
    assert_refused(
        &drawn,
        Hold::Step(opened),
        vec![applied(
            "a line by hand in the sketch that landed",
            a_line(4),
        )],
    );

    let mut undone = part.copy_to_work_on();
    undone.undo();
    undone.take_holds_of(&part);
    assert_eq!(
        undone.held_by(A_MODEL),
        None,
        "the model undid the step it held"
    );
    assert!(undone.redo(), "the hold on a step gone stands in the way");
}

#[test]
fn two_models_do_not_hold_the_same_steps() {
    let bracket = a_bracket();
    let sketch_0 = bracket.part.history.number_at(3).expect("sketch 0");
    let mut part = held(&bracket.part, bracket.block);

    for (what, asked) in [
        ("the step held", Hold::Step(bracket.block)),
        ("the sketch it rests on", Hold::Step(sketch_0)),
        ("the whole part", Hold::WholePart),
    ] {
        assert_eq!(
            part.hold(ANOTHER, asked),
            Err(NotHeld::HeldByAnother(A_MODEL)),
            "{what}",
        );
    }
    assert_eq!(part.held_by(ANOTHER), None);

    part.hold(ANOTHER, Hold::Step(bracket.on_the_cut))
        .expect("nothing in common");
    let by = |by, step| {
        Some(HeldOff {
            by,
            hold: Hold::Step(step),
        })
    };
    for (step, whose) in [
        (sketch_0, by(A_MODEL, bracket.block)),
        (bracket.block, by(A_MODEL, bracket.block)),
        (bracket.section, by(ANOTHER, bracket.on_the_cut)),
        (bracket.on_the_cut, by(ANOTHER, bracket.on_the_cut)),
        (bracket.beside, None),
        (bracket.post, None),
    ] {
        assert_eq!(part.who_holds(step), whose, "who holds {step}");
    }

    part.hold(A_MODEL, Hold::Step(bracket.post))
        .expect("nobody holds the post");
    assert_eq!(
        (part.who_holds(sketch_0), part.who_holds(bracket.beside)),
        (None, by(A_MODEL, bracket.post)),
        "one hold a model: the block is let go once the post is held",
    );
    part.hold(ANOTHER, Hold::Step(sketch_0))
        .expect("nobody holds sketch 0 any more");
    assert_eq!(
        part.hold(A_MODEL, Hold::Step(bracket.block)),
        Err(NotHeld::HeldByAnother(ANOTHER)),
        "a step that rests on one held",
    );
}

/// The one file these tests write, never on a disk.
#[derive(Default)]
struct OneFile(RefCell<Vec<u8>>);

impl Files for OneFile {
    fn read(&self, _: &Path) -> Result<Vec<u8>, FileError> {
        Ok(self.0.borrow().clone())
    }

    fn write(&self, _: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.0.replace(bytes.to_vec());
        Ok(())
    }

    fn exists(&self, _: &Path) -> bool {
        !self.0.borrow().is_empty()
    }
}

/// The part put away, and every entry of its file.
fn put_away(part: &PartDocument) -> (OneFile, Vec<(String, Vec<u8>)>) {
    let files = OneFile::default();
    part.put_away(&files, Path::new("/Bracket.lpart"), long_ago())
        .expect("the part is put away");
    let bytes = files.0.borrow().clone();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a part is a zip");
    let entries = (0..archive.len())
        .map(|rank| {
            let mut entry = archive.by_index(rank).expect("an entry");
            let mut held = Vec::new();
            entry.read_to_end(&mut held).expect("it reads");
            (entry.name().expect("a name").to_string(), held)
        })
        .collect();
    (files, entries)
}

#[test]
fn a_hold_is_in_no_file_no_comparison_and_no_version() {
    let bracket = a_bracket();
    let free = &bracket.part;
    for hold in [Hold::Step(bracket.block), Hold::WholePart] {
        let mut part = free.clone();
        part.hold(A_MODEL, hold).expect("nobody holds it");
        assert_eq!(part.held_by(A_MODEL), Some(hold));

        assert_eq!(part.version(), free.version(), "{hold:?} taken");
        assert_eq!(part.history, free.history, "{hold:?}");
        assert!(
            part.is_unchanged_since(free) && free.is_unchanged_since(&part),
            "{hold:?} reads as a change of the part",
        );
        assert_eq!(part.since(free), free.since(free), "{hold:?}");

        let (files, entries) = put_away(&part);
        assert_eq!(entries, put_away(free).1, "{hold:?} is in the file");
        let mut opened =
            PartDocument::load(&files, Path::new("/Bracket.lpart")).expect("the part opens");
        assert_eq!(opened.held_by(A_MODEL), None, "{hold:?} reopened");
        done(&mut opened, a_line(0));

        part.release(A_MODEL);
        assert_eq!(part.version(), free.version(), "{hold:?} released");
    }
}
