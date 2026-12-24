//! A surface a STEP file sweeps from a trimmed curve of a trimmed curve opens
//! as the solid the file describes where its trims are told by points, and is
//! declined by its face where a parameter alone tells one, which may be
//! counted two ways that keep two stretches and draw two solids. So is each
//! swept or offset surface no body of ours can hold, or that says no one solid.
//!
//! Every part is written by hand, by `step_reader/trimmed_curves.rs` and
//! `step_reader/unread_sweeps.rs`, its volume worked out from its shape, and
//! held to it as `step_reader/held.rs` says.
//!
//! Closes #1210 — the bullets on flat faces, on the curves of edges, on the
//! corner and on the two decisions of #1198 are in
//! `crates/solid/tests/a_step_face_parted_on_its_plane_and_a_curve_trimmed_twice_read_exact.rs`;
//! these are the ones on the surfaces a curve sweeps.
//! - a `TRIMMED_CURVE` of a `TRIMMED_CURVE`, swept: read where the outer trims
//!   carry points, alone or beside parameters that agree with them, as the
//!   curve a surface of linear extrusion raises, in radians and in degrees —
//!   `a_wall_raised_from_a_trimmed_curve_of_a_trimmed_curve_reads_exact`; and
//!   as the one a surface of revolution turns —
//!   `a_pin_turned_from_trimmed_curves_of_trimmed_curves_reads_exact`; three
//!   deep, the outermost trims alone need points —
//!   `a_curve_trimmed_three_times_is_swept_where_its_outermost_trims_carry_points`.
//!   Found in review: where they are points alone, nothing uses the start of the
//!   curve between, and it may be told by a point and by a parameter counted
//!   along the curve underneath —
//!   `a_sweep_whose_middle_start_is_used_by_nothing_reads_however_it_is_counted`;
//!   one the outermost parameters are counted from is held to its point —
//!   `a_sweep_whose_middle_start_is_used_and_lands_off_its_point_is_declined_as_malformed`;
//!   and one used by nothing still has to be a trim: naming an instance the
//!   file does not hold, naming one that is no point, empty, or a
//!   `PARAMETER_VALUE` of nothing, it is declined for that, by the instance at
//!   fault —
//!   `a_sweep_over_a_trimmed_curve_whose_start_is_broken_is_declined_for_it_though_nothing_uses_it`.
//!   Trimmed curves nested as deep as they are followed are swept, and one
//!   deeper is declined by the face —
//!   `a_sweep_of_trimmed_curves_nested_to_the_bound_reads_and_one_deeper_is_declined_by_its_face`
//! - found in review: a parameter along a trimmed curve is counted from its
//!   first trim by one reading of ISO 10303-42 and along the curve underneath
//!   by another, and nothing on a swept surface checks which, as the corners of
//!   an edge do: a pin with a round tip opened exact at half its tip's volume.
//!   An outer trim told by a parameter alone, at either end and counted either
//!   way, is declined by the face —
//!   `a_sweep_of_a_trimmed_curve_trimmed_by_a_parameter_alone_is_declined_by_its_face`;
//!   and a parameter beside a point it does not land on, by the trimmed curve —
//!   `a_sweep_whose_parameters_are_counted_otherwise_than_its_points_say_is_declined_as_malformed`
//! - found in review: a trimmed curve over a curve on surfaces, which may carry
//!   a trimmed curve in turn, is declined by the face swept from it —
//!   `a_wall_raised_from_a_trimmed_curve_over_a_surface_curve_is_declined_by_its_face`
//! - an `OFFSET_SURFACE` of an elliptic wall stays declined: the surface at one
//!   distance from an ellipse raised is no ellipse raised, and the kernel holds
//!   no such surface — `an_offset_of_an_elliptic_wall_is_declined_by_its_face`
//! - surfaces of revolution, a whole line square to its axis and a stretch of
//!   one whose middle falls on the axis stay declined: turned, either covers
//!   its plane twice, once facing each way, and ISO 10303-42 asks for a surface
//!   of revolution that does not cross itself —
//!   `a_ground_turned_from_a_line_reaching_both_sides_of_its_axis_is_declined_by_its_face`.
//!   One whose middle stands clear of the axis reads —
//!   `a_ground_turned_from_a_stretch_whose_middle_is_clear_of_its_axis_reads`
//! - surfaces of revolution, a cone whose face's corners all stand at its apex
//!   stays declined: nothing in the face says which of the two nappes it lies
//!   on, neither the whole line it is turned from nor a stretch of it as long
//!   either side of the apex —
//!   `a_cone_bounded_by_nothing_but_its_apex_is_declined_by_its_face`. Found in
//!   review: nor one whose middle stands off the axis by less than the
//!   uncertainty the file declares —
//!   `a_cone_whose_stretch_has_its_middle_off_its_apex_by_less_than_the_file_declares_is_declined_by_its_face`;
//!   one clear of that lies on a nappe, which nothing closes, and is declined
//!   for that —
//!   `a_cone_whose_stretch_has_its_middle_clear_of_its_apex_is_placed_on_its_nappe_and_left_open`.
//!   Nor does the corner itself say more, off the apex by less than that —
//!   `a_cone_whose_one_corner_is_off_its_apex_by_less_than_the_file_declares_is_declined_by_its_face`;
//!   clear of it, it places the face on its nappe, left open the same —
//!   `a_cone_whose_one_corner_is_clear_of_its_apex_is_placed_on_its_nappe_and_left_open`
//! - surfaces of revolution, a trimmed circle whose middle falls on the axis
//!   stays declined where no corner of the face tells which of its two lobes it
//!   lies on —
//!   `a_spindle_turned_from_a_stretch_whose_middle_is_on_its_axis_is_declined_by_its_face`.
//!   Found in review: a middle off the axis by less than the uncertainty the
//!   file declares tells no more, the two lobes being two solids —
//!   `a_spindle_whose_stretch_has_its_middle_off_its_axis_by_less_than_the_file_declares_is_declined_by_its_face`;
//!   one clear of that, and of the kernel's tolerance, tells the lobe —
//!   `a_spindle_whose_stretch_has_its_middle_clear_of_its_axis_reads_on_the_lobe_that_middle_is_on`.
//!   Nor does a corner off the axis by less than the file declares, which is a
//!   rounding: the middle, or the way a whole circle's face faces, goes on
//!   telling the lobe —
//!   `a_spindle_whose_corners_are_off_its_axis_by_less_than_the_file_declares_keeps_its_lobe`;
//!   and the face is declined where the middle tells nothing either —
//!   `a_spindle_whose_corners_and_middle_are_off_its_axis_by_less_than_the_file_declares_is_declined_by_its_face`.
//!   A corner clear of the axis tells the lobe, whatever the middle does —
//!   `a_spindle_whose_corners_are_clear_of_its_axis_reads_on_the_lobe_they_are_on`
//! - a whole circle crossing its axis stays read by the rule this project chose,
//!   on the lobe the face faces out of — no test: the rule does not change, and
//!   #1198 holds it in
//!   `a_part_other_cad_programs_wrote_reads_from_step.rs`, on
//!   `a_spindle_turned_from_its_tube_whole_or_trimmed_to_its_lobe_reads_exact`

