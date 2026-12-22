//! A STEP file holding several solids, read into one body each: in file
//! order, each in the units of the representation holding it, and declined as
//! a whole rather than half read — by the reason of a solid the reader does
//! not take, or because the file moves one of them by a transformation, which
//! nothing reads yet (#1215).
//!
//! Closes #1216 — the reader's half of "A STEP of two solids opens as two
//! reference bodies". The part's half is transcribed in
//! `crates/part/tests/a_step_file_opens_as_a_reference_part.rs`.
//! - A STEP of two solids opens as two reference bodies — the reader gives one
//!   body for each manifold solid, with or without voids, in the order the
//!   file numbers them, each the body its solid reads as alone —
//!   `each_solid_of_a_file_is_read_as_a_body_of_its_own_in_the_order_the_file_numbers_them`
//! - each body is read in the units of the representation holding its solid,
//!   not the first's —
//!   `each_solid_is_read_in_the_units_of_the_representation_holding_it`;
//!   and in its uncertainty —
//!   `each_solid_is_held_to_the_uncertainty_of_the_representation_holding_it`
//! - one solid the reader declines declines the whole file, with that solid's
//!   reason —
//!   `one_solid_the_reader_declines_declines_the_whole_file_with_its_reason`
//! - out of scope, placing bodies by a transformation (#1215): rather than
//!   drawn on top of each other, the solids of a file that moves one are
//!   declined, by how many the file holds —
//!   `a_file_of_several_solids_that_moves_one_by_a_transformation_is_declined`,
//!   `a_file_of_several_solids_that_maps_one_elsewhere_is_declined`;
//!   found in review: and one that places its components by a Cartesian
//!   operator rather than by an item-defined transformation, whatever the
//!   operator says —
//!   `a_file_of_several_solids_placed_by_a_cartesian_operator_is_declined`;
//!   a transformation that moves nothing declines nothing —
//!   `solids_placed_by_transformations_that_move_nothing_are_read`,
//!   `solids_mapped_onto_their_own_origins_are_read`
//! - what must not break: a file of one solid opens as before, whatever
//!   transformations it holds —
//!   `a_file_of_one_solid_is_read_as_before_whatever_transformations_it_holds`
//!
//! Closes #1215.
//! - A STEP whose solid is placed by an `ITEM_DEFINED_TRANSFORMATION` opens
//!   where the file places it: translation and rotation, one solid or several,
//!   no product structure needed (a
//!   `REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION` between two shape
//!   representations) —
//!   `a_solid_placed_by_an_item_defined_transformation_opens_where_the_file_places_it`,
//!   and each frame of the transformation read in the units of the
//!   representation holding it —
//!   `each_frame_of_a_placement_is_read_in_the_units_of_the_representation_holding_it`
//! - A part placed by an assembly's `REPRESENTATION_RELATIONSHIP` opens where
//!   the file places it (`NEXT_ASSEMBLY_USAGE_OCCURRENCE` and
//!   `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION`); every solid of a multi-solid
//!   file is placed, a solid instanced several times shows once per instance,
//!   nested and reused sub-assemblies compose —
//!   `an_assembly_places_every_solid_once_for_each_of_its_instances`
//! - A placement form the reader cannot read is declined
//!   (`Unread::PlacedSolids`), never drawn at a wrong place; this holds for a
//!   one-solid file too —
//!   `a_placement_in_a_form_the_reader_cannot_read_is_declined`
//! - What must not break: fixtures in their own frame read as before; other
//!   declined cases keep their names; STEP export and its round trip — no test:
//!   the tests already reading and writing STEP hold it, unchanged

use std::f64::consts::PI;

use glam::{DAffine3, DMat3, DVec3};
use larissa_solid::Body;
use larissa_solid::brep::Scale;
use larissa_solid::step::{self, Unread};

/// A box of 52.4 by 31.7 by 12.3 mm with a hole of radius 4.35 through it.
const BOX_WITH_A_HOLE: &str =
    include_str!("fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it.step");

const BOX_WITH_A_HOLE_IN_INCHES: &str = include_str!(
    "fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_inches.step"
);

