//! A STEP file holding several solids, read into one body to each instance of
//! each: solids in file order, each in the units of the representation holding
//! it and where the file places it, and declined as a whole rather than half
//! read — by the reason of a solid the reader does not take, or because the
//! file places one in a way not read.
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
//! - rather than drawn on top of each other, the solids of a file that places
//!   one in a way not read are declined —
//!   `a_file_of_several_solids_that_maps_one_elsewhere_is_declined`;
//!   found in review: and one that places its components by a Cartesian
//!   operator rather than by an item-defined transformation, whatever the
//!   operator says —
//!   `a_file_of_several_solids_placed_by_a_cartesian_operator_is_declined`;
//!   a transformation that moves nothing declines nothing —
//!   `solids_placed_by_transformations_that_move_nothing_are_read`,
//!   `solids_mapped_onto_their_own_origins_are_read`
//! - what must not break: a file of one solid whose transformations move
//!   nothing opens as before —
//!   `a_file_of_one_solid_whose_placements_move_nothing_is_read_as_before`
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
//!   `each_frame_of_a_placement_is_read_in_the_units_of_the_representation_holding_it`;
//!   found in review: and a placed solid still opens, two of its round faces a
//!   hair off one axis included —
//!   `a_placed_solid_opens_though_two_of_its_round_faces_stand_a_hair_off_one_axis`
//! - A part placed by an assembly's `REPRESENTATION_RELATIONSHIP` opens where
//!   the file places it (`NEXT_ASSEMBLY_USAGE_OCCURRENCE` and
//!   `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION`); every solid of a multi-solid
//!   file is placed, a solid instanced several times shows once per instance,
//!   nested and reused sub-assemblies compose —
//!   `an_assembly_places_every_solid_once_for_each_of_its_instances`,
//!   `a_sub_assembly_used_twice_composes_the_placements_along_each_path`,
//!   `a_solid_an_assembly_moves_is_read_where_it_is_placed`; the product
//!   structure says which of two representations is placed in the other —
//!   `the_product_structure_says_which_way_a_relationship_is_written`
//! - A placement form the reader cannot read is declined
//!   (`Unread::PlacedSolids`), never drawn at a wrong place; this holds for a
//!   one-solid file too —
//!   `a_placement_in_a_form_the_reader_cannot_read_is_declined`; and what
//!   places nothing that holds a solid declines nothing —
//!   `what_places_nothing_that_holds_a_solid_declines_nothing`; found in
//!   review: a mapped item is held to its frames as written, whatever places
//!   the solid read last —
//!   `a_mapped_item_that_turns_is_declined_though_the_solid_read_last_is_turned_back`,
//!   `a_mapped_item_in_place_with_directions_left_unset_declines_nothing_beside_a_turned_solid`,
//!   each frame of it in the units of its own representation —
//!   `a_mapped_item_standing_in_place_across_two_units_declines_nothing`,
//!   and a map of a kind the reader does not know declines on a solid's way up
//!   only —
//!   `a_map_of_an_unknown_kind_of_a_solid_s_representation_is_declined`
//! - An `AXIS2_PLACEMENT_3D` at the solid's level is honoured as well as the
//!   ones the reader already reads for surfaces and curves —
//!   `a_solid_placed_by_an_item_defined_transformation_opens_where_the_file_places_it`,
//!   which places the box from a frame its representation holds
//! - The issue asks for these "with a fixture for an
//!   `ITEM_DEFINED_TRANSFORMATION` and one for an assembly's
//!   `REPRESENTATION_RELATIONSHIP`"; both are written by test code —
//!   `a_solid_placed_by_an_item_defined_transformation_opens_where_the_file_places_it`,
//!   `an_assembly_places_every_solid_once_for_each_of_its_instances`
//! - What must not break: fixtures in their own frame read as before, volume
//!   for volume; other declined cases keep their names; STEP export and its
//!   round trip — no test: the tests already reading and writing STEP hold it,
//!   unchanged