mod step_reader;

use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

use larissa_solid::Declined;
use larissa_solid::step::{self, Unread};
use step_reader::hand_written::Angle;
use step_reader::held::{
    alone, declaring, declined_for, encloses, instances, is_sound,
    its_first_trim_over_a_surface_curve, read_with_its_first_trim_broken, told,
};
use step_reader::trimmed_curves::{
    By, Counted, Edges, Tip, Trimmed, Walls, a_pin_turned_from_trimmed_curves, a_plate,
    started_for_nothing,
};
use step_reader::unread_sweeps::{
    Cone, a_cone_cornered_off_its_apex, a_cone_turned_from_its_side,
    a_spindle_cornered_off_its_apexes, a_spindle_turned_from_a_stretch_across_an_apex,
    an_elliptic_post,
};

const WAYS: [bool; 2] = [true, false];
const COUNTINGS: [Counted; 2] = [Counted::FromItsFirstTrim, Counted::AlongTheCurveUnderneath];

/// The writings of a trim of a line or of a circle.
const TRIMS: [By; 3] = [
    By::Points,
    By::Parameters(Counted::FromItsFirstTrim),
    By::Both(Counted::FromItsFirstTrim),
];

/// The writings of a trim of a trimmed curve that a sweep of it reads.
const TOLD_BY_POINTS: [By; 2] = [By::Points, By::Both(Counted::FromItsFirstTrim)];