const BOX_WITH_A_HOLE_IN_METRES: &str = include_str!(
    "fixtures/a_box_with_a_hole_written_the_way_open_cascade_writes_it_in_metres.step"
);

/// A `BREP_WITH_VOIDS`.
const BOX_WITH_A_SPHERICAL_VOID: &str =
    include_str!("fixtures/a_box_with_a_spherical_void_exported_by_freecad.step");

/// A shaft of radius 10 cut at a slant, its ellipse edge numbered #21, running
/// from and back to the point #23.
const SHAFT_CUT_AT_A_SLANT: &str =
    include_str!("fixtures/a_shaft_cut_at_a_slant_exported_by_freecad.step");

const BOX_WITH_A_FACE_ON_A_B_SPLINE: &str =
    include_str!("fixtures/a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step");

/// How far past the numbers of one file those of the next are set, when two
/// are written as one.
const APART: usize = 100_000;

/// The data section of a file, every instance number raised by `by`.
fn renumbered(text: &str, by: usize) -> String {
    let (_, data) = text.split_once("DATA;").expect("a data section");
    let (data, _) = data.rsplit_once("ENDSEC;").expect("it closes");
    let mut written = String::new();
    let mut quoted = false;
    let mut rest = data.chars().peekable();
    while let Some(character) = rest.next() {
        written.push(character);
        quoted ^= character == '\'';
        if character != '#' || quoted {
            continue;
        }
        let mut digits = String::new();
        while let Some(digit) = rest.next_if(char::is_ascii_digit) {
            digits.push(digit);
        }
        let number: usize = digits.parse().expect("an instance number");
        written.push_str(&(number + by).to_string());
    }
    written
}

/// `text`, with `data` added before its data section closes.
fn with(text: &str, data: &str) -> String {
    let (before, after) = text.rsplit_once("ENDSEC;").expect("the data closes");
    format!("{before}{data}ENDSEC;{after}")
}

/// One file holding the solids of each of `files`, each in its own
/// representation: the first's numbers as written, the next's past them.
fn together(files: &[&str]) -> String {
    let (first, others) = files.split_first().expect("a file");
    (others.iter().enumerate()).fold((*first).to_owned(), |text, (rank, other)| {
        with(&text, &renumbered(other, (rank + 1) * APART))
    })
}

fn bodies(text: &str, of: &str) -> Vec<Body> {
    step::read(text, 1.0).unwrap_or_else(|unread| panic!("{of} is not read: {unread:?}"))
}

fn alone(text: &str) -> Body {
    let mut read = bodies(text, "a file of one solid");
    assert_eq!(read.len(), 1, "a file of one solid is read as several");
    read.remove(0)
}

fn faces(body: &Body) -> usize {
    let numbered = (0..body.faces_end())
        .filter(|&face| body.has_face(face))
        .count();
    numbered + body.pieces().len()
}

/// The furthest the kernel lets a surface move at the body's reach.
fn tolerance(body: &Body) -> f64 {
    let (low, high) = body.bounds().expect("the body holds matter");
    Scale::HAIR * Scale::of(low.abs().max(high.abs()).max_element()).eps()
}

/// Whether `read` is the body `expected` is: exact, of its faces, its volume
/// and its box.
fn is_the_body(read: &Body, expected: &Body) -> bool {
    let within = tolerance(expected);
    let (Some((low, high)), Some((expected_low, expected_high))) =
        (read.bounds(), expected.bounds())
    else {
        return false;
    };
    read.is_exact()
        && faces(read) == faces(expected)
        && (read.volume() - expected.volume()).abs() <= 1e-9 * expected.volume()
        && (low - expected_low).abs().max_element() <= within
        && (high - expected_high).abs().max_element() <= within
}

fn told(body: &Body) -> String {
    format!(
        "{} faces, {} mm³, {:?}",
        faces(body),
        body.volume(),
        body.bounds()
    )
}