mod step_reader;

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
        let number = self.reserve();
        self.write(number, record);
        number
    }

    /// A number for an instance written later.
    fn reserve(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    fn write(&mut self, number: usize, record: String) {
        self.data += &format!("#{number}={record};\n");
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
/// elsewhere by `set_out`, are declined as placed.
fn declines_either_box_stood_elsewhere(set_out: fn(&str, &[Seat]) -> String) {
    let mut read_anyway = Vec::new();
    for (way, elsewhere) in ELSEWHERE {
        for (moved, seats) in [
            ("the first", [elsewhere, HOME]),
            ("the second", [HOME, elsewhere]),
        ] {
            let read = step::read(&set_out(&two_boxes(), &seats), 1.0);

            if read.as_ref().err() != Some(&Unread::PlacedSolids) {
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
fn a_file_of_several_solids_that_maps_one_elsewhere_is_declined() {
    declines_either_box_stood_elsewhere(mapped);
}

#[test]
fn a_file_of_several_solids_placed_by_a_cartesian_operator_is_declined() {
    declines_either_box_stood_elsewhere(operated);

    let read = step::read(&operated(&two_boxes(), &[HOME, HOME]), 1.0);

    assert_eq!(
        read.map(|bodies| bodies.len()),
        Err(Unread::PlacedSolids),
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
fn a_file_of_one_solid_whose_placements_move_nothing_is_read_as_before() {
    let expected = alone(BOX_WITH_A_HOLE);

    for (written, text) in [
        ("assembled", assembled(BOX_WITH_A_HOLE, &[HOME])),
        ("mapped", mapped(BOX_WITH_A_HOLE, &[HOME])),
    ] {
        let read = alone(&text);

        assert!(
            is_the_body(&read, &expected),
            "one solid {written} where it was drawn is read as {}, not {}",
            told(&read),
            told(&expected)
        );
    }
}

/// The frame `seat` sets, as the transformation from its own coordinates.
fn frame(seat: Seat) -> DAffine3 {
    let z = seat.axis.normalize();
    let x = (seat.reference - z * z.dot(seat.reference)).normalize();
    DAffine3::from_mat3_translation(DMat3::from_cols(x, z.cross(x), z), seat.origin)
}

/// A context whose lengths are metres under `prefix`, `$` for none.
fn context_of_metres(added: &mut Added, prefix: &str) -> usize {
    let length = added.add(format!(
        "(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT({prefix},.METRE.))"
    ));
    let angle = added.add("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))".into());
    added.add(format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3)\
         GLOBAL_UNIT_ASSIGNED_CONTEXT((#{length},#{angle}))\
         REPRESENTATION_CONTEXT('',''))"
    ))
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
    let context = context_of_metres(&mut added, ".MILLI.");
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

#[test]
fn a_placed_solid_opens_though_two_of_its_round_faces_stand_a_hair_off_one_axis() {
    let drawn = step_reader::hand_written::dumbbell(DVec3::new(5e-8, 0.0, 0.0));
    let volume = PI * 187.5;
    let at_home = alone(&drawn);
    assert!(
        (at_home.volume() - volume).abs() <= 1e-6 * volume,
        "where it was drawn, the dumbbell holds {} mm³, not {volume}",
        at_home.volume()
    );
    let turn = 20f64.to_radians();
    let seat = Seat {
        origin: DVec3::new(100.0, 0.0, 7.0),
        reference: DVec3::new(turn.cos(), turn.sin(), 0.0),
        ..HOME
    };

    let read = step::read(&stood(&drawn, 1.0, HOME, seat), 1.0);

    let Ok([placed]) = read.as_deref() else {
        panic!(
            "the dumbbell placed by the file is not read as one body: {:?}",
            read.as_ref().map(Vec::len)
        );
    };
    let (low, high) = placed.bounds().expect("the dumbbell holds matter");
    assert!(
        (low - DVec3::new(95.0, -5.0, 7.0)).abs().max_element() <= 1e-6
            && (high - DVec3::new(105.0, 5.0, 22.0)).abs().max_element() <= 1e-6,
        "the placed dumbbell stands from {low} to {high}"
    );
    assert!(placed.is_exact(), "the placed dumbbell is not exact");
    assert!(
        (placed.volume() - volume).abs() <= 1e-6 * volume,
        "the placed dumbbell holds {} mm³, not {volume}",
        placed.volume()
    );
}

/// A ray: what it is aimed at, where from and along what.
type Aim = (&'static str, DVec3, DVec3);

/// Asserts that `read` is `drawn`, a box, moved by `placement`: its volume, its
/// box, and what each ray of `aims`, moved alike, meets.
fn stands_at(read: &Body, drawn: &Body, placement: DAffine3, aims: &[Aim], of: &str) {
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
        "{of} stands from {read_low} to {read_high}, the file places it from \
         {expected_low} to {expected_high}"
    );
    assert!(read.is_exact(), "{of} is not exact");
    assert_eq!(faces(read), faces(drawn), "{of}: its faces");
    assert!(
        (read.volume() - drawn.volume()).abs() <= 1e-9 * drawn.volume(),
        "{of} holds {} mm³, not {}",
        read.volume(),
        drawn.volume()
    );

    for &(aim, from, along) in aims {
        let expected = drawn.ray_hit(from, along);
        assert_eq!(expected.is_none(), aim == "down the hole", "{of}, {aim}");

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
                "{of}, {aim}: met as {met:?}, the box as drawn as {expected:?}"
            ),
            _ => panic!("{of}, {aim}: met as {met:?}, not as {expected:?}"),
        }
    }
}

/// Asserts that `read` is the box with a hole `drawn`, taken from `HELD_BY`
/// onto `TAKEN_TO`.
fn stands_placed(read: &Body, drawn: &Body) {
    let aims = [
        ("the top", DVec3::new(40.0, 25.0, 40.0), DVec3::NEG_Z),
        ("the bottom", DVec3::new(40.0, 25.0, -30.0), DVec3::Z),
        ("the left", DVec3::new(-20.0, 25.0, 6.0), DVec3::X),
        ("the right", DVec3::new(80.0, 25.0, 6.0), DVec3::NEG_X),
        ("the front", DVec3::new(40.0, -20.0, 6.0), DVec3::Y),
        ("the back", DVec3::new(40.0, 60.0, 6.0), DVec3::NEG_Y),
        ("down the hole", DVec3::new(17.9, 13.3, 40.0), DVec3::NEG_Z),
    ];
    let placement = frame(TAKEN_TO) * frame(HELD_BY).inverse();

    stands_at(read, drawn, placement, &aims, "the box");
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

/// A ray onto each side of the box `drawn` fills, off its middle.
fn around(drawn: &Body) -> [Aim; 6] {
    let (low, high) = drawn.bounds().expect("the box holds matter");
    let at = low + (high - low) * DVec3::new(0.77, 0.81, 0.45);
    let (below, above) = (low - DVec3::splat(20.0), high + DVec3::splat(20.0));
    [
        ("the top", DVec3::new(at.x, at.y, above.z), DVec3::NEG_Z),
        ("the bottom", DVec3::new(at.x, at.y, below.z), DVec3::Z),
        ("the left", DVec3::new(below.x, at.y, at.z), DVec3::X),
        ("the right", DVec3::new(above.x, at.y, at.z), DVec3::NEG_X),
        ("the front", DVec3::new(at.x, below.y, at.z), DVec3::Y),
        ("the back", DVec3::new(at.x, above.y, at.z), DVec3::NEG_Y),
    ]
}

/// Asserts that `read` is each box of `expected`, in this order, moved by its
/// placement.
fn stand_in_order(scene: &str, read: &[Body], expected: &[(&Body, DAffine3)]) {
    assert_eq!(
        read.len(),
        expected.len(),
        "{scene}: a body to each instance of each solid"
    );
    for (rank, (body, &(drawn, placement))) in read.iter().zip(expected).enumerate() {
        let of = format!("{scene}, body {rank}");
        stands_at(body, drawn, placement, &around(drawn), &of);
    }
}

/// A product of an assembly being written: its definition, the representation
/// of its shape, written last, and the frames that one holds.
struct Product {
    definition: usize,
    shape: usize,
    context: usize,
    own: usize,
    frames: Vec<usize>,
}

/// The solids of several files as the products of one assembly, written the way
/// CAD programs write one: the representation of a product's shape holds its
/// own frame and one to each occurrence in it, and shares its coordinates with
/// the representation of the solid the product holds, if it holds one.
struct Assembly {
    solids: String,
    held: Vec<(usize, usize)>,
    added: Added,
    products: Vec<Product>,
}

impl Assembly {
    fn of(files: &[&str]) -> Assembly {
        let written = together(files);
        let solids: String = (written.split_inclusive('\n'))
            .filter(|line| !line.contains("SHAPE_DEFINITION_REPRESENTATION("))
            .collect();
        assert_ne!(solids, written, "the files describe their own products");
        Assembly {
            held: solid_representations(&solids),
            solids,
            added: Added::new(),
            products: Vec::new(),
        }
    }

    /// A product holding no solid of its own.
    fn assembly(&mut self) -> usize {
        let context = self.held[0].1;
        self.product(context)
    }

    /// The product holding the solid of the file of this rank.
    fn part(&mut self, rank: usize) -> usize {
        let (representation, context) = self.held[rank];
        let product = self.product(context);
        let shape = self.products[product].shape;
        self.added.add(format!(
            "SHAPE_REPRESENTATION_RELATIONSHIP('SRR','None',#{shape},#{representation})"
        ));
        product
    }

    fn product(&mut self, context: usize) -> usize {
        let added = &mut self.added;
        let definition = added.add("PRODUCT_DEFINITION('','',$,$)".into());
        let defined = added.add(format!("PRODUCT_DEFINITION_SHAPE($,$,#{definition})"));
        let shape = added.reserve();
        added.add(format!(
            "SHAPE_DEFINITION_REPRESENTATION(#{defined},#{shape})"
        ));
        let own = added.seat(HOME);
        self.products.push(Product {
            definition,
            shape,
            context,
            own,
            frames: vec![own],
        });
        self.products.len() - 1
    }

    /// An occurrence of `child` in `parent`, standing at `seat` there.
    fn place(&mut self, child: usize, parent: usize, seat: Seat) {
        self.occurrence(child, parent, seat, false);
    }

    /// The same, its relationship written from the parent to the child.
    fn place_written_backwards(&mut self, child: usize, parent: usize, seat: Seat) {
        self.occurrence(child, parent, seat, true);
    }

    fn occurrence(&mut self, child: usize, parent: usize, seat: Seat, backwards: bool) {
        let target = self.added.seat(seat);
        self.products[parent].frames.push(target);
        let (child, parent) = (&self.products[child], &self.products[parent]);
        let mut ends = [(child.shape, child.own), (parent.shape, target)];
        if backwards {
            ends.reverse();
        }
        let [(first, first_frame), (second, second_frame)] = ends;
        let added = &mut self.added;
        let transformation = added.add(format!(
            "ITEM_DEFINED_TRANSFORMATION($,$,#{first_frame},#{second_frame})"
        ));
        let relationship = added.add(format!(
            "(REPRESENTATION_RELATIONSHIP($,$,#{first},#{second})\
             REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{transformation})\
             SHAPE_REPRESENTATION_RELATIONSHIP())"
        ));
        let usage = added.add(format!(
            "NEXT_ASSEMBLY_USAGE_OCCURRENCE('','','',#{},#{},$)",
            parent.definition, child.definition
        ));
        let occurrence = added.add(format!("PRODUCT_DEFINITION_SHAPE($,$,#{usage})"));
        added.add(format!(
            "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{relationship},#{occurrence})"
        ));
    }

    fn written(mut self) -> String {
        for product in &self.products {
            let frames: Vec<String> = (product.frames.iter())
                .map(|frame| format!("#{frame}"))
                .collect();
            self.added.write(
                product.shape,
                format!(
                    "SHAPE_REPRESENTATION('',({}),#{})",
                    frames.join(","),
                    product.context
                ),
            );
        }
        with(&self.solids, &self.added.data)
    }
}

/// Where occurrences stand in their parents, none turned by right angles only
/// and no two commuting.
const PLACES: [Seat; 3] = [
    TAKEN_TO,
    Seat {
        origin: DVec3::new(-90.0, 15.0, 60.0),
        axis: DVec3::new(0.0, 1.0, 1.0),
        reference: DVec3::new(1.0, 1.0, 0.0),
    },
    Seat {
        origin: DVec3::new(10.0, -150.0, 30.0),
        axis: DVec3::new(2.0, -1.0, 0.5),
        reference: DVec3::Y,
    },
];

#[test]
fn a_solid_an_assembly_moves_is_read_where_it_is_placed() {
    let drawn = [alone(BOX_WITH_A_HOLE), alone(BOX_WITH_A_SPHERICAL_VOID)];

    for (way, elsewhere) in ELSEWHERE {
        let read = bodies(&assembled(BOX_WITH_A_HOLE, &[elsewhere]), way);
        stand_in_order(
            &format!("the only box {way}"),
            &read,
            &[(&drawn[0], frame(elsewhere))],
        );

        for (moved, seats) in [
            ("the first", [elsewhere, HOME]),
            ("the second", [HOME, elsewhere]),
        ] {
            let read = bodies(&assembled(&two_boxes(), &seats), way);
            stand_in_order(
                &format!("{moved} of two boxes {way}"),
                &read,
                &[(&drawn[0], frame(seats[0])), (&drawn[1], frame(seats[1]))],
            );
        }
    }
}

#[test]
fn an_assembly_places_every_solid_once_for_each_of_its_instances() {
    let [first, second, third] = PLACES;
    let mut written = Assembly::of(&[BOX_WITH_A_HOLE, BOX_WITH_A_SPHERICAL_VOID]);
    let root = written.assembly();
    let holed = written.part(0);
    let voided = written.part(1);
    written.place(holed, root, first);
    written.place(voided, root, second);
    written.place(holed, root, third);
    let scene = "two parts, one of them used twice";

    let read = bodies(&written.written(), scene);

    let holed = alone(BOX_WITH_A_HOLE);
    let voided = alone(BOX_WITH_A_SPHERICAL_VOID);
    stand_in_order(
        scene,
        &read,
        &[
            (&holed, frame(first)),
            (&holed, frame(third)),
            (&voided, frame(second)),
        ],
    );
}

#[test]
fn a_sub_assembly_used_twice_composes_the_placements_along_each_path() {
    let [first, second, third] = PLACES;
    let mut written = Assembly::of(&[BOX_WITH_A_HOLE, BOX_WITH_A_SPHERICAL_VOID]);
    let root = written.assembly();
    let sub = written.part(1);
    let holed = written.part(0);
    written.place(holed, sub, second);
    written.place(sub, root, first);
    written.place(sub, root, third);
    let scene = "a sub-assembly of a solid of its own and a part, used twice";

    let read = bodies(&written.written(), scene);

    let holed = alone(BOX_WITH_A_HOLE);
    let voided = alone(BOX_WITH_A_SPHERICAL_VOID);
    stand_in_order(
        scene,
        &read,
        &[
            (&holed, frame(first) * frame(second)),
            (&holed, frame(third) * frame(second)),
            (&voided, frame(first)),
            (&voided, frame(third)),
        ],
    );
}

#[test]
fn the_product_structure_says_which_way_a_relationship_is_written() {
    let [first, second, _] = PLACES;
    let mut written = Assembly::of(&[BOX_WITH_A_HOLE, BOX_WITH_A_SPHERICAL_VOID]);
    let root = written.assembly();
    let holed = written.part(0);
    let voided = written.part(1);
    written.place_written_backwards(holed, root, first);
    written.place(voided, root, second);
    let scene = "one relationship written from the parent to the child";

    let read = bodies(&written.written(), scene);

    let holed = alone(BOX_WITH_A_HOLE);
    let voided = alone(BOX_WITH_A_SPHERICAL_VOID);
    stand_in_order(
        scene,
        &read,
        &[(&holed, frame(first)), (&voided, frame(second))],
    );
}

/// A `MAPPED_ITEM` mapping `representation` from its origin onto `target`.
fn mapped_item(added: &mut Added, representation: usize, target: usize) -> usize {
    let origin = added.seat(HOME);
    let map = added.add(format!("REPRESENTATION_MAP(#{origin},#{representation})"));
    added.add(format!("MAPPED_ITEM('',#{map},#{target})"))
}

/// The same, held by a representation of its own, whose number is returned.
fn map_onto(added: &mut Added, context: usize, representation: usize, target: usize) -> usize {
    let item = mapped_item(added, representation, target);
    added.add(format!("SHAPE_REPRESENTATION('',(#{item}),#{context})"))
}

/// The box with a hole mapped where it was drawn into one representation,
/// itself mapped from its origin onto `seat`.
fn mapped_through_a_mapped_item(seat: Seat) -> String {
    let [(representation, context)] = solid_representations(BOX_WITH_A_HOLE)[..] else {
        panic!("a file of one solid");
    };
    let mut added = Added::new();
    let home = added.seat(HOME);
    let holding = map_onto(&mut added, context, representation, home);
    let target = added.seat(seat);
    map_onto(&mut added, context, holding, target);
    with(BOX_WITH_A_HOLE, &added.data)
}

/// The box with a hole, a representation sharing the coordinates of its own
/// mapped from its origin onto `seat`.
fn mapped_through_a_shared_representation(seat: Seat) -> String {
    let [(representation, context)] = solid_representations(BOX_WITH_A_HOLE)[..] else {
        panic!("a file of one solid");
    };
    let mut added = Added::new();
    let own = added.seat(HOME);
    let shape = added.add(format!("SHAPE_REPRESENTATION('',(#{own}),#{context})"));
    added.add(format!(
        "SHAPE_REPRESENTATION_RELATIONSHIP('SRR','None',#{shape},#{representation})"
    ));
    let target = added.seat(seat);
    map_onto(&mut added, context, shape, target);
    with(BOX_WITH_A_HOLE, &added.data)
}

/// The box with a hole mapped where it was drawn into one representation,
/// itself placed in another by a relationship taking its own frame onto
/// `seat`: the data added, the number of that other and of the context.
fn mapped_where_drawn_then_placed(seat: Seat) -> (Added, usize, usize) {
    let [(representation, context)] = solid_representations(BOX_WITH_A_HOLE)[..] else {
        panic!("a file of one solid");
    };
    let mut added = Added::new();
    let home = added.seat(HOME);
    let item = mapped_item(&mut added, representation, home);
    let own = added.seat(HOME);
    let holding = added.add(format!(
        "SHAPE_REPRESENTATION('',(#{item},#{own}),#{context})"
    ));
    let target = added.seat(seat);
    let above = added.add(format!("SHAPE_REPRESENTATION('',(#{target}),#{context})"));
    let transformation = added.add(format!("ITEM_DEFINED_TRANSFORMATION($,$,#{own},#{target})"));
    added.add(format!(
        "(REPRESENTATION_RELATIONSHIP($,$,#{holding},#{above})\
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{transformation})\
         SHAPE_REPRESENTATION_RELATIONSHIP())"
    ));
    (added, above, context)
}

fn mapped_into_a_representation_placed_elsewhere(seat: Seat) -> String {
    let (added, _, _) = mapped_where_drawn_then_placed(seat);
    with(BOX_WITH_A_HOLE, &added.data)
}

fn mapped_into_a_representation_mapped_with_the_one_holding_it(seat: Seat) -> String {
    let (mut added, above, context) = mapped_where_drawn_then_placed(HOME);
    let target = added.seat(seat);
    map_onto(&mut added, context, above, target);
    with(BOX_WITH_A_HOLE, &added.data)
}

/// The box with a hole placed where it was drawn in an assembly, whose own
/// representation is mapped from its origin onto `seat`.
fn mapped_with_the_assembly_holding_it(seat: Seat) -> String {
    let mut written = Assembly::of(&[BOX_WITH_A_HOLE]);
    let root = written.assembly();
    let holed = written.part(0);
    written.place(holed, root, HOME);
    let Product { shape, context, .. } = written.products[root];
    let target = written.added.seat(seat);
    map_onto(&mut written.added, context, shape, target);
    written.written()
}

/// The box with a hole mapped by an operator rather than onto a placement.
fn mapped_by_a_cartesian_operator(seat: Seat) -> String {
    let [(representation, context)] = solid_representations(BOX_WITH_A_HOLE)[..] else {
        panic!("a file of one solid");
    };
    let mut added = Added::new();
    let origin = added.point(seat.origin);
    let operator = added.add(format!(
        "CARTESIAN_TRANSFORMATION_OPERATOR_3D('',$,$,#{origin},1.,$)"
    ));
    map_onto(&mut added, context, representation, operator);
    with(BOX_WITH_A_HOLE, &added.data)
}

/// The box with a hole in an assembly whose transformation takes its frame
/// onto one neither representation holds.
fn placed_onto_a_frame_held_by_neither() -> String {
    components(BOX_WITH_A_HOLE, &[HOME], |added, own, _, _| {
        let stray = added.seat(TAKEN_TO);
        added.add(format!("ITEM_DEFINED_TRANSFORMATION($,$,#{own},#{stray})"))
    })
}

/// The box with a hole in a part placed in an assembly, itself placed in that
/// part.
fn placed_in_a_circle() -> String {
    let mut written = Assembly::of(&[BOX_WITH_A_HOLE]);
    let root = written.assembly();
    let holed = written.part(0);
    written.place(holed, root, TAKEN_TO);
    written.place(root, holed, HOME);
    written.written()
}

/// The box with a hole placed by a relationship whose occurrence is of another
/// product than the one it places.
fn placed_against_the_product_structure() -> String {
    let mut written = Assembly::of(&[BOX_WITH_A_HOLE]);
    let root = written.assembly();
    let holed = written.part(0);
    let other = written.assembly();
    written.place(holed, root, TAKEN_TO);
    let [root, holed, other] = [root, holed, other].map(|of| written.products[of].definition);
    let text = written.written();
    let named = format!("#{root},#{holed},$)");
    let contradicted = text.replace(&named, &format!("#{root},#{other},$)"));
    assert_ne!(contradicted, text, "the occurrence names the part");
    contradicted
}

/// The box with a hole in an assembly of assemblies, each holding the one
/// below twice: more instances than any part is made of.
fn placed_without_end() -> String {
    let mut written = Assembly::of(&[BOX_WITH_A_HOLE]);
    let mut below = written.part(0);
    for _ in 0..14 {
        let above = written.assembly();
        written.place(below, above, HOME);
        written.place(below, above, TAKEN_TO);
        below = above;
    }
    written.written()
}

/// Two parts in an assembly of assemblies, each holding the one below twice:
/// neither is instanced more times than are read, the two together are.
fn two_parts_placed_too_often_together() -> String {
    let mut written = Assembly::of(&[BOX_WITH_A_HOLE, BOX_WITH_A_SPHERICAL_VOID]);
    let mut below = written.assembly();
    for rank in 0..2 {
        let part = written.part(rank);
        written.place(part, below, HOME);
    }
    for _ in 0..13 {
        let above = written.assembly();
        written.place(below, above, HOME);
        written.place(below, above, TAKEN_TO);
        below = above;
    }
    written.written()
}

/// The box with a hole listed by a second representation too, numbered past
/// the first, that one placed elsewhere.
fn listed_by_a_second_representation_placed_elsewhere() -> String {
    let [(_, context)] = solid_representations(BOX_WITH_A_HOLE)[..] else {
        panic!("a file of one solid");
    };
    assert!(
        BOX_WITH_A_HOLE.contains("#15 = MANIFOLD_SOLID_BREP("),
        "the box's solid is numbered #15"
    );
    let mut added = Added::new();
    let own = added.seat(HOME);
    let holding = added.add(format!("SHAPE_REPRESENTATION('',(#15,#{own}),#{context})"));
    let target = added.seat(TAKEN_TO);
    let above = added.add(format!("SHAPE_REPRESENTATION('',(#{target}),#{context})"));
    let transformation = added.add(format!("ITEM_DEFINED_TRANSFORMATION($,$,#{own},#{target})"));
    added.add(format!(
        "(REPRESENTATION_RELATIONSHIP($,$,#{holding},#{above})\
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{transformation})\
         SHAPE_REPRESENTATION_RELATIONSHIP())"
    ));
    with(BOX_WITH_A_HOLE, &added.data)
}

/// The directions a placement writes, its axis and its reference, or none
/// where it leaves both unset.
type Written = Option<[DVec3; 2]>;

fn at_the_origin(added: &mut Added, directions: Written) -> usize {
    let origin = added.point(DVec3::ZERO);
    let directions = match directions {
        Some([axis, reference]) => {
            let axis = added.direction("axis", axis);
            let reference = added.direction("refdir", reference);
            format!("#{axis},#{reference}")
        }
        None => "$,$".into(),
    };
    added.add(format!("AXIS2_PLACEMENT_3D('',#{origin},{directions})"))
}

/// A quarter turn about the z axis, exact in floats.
const A_QUARTER_TURN: Seat = Seat {
    reference: DVec3::Y,
    ..HOME
};

/// The two boxes, the second, read last, turned a quarter, and the first, placed
/// nowhere, mapped from the frame `origin` onto the frame `target`.
fn mapped_beside_a_turned_box(origin: Written, target: Written) -> String {
    let two = two_boxes();
    let [(first, first_context), (second, second_context)] = solid_representations(&two)[..] else {
        panic!("a file of two solids");
    };
    let mut added = Added::new();

    let own = added.seat(HOME);
    let shape = added.add(format!(
        "SHAPE_REPRESENTATION('',(#{own}),#{second_context})"
    ));
    added.add(format!(
        "SHAPE_REPRESENTATION_RELATIONSHIP('SRR','None',#{shape},#{second})"
    ));
    let turned = added.seat(A_QUARTER_TURN);
    let above = added.add(format!(
        "SHAPE_REPRESENTATION('',(#{turned}),#{second_context})"
    ));
    let transformation = added.add(format!("ITEM_DEFINED_TRANSFORMATION($,$,#{own},#{turned})"));
    added.add(format!(
        "(REPRESENTATION_RELATIONSHIP($,$,#{shape},#{above})\
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{transformation})\
         SHAPE_REPRESENTATION_RELATIONSHIP())"
    ));

    let origin = at_the_origin(&mut added, origin);
    let map = added.add(format!("REPRESENTATION_MAP(#{origin},#{first})"));
    let target = at_the_origin(&mut added, target);
    let item = added.add(format!("MAPPED_ITEM('',#{map},#{target})"));
    added.add(format!(
        "SHAPE_REPRESENTATION('',(#{item}),#{first_context})"
    ));
    with(&two, &added.data)
}

#[test]
fn a_mapped_item_that_turns_is_declined_though_the_solid_read_last_is_turned_back() {
    let turned_back = Some([DVec3::Z, DVec3::NEG_Y]);
    let mut read_anyway = Vec::new();
    for (unset, origin, target) in [
        ("its origin unset", None, turned_back),
        ("its target unset", turned_back, None),
    ] {
        let read = step::read(&mapped_beside_a_turned_box(origin, target), 1.0);

        if read.as_ref().err() != Some(&Unread::PlacedSolids) {
            read_anyway.push(format!("{unset}: {:?}", read.map(|bodies| bodies.len())));
        }
    }

    assert!(
        read_anyway.is_empty(),
        "a mapped item turning a solid a quarter is not declined as placed: {read_anyway:#?}"
    );
}

#[test]
fn a_mapped_item_in_place_with_directions_left_unset_declines_nothing_beside_a_turned_solid() {
    let written_out = Some([DVec3::Z, DVec3::X]);
    let holed = alone(BOX_WITH_A_HOLE);
    let voided = alone(BOX_WITH_A_SPHERICAL_VOID);

    for (scene, origin, target) in [
        ("the origin of the map unset", None, written_out),
        ("the target of the map unset", written_out, None),
    ] {
        let read = bodies(&mapped_beside_a_turned_box(origin, target), scene);

        stand_in_order(
            scene,
            &read,
            &[
                (&holed, DAffine3::IDENTITY),
                (&voided, frame(A_QUARTER_TURN)),
            ],
        );
    }
}

/// `representation` mapped onto elsewhere by a camera usage, the kind of map a
/// saved view writes, held by a representation of its own.
fn view(added: &mut Added, context: usize, representation: usize) {
    let origin = added.seat(HOME);
    let map = added.add(format!("CAMERA_USAGE(#{origin},#{representation})"));
    let target = added.seat(TAKEN_TO);
    let item = added.add(format!("MAPPED_ITEM('',#{map},#{target})"));
    added.add(format!("SHAPE_REPRESENTATION('',(#{item}),#{context})"));
}

#[test]
fn a_map_of_an_unknown_kind_of_a_solid_s_representation_is_declined() {
    let [(representation, context)] = solid_representations(BOX_WITH_A_HOLE)[..] else {
        panic!("a file of one solid");
    };
    let mut added = Added::new();
    view(&mut added, context, representation);

    let read = step::read(&with(BOX_WITH_A_HOLE, &added.data), 1.0);

    assert!(
        read.is_err(),
        "a solid mapped elsewhere by a map the reader does not know is read"
    );
}

/// The box with a hole mapped from a frame `from` along x of its own
/// representation, in millimetres, onto a frame `onto` along x of a
/// representation in metres.
fn mapped_into_a_representation_in_metres(from: f64, onto: f64) -> String {
    let [(representation, _)] = solid_representations(BOX_WITH_A_HOLE)[..] else {
        panic!("a file of one solid");
    };
    let mut added = Added::new();
    let [origin, target] = [from, onto].map(|along| {
        added.seat(Seat {
            origin: DVec3::new(along, 0.0, 0.0),
            ..HOME
        })
    });
    let map = added.add(format!("REPRESENTATION_MAP(#{origin},#{representation})"));
    let item = added.add(format!("MAPPED_ITEM('',#{map},#{target})"));
    let metres = context_of_metres(&mut added, "$");
    added.add(format!(
        "SHAPE_REPRESENTATION('',(#{item},#{target}),#{metres})"
    ));
    with(BOX_WITH_A_HOLE, &added.data)
}

#[test]
fn a_mapped_item_standing_in_place_across_two_units_declines_nothing() {
    let read = step::read(&mapped_into_a_representation_in_metres(500.0, 0.5), 1.0);

    let Ok([read]) = read.as_deref() else {
        panic!(
            "a box mapped from 500 mm onto 0.5 m is not read as one body: {:?}",
            read.as_ref().map(Vec::len)
        );
    };
    let expected = alone(BOX_WITH_A_HOLE);
    assert!(
        is_the_body(read, &expected),
        "read as {}, not {}",
        told(read),
        told(&expected)
    );
}

#[test]
fn a_placement_in_a_form_the_reader_cannot_read_is_declined() {
    let mut files: Vec<(String, String)> = Vec::new();
    for (way, elsewhere) in ELSEWHERE {
        let forms = [
            ("mapped", mapped(BOX_WITH_A_HOLE, &[elsewhere])),
            (
                "mapped through a shared representation",
                mapped_through_a_shared_representation(elsewhere),
            ),
            (
                "mapped through a mapped item",
                mapped_through_a_mapped_item(elsewhere),
            ),
            (
                "mapped into a representation placed elsewhere",
                mapped_into_a_representation_placed_elsewhere(elsewhere),
            ),
            (
                "mapped into a representation mapped with the one holding it",
                mapped_into_a_representation_mapped_with_the_one_holding_it(elsewhere),
            ),
            (
                "mapped with its assembly",
                mapped_with_the_assembly_holding_it(elsewhere),
            ),
            (
                "placed by a Cartesian operator",
                operated(BOX_WITH_A_HOLE, &[elsewhere]),
            ),
        ];
        files.extend(forms.map(|(form, text)| (format!("{form}, {way}"), text)));
    }
    let flat = Seat {
        reference: DVec3::Z,
        ..HOME
    };
    let forms = [
        (
            "mapped by a Cartesian operator",
            mapped_by_a_cartesian_operator(ELSEWHERE[0].1),
        ),
        (
            "placed by a Cartesian operator saying to leave it",
            operated(BOX_WITH_A_HOLE, &[HOME]),
        ),
        (
            "placed onto a frame neither representation holds",
            placed_onto_a_frame_held_by_neither(),
        ),
        (
            "placed onto a frame whose reference runs along its axis",
            assembled(BOX_WITH_A_HOLE, &[flat]),
        ),
        ("placed in a circle", placed_in_a_circle()),
        (
            "placed against the product structure",
            placed_against_the_product_structure(),
        ),
        ("placed sixteen thousand times", placed_without_end()),
        (
            "two solids placed eight thousand times each",
            two_parts_placed_too_often_together(),
        ),
        (
            "listed by a second representation placed elsewhere",
            listed_by_a_second_representation_placed_elsewhere(),
        ),
        (
            "mapped from 10 mm onto 10 m",
            mapped_into_a_representation_in_metres(10.0, 10.0),
        ),
    ];
    files.extend(forms.map(|(form, text)| (form.to_owned(), text)));

    let read_anyway: Vec<String> = (files.iter())
        .filter_map(|(form, text)| {
            let read = step::read(text, 1.0);
            (read.as_ref().err() != Some(&Unread::PlacedSolids))
                .then(|| format!("{form}: {:?}", read.map(|bodies| bodies.len())))
        })
        .collect();

    assert!(
        read_anyway.is_empty(),
        "one solid, placed in a way not read, is not declined as placed: {read_anyway:#?}"
    );
}

/// `text` with two representations holding no solid added to it, on no
/// solid's way: `place` sets the first out in the second, or elsewhere.
fn beside(text: &str, place: fn(&mut Added, usize, [usize; 2])) -> String {
    let context = solid_representations(text)[0].1;
    let mut added = Added::new();
    let ends = [HOME, TAKEN_TO].map(|seat| {
        let frame = added.seat(seat);
        added.add(format!("SHAPE_REPRESENTATION('',(#{frame}),#{context})"))
    });
    place(&mut added, context, ends);
    with(text, &added.data)
}

/// The first representation mapped from its origin onto elsewhere.
fn maps_it(added: &mut Added, context: usize, [one, _]: [usize; 2]) {
    let target = added.seat(TAKEN_TO);
    map_onto(added, context, one, target);
}

/// The first representation shown by a saved view.
fn views_it(added: &mut Added, context: usize, [one, _]: [usize; 2]) {
    view(added, context, one);
}

/// The first placed in the second by a Cartesian operator.
fn operates_on_it(added: &mut Added, _: usize, [one, other]: [usize; 2]) {
    let origin = added.point(TAKEN_TO.origin);
    let operator = added.add(format!(
        "CARTESIAN_TRANSFORMATION_OPERATOR_3D('',$,$,#{origin},1.,$)"
    ));
    added.add(format!(
        "(REPRESENTATION_RELATIONSHIP($,$,#{one},#{other})\
         REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{operator})\
         SHAPE_REPRESENTATION_RELATIONSHIP())"
    ));
}

#[test]
fn what_places_nothing_that_holds_a_solid_declines_nothing() {
    let drawn = [alone(BOX_WITH_A_HOLE), alone(BOX_WITH_A_SPHERICAL_VOID)];
    let two = two_boxes();
    let mut not_read = Vec::new();
    for (solids, text, expected) in [
        ("one solid", BOX_WITH_A_HOLE, &drawn[..1]),
        ("two solids", two.as_str(), &drawn[..]),
    ] {
        for (what, text) in [
            ("a mapped item", beside(text, maps_it)),
            ("a Cartesian operator", beside(text, operates_on_it)),
            ("a camera usage", beside(text, views_it)),
        ] {
            match step::read(&text, 1.0) {
                Ok(read)
                    if read.len() == expected.len()
                        && read.iter().zip(expected).all(|(a, b)| is_the_body(a, b)) => {}
                read => not_read.push(format!(
                    "{solids} beside {what}: {:?}",
                    read.map(|bodies| bodies.iter().map(told).collect::<Vec<_>>())
                )),
            }
        }
    }

    assert!(
        not_read.is_empty(),
        "what places nothing holding a solid keeps the solids from being read: {not_read:#?}"
    );
}