const PLAIN: [Trimmed; 1] = [Trimmed {
    with: true,
    by: By::Points,
}];

/// How many trimmed curves, each trimming the next, are followed down to the
/// curve underneath.
const FOLLOWED: usize = 17;

/// An uncertainty a file declares, as written, and how far off an axis a point
/// may stand in that file: too near to tell a side of it, by that uncertainty
/// or by the kernel's own tolerance, or clear of both.
struct Declared {
    uncertainty: &'static str,
    too_near: [f64; 2],
    clear: [f64; 2],
}

const DECLARED: [Declared; 3] = [
    Declared {
        uncertainty: "1.E-10",
        too_near: [2e-10, 1e-9],
        clear: [1e-7, 1e-1],
    },
    Declared {
        uncertainty: "1.E-07",
        too_near: [1e-9, 5e-8],
        clear: [2e-7, 1e-1],
    },
    Declared {
        uncertainty: "1.E-03",
        too_near: [1e-6, 5e-4],
        clear: [2e-3, 1e-1],
    },
];

/// A solid two of whose surfaces, or two kinds of them, are swept from trimmed
/// curves, each trimmed by a chain of its own.
struct Swept {
    what: &'static str,
    keyword: &'static str,
    faces: usize,
    volume: f64,
    /// The file, the surface each chain is first used for being the first
    /// swept one of the file and the second.
    written: fn([&[Trimmed]; 2]) -> String,
}

fn raised([flat, round]: [&[Trimmed]; 2], unit: Angle) -> String {
    a_plate(Edges::Whole, Walls::Raised { flat, round }, unit)
}

/// The plate 10 thick over 30 by 20 and half a disc of radius 10, its two
/// quarter rounds on one cylinder one face.
fn plates() -> [Swept; 2] {
    let plate = |what, written| Swept {
        what,
        keyword: "SURFACE_OF_LINEAR_EXTRUSION",
        faces: 6,
        volume: (600.0 + 50.0 * PI) * 10.0,
        written,
    };
    [
        plate("a plate", |chains| raised(chains, Angle::Radian)),
        plate("a plate in degrees", |chains| raised(chains, Angle::Degree)),
    ]
}

/// The pin 10 high of radius 5, under half a ball or a cone 5 high.
fn pins() -> [Swept; 2] {
    let pin = |what, tip, written| Swept {
        what,
        keyword: "SURFACE_OF_REVOLUTION",
        faces: 3,
        volume: 250.0 * PI + tip,
        written,
    };
    [
        pin("a pin with a round tip", 250.0 * PI / 3.0, |chains| {
            a_pin_turned_from_trimmed_curves(Tip::Round, chains)
        }),
        pin("a pin with a pointed tip", 125.0 * PI / 3.0, |chains| {
            a_pin_turned_from_trimmed_curves(Tip::Pointed, chains)
        }),
    ]
}

/// Every trim of a line or of a circle, trimmed again by each of `outer`.
fn trimmed_twice(outer: &[By]) -> Vec<[Trimmed; 2]> {
    let either_way = |by: By| WAYS.map(|with| Trimmed { with, by });
    let inner = TRIMS.into_iter().flat_map(either_way);
    inner
        .flat_map(|inner| {
            (outer.iter())
                .flat_map(move |&by| either_way(by))
                .map(move |outer| [inner, outer])
        })
        .collect()
}

/// Every curve trimmed three times, first by points, then by parameters alone
/// and last by each of `outer`.
fn trimmed_three_times(outer: &[By]) -> Vec<[Trimmed; 3]> {
    let by_parameters = trimmed_twice(&COUNTINGS.map(By::Parameters)).into_iter();
    by_parameters
        .filter(|[inner, _]| matches!(inner.by, By::Points))
        .flat_map(|[inner, middle]| {
            (outer.iter())
                .flat_map(|&by| WAYS.map(|with| Trimmed { with, by }))
                .map(move |outer| [inner, middle, outer])
        })
        .collect()
}