#[test]
fn each_solid_of_a_file_is_read_as_a_body_of_its_own_in_the_order_the_file_numbers_them() {
    let holed = alone(BOX_WITH_A_HOLE);
    let voided = alone(BOX_WITH_A_SPHERICAL_VOID);
    assert!(
        !is_the_body(&holed, &voided),
        "the two fixtures are no longer told apart"
    );

    for (order, files, expected) in [
        (
            "the hole first",
            [BOX_WITH_A_HOLE, BOX_WITH_A_SPHERICAL_VOID],
            [&holed, &voided],
        ),
        (
            "the void first",
            [BOX_WITH_A_SPHERICAL_VOID, BOX_WITH_A_HOLE],
            [&voided, &holed],
        ),
    ] {
        let read = bodies(&together(&files), order);

        assert_eq!(read.len(), 2, "{order}: a file of two solids");
        for (rank, (body, expected)) in read.iter().zip(expected).enumerate() {
            assert!(
                is_the_body(body, expected),
                "{order}: body {rank} is {}, its solid reads alone as {}",
                told(body),
                told(expected)
            );
        }
    }
}

#[test]
fn each_solid_is_read_in_the_units_of_the_representation_holding_it() {
    let volume = (52.4 * 31.7 - PI * 4.35 * 4.35) * 12.3;
    let size = DVec3::new(52.4, 31.7, 12.3);

    let text = together(&[
        BOX_WITH_A_HOLE_IN_INCHES,
        BOX_WITH_A_HOLE,
        BOX_WITH_A_HOLE_IN_METRES,
    ]);
    let read = bodies(&text, "the box in inches, millimetres and metres");

    assert_eq!(read.len(), 3, "a file of three solids");
    for (unit, body) in ["inches", "millimetres", "metres"].into_iter().zip(&read) {
        let (low, high) = body.bounds().expect("the box holds matter");
        assert!(
            (body.volume() - volume).abs() <= 1e-6 * volume
                && (high - low - size).abs().max_element() <= 1e-6,
            "the box written in {unit} is read as {}, not {volume} mm³ spanning {size}",
            told(body)
        );
    }
}

/// The shaft cut at a slant, the end of its ellipse edge five thousandths of a
/// millimetre off the slanted plane, declaring `uncertainty`.
fn the_shaft_off_its_cut_declaring(uncertainty: &str) -> String {
    let moved = SHAFT_CUT_AT_A_SLANT.replace("-2.449293598295E-15,25.));", "0.,25.005));");
    assert_ne!(moved, SHAFT_CUT_AT_A_SLANT, "the ellipse's end has moved");
    let declaring = moved.replace("LENGTH_MEASURE(1.E-07)", uncertainty);
    assert_ne!(declaring, moved, "the fixture declares its uncertainty");
    declaring
}

#[test]
fn each_solid_is_held_to_the_uncertainty_of_the_representation_holding_it() {
    let tight = the_shaft_off_its_cut_declaring("LENGTH_MEASURE(1.0E-07)");
    let loose = the_shaft_off_its_cut_declaring("LENGTH_MEASURE(1.E-3)");
    assert_eq!(
        step::read(&tight, 1.0).err(),
        Some(Unread::EdgeOffItsFaces { edge: 21 }),
        "declaring a tenth of a nanometre, the moved end is no longer declined"
    );
    let loose_box = BOX_WITH_A_HOLE.replace("LENGTH_MEASURE(1.E-07)", "LENGTH_MEASURE(1.E-3)");
    assert_ne!(
        loose_box, BOX_WITH_A_HOLE,
        "the box declares its uncertainty"
    );

    let read = step::read(&together(&[BOX_WITH_A_HOLE, &loose]), 1.0);
    assert_eq!(
        read.as_ref().map(Vec::len),
        Ok(2),
        "a shaft five thousandths off, declaring a thousandth, after a box declaring a tenth \
         of a nanometre"
    );

    let declined = step::read(&together(&[&loose_box, &tight]), 1.0).err();
    assert_eq!(
        declined,
        Some(Unread::EdgeOffItsFaces { edge: APART + 21 }),
        "a shaft five thousandths off, declaring a tenth of a nanometre, after a box declaring \
         a thousandth"
    );
}