fn reads_exact(solid: &Swept, chain: &[Trimmed]) {
    let what = format!("{}, swept from curves trimmed {chain:?}", solid.what);

    let read = alone(&what, &(solid.written)([chain, chain]));

    is_sound(&what, &read, solid.faces, solid.volume);
}

/// What each solid is answered by other than `expected` says, with how many of
/// `chains` it is for and the first of them: each of the solid's two chains is
/// one of those in turn, the other curve being trimmed once.
fn answered_otherwise(
    chains: &[Vec<Trimmed>],
    expected: impl Fn(&str, usize, &str) -> Vec<Unread>,
) -> Vec<String> {
    let mut wrong: BTreeMap<String, (usize, &[Trimmed])> = BTreeMap::new();
    for solid in plates().iter().chain(&pins()) {
        for chain in chains {
            for (rank, pair) in [[&chain[..], &PLAIN], [&PLAIN, &chain[..]]]
                .into_iter()
                .enumerate()
            {
                let text = (solid.written)(pair);
                let surface = instances(&text, solid.keyword)[rank];
                let answered = step::read(&text, 1.0);

                let named = expected(&text, surface, solid.keyword);
                if !matches!(&answered, Err(unread) if named.contains(unread)) {
                    let answer = format!(
                        "{} of {:.1} mm³, its sweep {rank}: {}",
                        solid.what,
                        solid.volume,
                        told(&answered)
                    );
                    wrong.entry(answer).or_insert((0, chain)).0 += 1;
                }
            }
        }
    }
    (wrong.into_iter())
        .map(|(answer, (times, first))| format!("{answer}, {times} times, the first on {first:?}"))
        .collect()
}

#[test]
fn a_wall_raised_from_a_trimmed_curve_of_a_trimmed_curve_reads_exact() {
    for chain in trimmed_twice(&TOLD_BY_POINTS) {
        for plate in plates() {
            reads_exact(&plate, &chain);
        }
    }
}

#[test]
fn a_pin_turned_from_trimmed_curves_of_trimmed_curves_reads_exact() {
    for chain in trimmed_twice(&TOLD_BY_POINTS) {
        for pin in pins() {
            reads_exact(&pin, &chain);
        }
    }
}

#[test]
fn a_curve_trimmed_three_times_is_swept_where_its_outermost_trims_carry_points() {
    for chain in trimmed_three_times(&[By::Points]) {
        for solid in plates().iter().chain(&pins()) {
            reads_exact(solid, &chain);
        }
    }
}

/// Every curve trimmed three times, first by points, then by points and
/// parameters counted along the curve underneath, and last by `outer`.
fn between_counted_underneath(outer: By) -> Vec<Vec<Trimmed>> {
    let either_way = |by: By| WAYS.map(|with| Trimmed { with, by });
    let middle = either_way(By::Both(Counted::AlongTheCurveUnderneath));
    (either_way(By::Points).into_iter())
        .flat_map(|inner| middle.map(|middle| [inner, middle]))
        .flat_map(|[inner, middle]| either_way(outer).map(|outer| vec![inner, middle, outer]))
        .collect()
}

#[test]
fn a_sweep_whose_middle_start_is_used_by_nothing_reads_however_it_is_counted() {
    for chain in between_counted_underneath(By::Points) {
        for solid in plates().iter().chain(&pins()) {
            reads_exact(solid, &chain);
        }
    }
}

/// The answers that decline a file for a trim off its point, by any of its
/// trimmed curves.
fn malformed_by_a_trimmed_curve(text: &str) -> Vec<Unread> {
    (instances(text, "TRIMMED_CURVE").into_iter())
        .map(|curve| Unread::Malformed {
            entity: Some(curve),
        })
        .collect()
}