#[test]
fn one_solid_the_reader_declines_declines_the_whole_file_with_its_reason() {
    let Some(Unread::UnheldSurface {
        face,
        name,
        keyword,
    }) = step::read(BOX_WITH_A_FACE_ON_A_B_SPLINE, 1.0).err()
    else {
        panic!("the box on a B-spline is no longer declined at its face");
    };

    let declined = step::read(
        &together(&[BOX_WITH_A_HOLE, BOX_WITH_A_FACE_ON_A_B_SPLINE]),
        1.0,
    )
    .err();

    assert_eq!(
        declined,
        Some(Unread::UnheldSurface {
            face: APART + face,
            name,
            keyword,
        }),
        "a box the reader reads and one it declines"
    );
}

/// Where an `AXIS2_PLACEMENT_3D` stands: its origin, its axis and its
/// reference direction.
#[derive(Clone, Copy)]
struct Seat {
    origin: DVec3,
    axis: DVec3,
    reference: DVec3,
}

/// The frame of the file itself: what a component left where it was drawn is
/// placed onto.
const HOME: Seat = Seat {
    origin: DVec3::ZERO,
    axis: DVec3::Z,
    reference: DVec3::X,
};

/// Every way to stand a frame somewhere else than at home.
const ELSEWHERE: [(&str, Seat); 3] = [
    (
        "shifted",
        Seat {
            origin: DVec3::new(70.0, 0.0, 0.0),
            ..HOME
        },
    ),
    (
        "its axis turned",
        Seat {
            axis: DVec3::Y,
            ..HOME
        },
    ),
    (
        "turned about its axis",
        Seat {
            reference: DVec3::Y,
            ..HOME
        },
    ),
];

/// Instances added to a file, numbered past any a test writes.
struct Added {
    next: usize,
    data: String,
}

impl Added {
    fn new() -> Added {
        Added {
            next: 900_000,
            data: String::new(),
        }
    }

    fn add(&mut self, record: String) -> usize {
        self.next += 1;
        self.data += &format!("#{}={record};\n", self.next);
        self.next
    }

    fn point(&mut self, at: DVec3) -> usize {
        self.add(format!(
            "CARTESIAN_POINT('',({:?},{:?},{:?}))",
            at.x, at.y, at.z
        ))
    }

    fn direction(&mut self, name: &str, along: DVec3) -> usize {
        self.add(format!(
            "DIRECTION('{name}',({:?},{:?},{:?}))",
            along.x, along.y, along.z
        ))
    }

    fn seat(&mut self, seat: Seat) -> usize {
        let origin = self.point(seat.origin);
        let axis = self.direction("axis", seat.axis);
        let reference = self.direction("refdir", seat.reference);
        self.add(format!(
            "AXIS2_PLACEMENT_3D('',#{origin},#{axis},#{reference})"
        ))
    }
}

/// The number of each representation holding a solid, and of its context.
fn solid_representations(text: &str) -> Vec<(usize, usize)> {
    let number = |after_hash: &str| -> usize {
        let digits: String = (after_hash.chars())
            .take_while(char::is_ascii_digit)
            .collect();
        digits.parse().expect("an instance number")
    };
    (text.split(';'))
        .filter(|statement| statement.contains("ADVANCED_BREP_SHAPE_REPRESENTATION("))
        .map(|statement| {
            let (_, first) = statement.split_once('#').expect("its number");
            let (_, last) = statement.rsplit_once('#').expect("its context");
            (number(first), number(last))
        })
        .collect()
}

/// `text` as an assembly of a component to each of its representations, set
/// out as Fusion writes one: each component's frame transformed onto the seat
/// `seats` gives it in the assembly.
fn assembled(text: &str, seats: &[Seat]) -> String {
    components(text, seats, |added, own, target, _| {
        added.add(format!("ITEM_DEFINED_TRANSFORMATION($,$,#{own},#{target})"))
    })
}

/// The same assembly, each component placed by a Cartesian operator that
/// carries the seat itself, as the standard also lets one be.
fn operated(text: &str, seats: &[Seat]) -> String {
    components(text, seats, |added, _, _, seat| {
        let origin = added.point(seat.origin);
        let axis = added.direction("axis", seat.axis);
        let reference = added.direction("refdir", seat.reference);
        added.add(format!(
            "CARTESIAN_TRANSFORMATION_OPERATOR_3D('',#{reference},$,#{origin},1.,#{axis})"
        ))
    })
}

/// An assembly of a component to each representation of `text`, `place` adding
/// what takes a component's own frame to its seat and returning its number.
fn components(
    text: &str,
    seats: &[Seat],
    place: fn(&mut Added, usize, usize, Seat) -> usize,
) -> String {
    let representations = solid_representations(text);
    assert_eq!(representations.len(), seats.len(), "a seat to each solid");
    let mut added = Added::new();
    let targets: Vec<usize> = seats.iter().map(|&seat| added.seat(seat)).collect();
    let items: Vec<String> = targets.iter().map(|target| format!("#{target}")).collect();
    let assembly = added.add(format!(
        "SHAPE_REPRESENTATION('',({}),#{})",
        items.join(","),
        representations[0].1
    ));
    let root = added.add("PRODUCT_DEFINITION('assembly','',$,$)".into());
    let placed = representations
        .into_iter()
        .zip(targets.into_iter().zip(seats));
    for ((representation, context), (target, &seat)) in placed {
        let own = added.seat(HOME);
        let shape = added.add(format!("SHAPE_REPRESENTATION('',(#{own}),#{context})"));
        added.add(format!(
            "SHAPE_REPRESENTATION_RELATIONSHIP('SRR','None',#{shape},#{representation})"
        ));
        let transformation = place(&mut added, own, target, seat);
        let relationship = added.add(format!(
            "(REPRESENTATION_RELATIONSHIP($,$,#{shape},#{assembly})\
             REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{transformation})\
             SHAPE_REPRESENTATION_RELATIONSHIP())"
        ));
        let component = added.add("PRODUCT_DEFINITION('component','',$,$)".into());
        let usage = added.add(format!(
            "NEXT_ASSEMBLY_USAGE_OCCURRENCE('component:1','component:1','component:1',\
             #{root},#{component},'component:1')"
        ));
        let occurrence = added.add(format!("PRODUCT_DEFINITION_SHAPE($,$,#{usage})"));
        added.add(format!(
            "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{relationship},#{occurrence})"
        ));
    }
    with(text, &added.data)
}

/// `text` with each of its representations mapped into one more, from its own
/// frame onto the seat `seats` gives it.
fn mapped(text: &str, seats: &[Seat]) -> String {
    let representations = solid_representations(text);
    assert_eq!(representations.len(), seats.len(), "a seat to each solid");
    let mut added = Added::new();
    let context = representations[0].1;
    let items: Vec<String> = (representations.into_iter().zip(seats))
        .map(|((representation, _), &seat)| {
            let origin = added.seat(HOME);
            let map = added.add(format!("REPRESENTATION_MAP(#{origin},#{representation})"));
            let target = added.seat(seat);
            format!(
                "#{}",
                added.add(format!("MAPPED_ITEM('',#{map},#{target})"))
            )
        })
        .collect();
    added.add(format!(
        "SHAPE_REPRESENTATION('',({}),#{context})",
        items.join(",")
    ));
    with(text, &added.data)
}

fn two_boxes() -> String {
    together(&[BOX_WITH_A_HOLE, BOX_WITH_A_SPHERICAL_VOID])
}

/// That `text` is read as the two solids of `two_boxes`, where they stand.
fn reads_as_the_two_boxes(text: &str, written: &str) {
    let expected = [alone(BOX_WITH_A_HOLE), alone(BOX_WITH_A_SPHERICAL_VOID)];

    let read = bodies(text, written);

    assert_eq!(read.len(), 2, "{written}: a file of two solids");
    for (body, expected) in read.iter().zip(&expected) {
        assert!(
            is_the_body(body, expected),
            "{written}: read as {}, not {}",
            told(body),
            told(expected)
        );
    }
}

/// Asserts that the two boxes, with each of them in turn stood each way
/// elsewhere by `set_out`, are declined by how many solids the file holds.
fn declines_either_box_stood_elsewhere(set_out: fn(&str, &[Seat]) -> String) {
    let mut read_anyway = Vec::new();
    for (way, elsewhere) in ELSEWHERE {
        for (moved, seats) in [
            ("the first", [elsewhere, HOME]),
            ("the second", [HOME, elsewhere]),
        ] {
            let read = step::read(&set_out(&two_boxes(), &seats), 1.0);

            if read.as_ref().err() != Some(&Unread::PlacedSolids { count: 2 }) {
                read_anyway.push(format!(
                    "{moved} box {way}: {:?}",
                    read.as_ref().map(Vec::len)
                ));
            }
        }
    }

    assert!(
        read_anyway.is_empty(),
        "two solids, one stood elsewhere, are not declined as placed: {read_anyway:#?}"
    );
}