#[test]
fn a_sweep_whose_middle_start_is_used_and_lands_off_its_point_is_declined_as_malformed() {
    let chains = between_counted_underneath(By::Both(Counted::FromItsFirstTrim));

    let wrong = answered_otherwise(&chains, |text, _, _| malformed_by_a_trimmed_curve(text));

    assert!(
        wrong.is_empty(),
        "sweeps of curves the middle one of which starts off its point, not declined by one of \
         them:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_sweep_over_a_trimmed_curve_whose_start_is_broken_is_declined_for_it_though_nothing_uses_it() {
    let mut wrong = Vec::new();
    for (chain, rank) in started_for_nothing() {
        for solid in plates().iter().chain(&pins()) {
            let text = (solid.written)([&chain, &chain]);
            let nested = instances(&text, "TRIMMED_CURVE");
            for curve in [nested[rank], nested[chain.len() + rank]] {
                wrong.extend(
                    (read_with_its_first_trim_broken(&text, curve).into_iter())
                        .map(|answer| format!("{}: {answer}", solid.what)),
                );
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "sweeps over a curve whose first trim is broken, not declined for it, {} of them, first:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(14)].join("\n")
    );
}

/// `deep` trimmed curves, each trimming the one before it, some run its way and
/// some against it.
fn nested(deep: usize) -> Vec<Trimmed> {
    (0..deep)
        .map(|rank| Trimmed {
            with: rank % 3 > 0,
            by: By::Both(Counted::FromItsFirstTrim),
        })
        .collect()
}

#[test]
fn a_sweep_of_trimmed_curves_nested_to_the_bound_reads_and_one_deeper_is_declined_by_its_face() {
    for solid in plates().iter().chain(&pins()) {
        reads_exact(solid, &nested(FOLLOWED));
    }

    let wrong = answered_otherwise(&[nested(FOLLOWED + 1)], |text, surface, keyword| {
        vec![declined_for(text, surface, keyword)]
    });

    assert!(
        wrong.is_empty(),
        "sweeps of curves trimmed once more than is followed, not declined by their face:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_sweep_of_a_trimmed_curve_trimmed_by_a_parameter_alone_is_declined_by_its_face() {
    let told_by_a_parameter: Vec<By> = (COUNTINGS.into_iter())
        .flat_map(|counted| {
            [
                By::Parameters(counted),
                By::PointThenParameter(counted),
                By::ParameterThenPoint(counted),
            ]
        })
        .collect();
    let twice = trimmed_twice(&told_by_a_parameter).into_iter();
    let thrice = trimmed_three_times(&COUNTINGS.map(By::Parameters)).into_iter();
    let chains: Vec<Vec<Trimmed>> = (twice.map(|chain| chain.to_vec()))
        .chain(thrice.map(|chain| chain.to_vec()))
        .collect();

    let wrong = answered_otherwise(&chains, |text, surface, keyword| {
        vec![declined_for(text, surface, keyword)]
    });

    assert!(
        wrong.is_empty(),
        "sweeps of curves trimmed by a parameter alone, not declined by their face:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_sweep_whose_parameters_are_counted_otherwise_than_its_points_say_is_declined_as_malformed() {
    let chains: Vec<Vec<Trimmed>> = (trimmed_twice(&[By::Both(Counted::AlongTheCurveUnderneath)])
        .into_iter())
    .map(|chain| chain.to_vec())
    .collect();

    let wrong = answered_otherwise(&chains, |text, _, _| malformed_by_a_trimmed_curve(text));

    assert!(
        wrong.is_empty(),
        "sweeps of curves whose trims disagree, not declined by one of them:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_wall_raised_from_a_trimmed_curve_over_a_surface_curve_is_declined_by_its_face() {
    let chains = trimmed_twice(&TOLD_BY_POINTS);
    let chains = std::iter::once(&PLAIN[..]).chain(chains.iter().map(|chain| &chain[..]));
    for chain in chains {
        for plate in plates() {
            let text = its_first_trim_over_a_surface_curve(&(plate.written)([chain, chain]));
            let wall = instances(&text, plate.keyword)[0];

            let unread = step::read(&text, 1.0).err();

            assert_eq!(
                unread,
                Some(declined_for(&text, wall, plate.keyword)),
                "{}, its first wall raised from a curve on a surface trimmed {chain:?}",
                plate.what
            );
        }
    }
}

#[test]
fn an_offset_of_an_elliptic_wall_is_declined_by_its_face() {
    let plain = alone("an elliptic post", &an_elliptic_post(None));
    is_sound("an elliptic post", &plain, 3, 150.0 * PI);
    for off in [1.0, -1.0] {
        let text = an_elliptic_post(Some(off));
        let wall = instances(&text, "OFFSET_SURFACE")[0];

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(declined_for(&text, wall, "OFFSET_SURFACE")),
            "an elliptic post whose wall is offset by {off}"
        );
    }
}

#[test]
fn a_ground_turned_from_a_line_reaching_both_sides_of_its_axis_is_declined_by_its_face() {
    let plain = alone("a cone", &a_cone_turned_from_its_side(Cone::Plain));
    is_sound("a cone", &plain, 2, 12.0 * PI);
    for ground in [
        Cone::GroundOfAWholeLine,
        Cone::GroundOfAStretchAcrossTheAxis { beside: 0.0 },
    ] {
        let text = a_cone_turned_from_its_side(ground);
        let turned = instances(&text, "SURFACE_OF_REVOLUTION");
        assert_eq!(
            turned.len(),
            2,
            "{ground:?}: its side and its ground turned"
        );

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(declined_for(&text, turned[1], "SURFACE_OF_REVOLUTION")),
            "{ground:?}"
        );
    }
}

#[test]
fn a_cone_bounded_by_nothing_but_its_apex_is_declined_by_its_face() {
    for turned in [
        Cone::SideOfItsApexAlone,
        Cone::SideOfAStretchAcrossItsApex { beside: 0.0 },
    ] {
        let text = a_cone_turned_from_its_side(turned);
        let side = instances(&text, "SURFACE_OF_REVOLUTION")[0];

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(declined_for(&text, side, "SURFACE_OF_REVOLUTION")),
            "a cone whose face's one corner is its apex, {turned:?}"
        );
    }
}

#[test]
fn a_spindle_turned_from_a_stretch_whose_middle_is_on_its_axis_is_declined_by_its_face() {
    for same_sense in WAYS {
        let text = a_spindle_turned_from_a_stretch_across_an_apex(0.0, same_sense);
        let turned = instances(&text, "SURFACE_OF_REVOLUTION")[0];

        let unread = step::read(&text, 1.0).err();

        assert_eq!(
            unread,
            Some(declined_for(&text, turned, "SURFACE_OF_REVOLUTION")),
            "a spindle bounded by its two apexes, facing as its surface does: {same_sense}; {}",
            told(&step::read(&text, 1.0))
        );
    }
}

/// What the files `written` with a stretch's middle too near the axis to tell a
/// side of it are answered by, where that is not the face on their first
/// surface of revolution declined.
fn told_a_side(what: &str, written: impl Fn(f64) -> String) -> Vec<String> {
    let mut wrong = Vec::new();
    for declared in DECLARED {
        let [near, far] = declared.too_near;
        let besides = [near, -near, far, -far];
        wrong.extend(told_a_side_declaring(what, &declared, &besides, &written));
    }
    wrong
}

/// The same of the files that declare one uncertainty, their stretch's middle
/// off the axis by each of `besides`.
fn told_a_side_declaring(
    what: &str,
    declared: &Declared,
    besides: &[f64],
    written: impl Fn(f64) -> String,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for &beside in besides {
        let text = declaring(&written(beside), declared.uncertainty);
        let turned = instances(&text, "SURFACE_OF_REVOLUTION")[0];
        let by_its_face = declined_for(&text, turned, "SURFACE_OF_REVOLUTION");

        let answered = step::read(&text, 1.0);

        if !matches!(&answered, Err(unread) if *unread == by_its_face) {
            wrong.push(format!(
                "{what}, its middle {beside:e} mm off the axis in a file declaring {}: {}",
                declared.uncertainty,
                told(&answered)
            ));
        }
    }
    wrong
}

#[test]
fn a_spindle_whose_stretch_has_its_middle_off_its_axis_by_less_than_the_file_declares_is_declined_by_its_face()
 {
    let wrong = WAYS.map(|same_sense| {
        let what = format!("a spindle facing as its surface does: {same_sense}");
        told_a_side(&what, |beside| {
            a_spindle_turned_from_a_stretch_across_an_apex(beside, same_sense)
        })
    });

    assert!(
        wrong.iter().all(Vec::is_empty),
        "of 363.2 mm³ by one lobe and 7.9 mm³ by the other, not declined by their face:\n{}",
        wrong.concat().join("\n")
    );
}

#[test]
fn a_cone_whose_stretch_has_its_middle_off_its_apex_by_less_than_the_file_declares_is_declined_by_its_face()
 {
    let wrong = told_a_side("a cone bounded by its apex alone", |beside| {
        a_cone_turned_from_its_side(Cone::SideOfAStretchAcrossItsApex { beside })
    });

    assert!(
        wrong.is_empty(),
        "on one nappe or on the other, not declined by their face:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_cone_whose_one_corner_is_off_its_apex_by_less_than_the_file_declares_is_declined_by_its_face()
{
    let mut wrong = Vec::new();
    for declared in DECLARED {
        for off in declared.too_near.into_iter().flat_map(|off| [off, -off]) {
            let whole = |_| a_cone_cornered_off_its_apex(Cone::SideOfItsApexAlone, off);
            let what = format!("a cone of a whole line, its corner {off:e} mm off its apex");
            wrong.extend(told_a_side_declaring(&what, &declared, &[0.0], whole));

            let stretch = |beside| {
                a_cone_cornered_off_its_apex(Cone::SideOfAStretchAcrossItsApex { beside }, off)
            };
            let what = format!("a cone of a stretch, its corner {off:e} mm off its apex");
            let besides = [0.0, off, -off];
            wrong.extend(told_a_side_declaring(&what, &declared, &besides, stretch));
        }
    }

    assert!(
        wrong.is_empty(),
        "on one nappe or on the other, not declined by their face, {} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_cone_whose_stretch_has_its_middle_clear_of_its_apex_is_placed_on_its_nappe_and_left_open() {
    for declared in DECLARED {
        for beside in declared.clear.into_iter().flat_map(|off| [off, -off]) {
            let cone = Cone::SideOfAStretchAcrossItsApex { beside };
            let text = declaring(&a_cone_turned_from_its_side(cone), declared.uncertainty);

            let answered = step::read(&text, 1.0);

            assert!(
                answered.as_ref().err() == Some(&Unread::Declined(Declined::Unverified)),
                "{cone:?}, declaring {}: {}",
                declared.uncertainty,
                told(&answered)
            );
        }
    }
}

#[test]
fn a_cone_whose_one_corner_is_clear_of_its_apex_is_placed_on_its_nappe_and_left_open() {
    for declared in DECLARED {
        for off in declared.clear.into_iter().flat_map(|off| [off, -off]) {
            for cone in [
                Cone::SideOfItsApexAlone,
                Cone::SideOfAStretchAcrossItsApex { beside: 0.0 },
            ] {
                let text = a_cone_cornered_off_its_apex(cone, off);

                let answered = step::read(&declaring(&text, declared.uncertainty), 1.0);

                assert!(
                    answered.as_ref().err() == Some(&Unread::Declined(Declined::Unverified)),
                    "{cone:?}, its corner {off:e} mm off its apex, declaring {}: {}",
                    declared.uncertainty,
                    told(&answered)
                );
            }
        }
    }
}

#[test]
fn a_ground_turned_from_a_stretch_whose_middle_is_clear_of_its_axis_reads() {
    for declared in DECLARED {
        for off in declared.clear {
            let ground = Cone::GroundOfAStretchAcrossTheAxis { beside: -off };
            let what = format!("{ground:?}, declaring {}", declared.uncertainty);
            let text = declaring(&a_cone_turned_from_its_side(ground), declared.uncertainty);

            is_sound(&what, &alone(&what, &text), 2, 12.0 * PI);
        }
    }
}

/// The volumes a circle of radius 3 about a point 2 off an axis turns into: by
/// what of it stands on its centre's side of the axis, and by what stands
/// across.
fn lobes() -> [f64; 2] {
    let half = (2.0f64 / 3.0).acos();
    let across = 9.0 * (half - half.sin() * half.cos());
    let moment = 18.0 * half.sin().powi(3);
    [
        TAU * (2.0 * (9.0 * PI - across) + moment),
        TAU * (moment - 2.0 * across),
    ]
}

#[test]
fn a_spindle_whose_stretch_has_its_middle_clear_of_its_axis_reads_on_the_lobe_that_middle_is_on() {
    let [outer, inner] = lobes();
    for declared in DECLARED {
        for off in declared.clear {
            for (beside, same_sense, volume) in [(off, true, outer), (-off, false, inner)] {
                let what = format!(
                    "a spindle whose stretch has its middle {beside:e} mm off the axis, declaring {}",
                    declared.uncertainty
                );
                let written = |same_sense: bool| {
                    let text = a_spindle_turned_from_a_stretch_across_an_apex(beside, same_sense);
                    declaring(&text, declared.uncertainty)
                };

                is_sound(&what, &alone(&what, &written(same_sense)), 1, volume);

                let turned_in = written(!same_sense);
                assert_eq!(
                    step::read(&turned_in, 1.0).err(),
                    Some(Unread::FaceInsideOut {
                        face: instances(&turned_in, "ADVANCED_FACE")[0]
                    }),
                    "{what}, its face turned the other way"
                );
            }
        }
    }
}

/// Where a spindle's corners stand `off` its axis, by how much aside of it and
/// how much past its apexes: nearer the outer lobe, and nearer the inner one.
fn aside(off: f64) -> [[f64; 2]; 2] {
    [[off, 0.0], [off, -off]]
}

#[test]
fn a_spindle_whose_corners_are_off_its_axis_by_less_than_the_file_declares_keeps_its_lobe() {
    let [outer, inner] = lobes();
    let mut wrong = Vec::new();
    for declared in DECLARED {
        let clear = declared.clear[0];
        let told_by = [
            (Some(clear), true, outer),
            (Some(-clear), false, inner),
            (None, true, outer),
            (None, false, inner),
        ];
        for corners in declared.too_near.into_iter().flat_map(aside) {
            for (beside, same_sense, volume) in told_by {
                let turned = match beside {
                    Some(beside) => format!("a stretch with its middle {beside:e} mm off the axis"),
                    None => "a whole circle".to_owned(),
                };
                let what = format!(
                    "a spindle of {volume:.1} mm³ turned from {turned}, its corners off by \
                     {corners:?}, declaring {}",
                    declared.uncertainty
                );
                let text = a_spindle_cornered_off_its_apexes(beside, same_sense, corners);

                match step::read(&declaring(&text, declared.uncertainty), 1.0) {
                    Ok(read) if read.len() == 1 => is_sound(&what, &read[0], 1, volume),
                    answered => wrong.push(format!("{what}: {}", told(&answered))),
                }
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "spindles whose stretch, or whose face, tells the lobe, not read, {} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_spindle_whose_corners_and_middle_are_off_its_axis_by_less_than_the_file_declares_is_declined_by_its_face()
 {
    let mut wrong = Vec::new();
    for declared in DECLARED {
        for off in declared.too_near {
            for corners in aside(off) {
                for same_sense in WAYS {
                    let what = format!(
                        "a spindle facing as its surface does: {same_sense}, its corners off by \
                         {corners:?}"
                    );
                    let written = |beside| {
                        a_spindle_cornered_off_its_apexes(Some(beside), same_sense, corners)
                    };
                    let besides = [0.0, off, -off];
                    wrong.extend(told_a_side_declaring(&what, &declared, &besides, written));
                }
            }
        }
    }

    assert!(
        wrong.is_empty(),
        "of 363.2 mm³ by one lobe and 7.9 mm³ by the other, not declined by their face, {} of \
         them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_spindle_whose_corners_are_clear_of_its_axis_reads_on_the_lobe_they_are_on() {
    let [outer, inner] = lobes();
    for declared in DECLARED {
        for off in declared.clear {
            for (center, same_sense, volume) in [(2.0, true, outer), (-2.0, false, inner)] {
                let height = (9.0 - (off - center) * (off - center)).sqrt();
                let corners = [off, height - 5f64.sqrt()];
                let across = -off.copysign(center);
                for beside in [Some(0.0), Some(across), None] {
                    let what = format!(
                        "a spindle with its corners {off:e} mm off its axis, on its lobe of \
                         {volume:.1} mm³, its stretch's middle {beside:?}, declaring {}",
                        declared.uncertainty
                    );
                    let text = a_spindle_cornered_off_its_apexes(beside, same_sense, corners);

                    let read = alone(&what, &declaring(&text, declared.uncertainty));

                    encloses(&what, &read, volume);
                }
            }
        }
    }
}