#[test]
fn a_file_of_several_solids_that_moves_one_by_a_transformation_is_declined() {
    declines_either_box_stood_elsewhere(assembled);
}

#[test]
fn a_file_of_several_solids_that_maps_one_elsewhere_is_declined() {
    declines_either_box_stood_elsewhere(mapped);
}

#[test]
fn a_file_of_several_solids_placed_by_a_cartesian_operator_is_declined() {
    declines_either_box_stood_elsewhere(operated);

    let read = step::read(&operated(&two_boxes(), &[HOME, HOME]), 1.0);

    assert_eq!(
        read.map(|bodies| bodies.len()),
        Err(Unread::PlacedSolids { count: 2 }),
        "two solids placed by operators that say to leave them where they are"
    );
}

#[test]
fn solids_placed_by_transformations_that_move_nothing_are_read() {
    reads_as_the_two_boxes(
        &assembled(&two_boxes(), &[HOME, HOME]),
        "an assembly of two components left where they were drawn",
    );
}

#[test]
fn solids_mapped_onto_their_own_origins_are_read() {
    reads_as_the_two_boxes(
        &mapped(&two_boxes(), &[HOME, HOME]),
        "two solids mapped onto where they were drawn",
    );
}

#[test]
fn a_file_of_one_solid_is_read_as_before_whatever_transformations_it_holds() {
    let expected = alone(BOX_WITH_A_HOLE);

    for (way, elsewhere) in ELSEWHERE {
        for (written, text) in [
            ("assembled", assembled(BOX_WITH_A_HOLE, &[elsewhere])),
            ("mapped", mapped(BOX_WITH_A_HOLE, &[elsewhere])),
            ("operated", operated(BOX_WITH_A_HOLE, &[elsewhere])),
        ] {
            let read = alone(&text);

            assert!(
                is_the_body(&read, &expected),
                "one solid {written}, {way}, is read as {}, not {}",
                told(&read),
                told(&expected)
            );
        }
    }
}

/// The frame `seat` sets, as the transformation from its own coordinates.
fn frame(seat: Seat) -> DAffine3 {
    let z = seat.axis.normalize();
    let x = (seat.reference - z * z.dot(seat.reference)).normalize();
    DAffine3::from_mat3_translation(DMat3::from_cols(x, z.cross(x), z), seat.origin)
}

/// `text` with the representation of its solid placed in one of millimetres,
/// the frame `child` of the first taken onto the frame `parent` of the second,
/// `child` written in units of `unit` millimetres as the solid's
/// representation is.
fn stood(text: &str, unit: f64, child: Seat, parent: Seat) -> String {
    let [(representation, _)] = solid_representations(text)[..] else {
        panic!("a file of one solid");
    };
    let mut added = Added::new();
    let own = added.seat(Seat {
        origin: child.origin / unit,
        ..child
    });
    let target = added.seat(parent);
    let length = added.add("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))".into());
    let angle = added.add("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))".into());
    let context = added.add(format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3)\
         GLOBAL_UNIT_ASSIGNED_CONTEXT((#{length},#{angle}))\
         REPRESENTATION_CONTEXT('',''))"
    ));
    let above = added.add(format!("SHAPE_REPRESENTATION('',(#{target}),#{context})"));
    let transformation = added.add(format!(
        "ITEM_DEFINED_TRANSFORMATION('','',#{own},#{target})"
    ));
    added.add(format!(
        "(REPRESENTATION_RELATIONSHIP('','',#{representation},#{above})\
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{transformation})\
         SHAPE_REPRESENTATION_RELATIONSHIP())"
    ));
    let held = "ADVANCED_BREP_SHAPE_REPRESENTATION('',(";
    let holding = text.replacen(held, &format!("{held}#{own},"), 1);
    assert_ne!(holding, text, "the representation holds the child frame");
    with(&holding, &added.data)
}

/// A frame of the solid's representation that is not its origin.
const HELD_BY: Seat = Seat {
    origin: DVec3::new(11.0, -7.0, 4.0),
    axis: DVec3::Y,
    reference: DVec3::Z,
};

/// Where that frame is taken: moved, and turned by no multiple of a right
/// angle.
const TAKEN_TO: Seat = Seat {
    origin: DVec3::new(120.0, 40.0, -25.0),
    axis: DVec3::new(1.0, 1.0, 1.0),
    reference: DVec3::X,
};

/// Asserts that `read` is `drawn`, taken from `HELD_BY` onto `TAKEN_TO`: its
/// volume, its box, and what a ray aimed at it meets.
fn stands_placed(read: &Body, drawn: &Body) {
    let placement = frame(TAKEN_TO) * frame(HELD_BY).inverse();
    let (low, high) = drawn.bounds().expect("the box holds matter");
    let corners: Vec<DVec3> = (0..8)
        .map(|corner| {
            let pick = |bit: usize, low: f64, high: f64| {
                if corner & bit == 0 { low } else { high }
            };
            placement.transform_point3(DVec3::new(
                pick(1, low.x, high.x),
                pick(2, low.y, high.y),
                pick(4, low.z, high.z),
            ))
        })
        .collect();
    let expected_low = corners.iter().copied().reduce(DVec3::min).unwrap();
    let expected_high = corners.iter().copied().reduce(DVec3::max).unwrap();
    let (read_low, read_high) = read.bounds().expect("the placed box holds matter");
    assert!(
        (read_low - expected_low).abs().max_element() <= 1e-6
            && (read_high - expected_high).abs().max_element() <= 1e-6,
        "the box stands from {read_low} to {read_high}, the file places it from \
         {expected_low} to {expected_high}"
    );
    assert!(read.is_exact());
    assert_eq!(faces(read), faces(drawn));
    assert!(
        (read.volume() - drawn.volume()).abs() <= 1e-9 * drawn.volume(),
        "the placed box holds {} mm³, not {}",
        read.volume(),
        drawn.volume()
    );

    for (aim, from, along) in [
        ("the top", DVec3::new(40.0, 25.0, 40.0), DVec3::NEG_Z),
        ("the bottom", DVec3::new(40.0, 25.0, -30.0), DVec3::Z),
        ("the left", DVec3::new(-20.0, 25.0, 6.0), DVec3::X),
        ("the right", DVec3::new(80.0, 25.0, 6.0), DVec3::NEG_X),
        ("the front", DVec3::new(40.0, -20.0, 6.0), DVec3::Y),
        ("the back", DVec3::new(40.0, 60.0, 6.0), DVec3::NEG_Y),
        ("down the hole", DVec3::new(17.9, 13.3, 40.0), DVec3::NEG_Z),
    ] {
        let expected = drawn.ray_hit(from, along);
        assert_eq!(expected.is_none(), aim == "down the hole", "{aim}");

        let met = read.ray_hit(
            placement.transform_point3(from),
            placement.transform_vector3(along),
        );

        match (met, expected) {
            (None, None) => {}
            (Some(met), Some(expected)) => assert!(
                met.face == expected.face
                    && (met.distance - expected.distance).abs() <= 1e-6
                    && met
                        .normal
                        .abs_diff_eq(placement.transform_vector3(expected.normal), 1e-9),
                "{aim}: the placed box is met as {met:?}, the box as drawn as {expected:?}"
            ),
            _ => panic!("{aim}: the placed box is met as {met:?}, not as {expected:?}"),
        }
    }
}

#[test]
fn a_solid_placed_by_an_item_defined_transformation_opens_where_the_file_places_it() {
    let read = alone(&stood(BOX_WITH_A_HOLE, 1.0, HELD_BY, TAKEN_TO));

    stands_placed(&read, &alone(BOX_WITH_A_HOLE));
}

#[test]
fn each_frame_of_a_placement_is_read_in_the_units_of_the_representation_holding_it() {
    let read = alone(&stood(BOX_WITH_A_HOLE_IN_INCHES, 25.4, HELD_BY, TAKEN_TO));

    stands_placed(&read, &alone(BOX_WITH_A_HOLE_IN_INCHES));
}
