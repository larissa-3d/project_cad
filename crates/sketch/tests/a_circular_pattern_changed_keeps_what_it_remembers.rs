//! What a circular pattern remembers of its copies, through one change and
//! the next: what was deleted by hand, how a corner is cut on every copy, what
//! a symmetry took along, and what stands on a point a copy left.
//!
//! Closes #931 — the mutants the new code of the sketch let live.
//! - a copy deleted by hand stays deleted when the pattern is changed twice in
//!   a row, is not listed twice, and the end it left is remembered —
//!   `a_copy_deleted_by_hand_stays_deleted_through_two_changes_in_a_row`,
//!   `the_end_a_deleted_copy_left_is_remembered_and_shared_by_an_original_added_later`
//! - corners cut on the originals are cut on every copy, in the same ranks, each
//!   with its own values, not doubled when the pattern is changed; a cut taken
//!   off a copy by hand stays off, even once the original is cut again —
//!   `the_cuts_of_the_copies_keep_their_ranks_and_are_not_doubled`,
//!   `each_corner_is_cut_on_a_copy_as_it_is_on_the_original_whatever_the_change`,
//!   `two_cuts_standing_at_one_point_are_each_kept_for_their_own_pair_of_sides`,
//!   `a_cut_taken_off_a_copy_stays_off_even_once_the_original_is_cut_again`
//! - the corners cut in one gesture keep a group of their own on each copy, two
//!   gestures two groups —
//!   `the_corners_cut_in_one_gesture_keep_a_group_of_their_own_on_each_copy`,
//!   `two_gestures_keep_two_groups_on_a_copy_as_they_were_on_the_original`
//! - the original's cut taken off has its copies' go; one whose copy was
//!   trimmed by hand keeps it —
//!   `an_original_s_cut_taken_off_takes_its_copies_cuts_with_it`,
//!   `a_cut_whose_copy_was_trimmed_by_hand_is_kept_on_the_piece_left`
//! - an original cut with its sides the other way round is still recognised,
//!   and what hangs on the cut follows —
//!   `a_cut_with_its_sides_swapped_is_swapped_on_the_copies_and_what_hangs_on_it_follows`
//! - dropping a copy takes the twin a symmetry gave it, never an original nor
//!   another copy of the pattern, nor one that was an original —
//!   `a_dropped_copy_takes_the_twin_a_symmetry_gave_it`,
//!   `a_dropped_copy_leaves_an_original_that_is_its_twin`,
//!   `a_dropped_copy_leaves_another_copy_that_is_its_twin`,
//!   `a_dropped_copy_leaves_a_twin_that_was_an_original_once`
//! - an ellipse copy trimmed by hand, then dropped or made whole again, leaves
//!   no lone end point —
//!   `an_ellipse_copy_made_whole_again_leaves_no_lone_end_point_behind`,
//!   `an_ellipse_copy_trimmed_by_hand_and_dropped_leaves_no_end_point_behind`
//! - a point a deleted copy left is moved by a change of step only when nothing
//!   stands on it —
//!   `a_point_a_deleted_copy_left_with_something_standing_on_it_is_not_moved_by_a_change_of_step`,
//!   `a_point_a_deleted_copy_left_with_nothing_on_it_follows_a_change_of_step`
//! - a pattern whose centre was erased, or is a point its own copies stand on,
//!   lays nothing and leaves the drawing untouched —
//!   `a_pattern_about_a_centre_erased_lays_nothing_and_leaves_the_drawing_untouched`,
//!   `a_pattern_about_a_point_its_own_copies_stand_on_lays_nothing_and_leaves_the_drawing_untouched`
//! - is_drawn is false past the end and on an erased element of each kind —
//!   `an_element_past_the_end_or_erased_is_not_drawn`

use glam::DVec2;
use larissa_sketch::{
    Chamfer, ChosenAxis, CircleId, CircleSymmetry, Constraint, CornerCutId, CutPoint, CutShape,
    Element, LaidPattern, PointId, SegmentId, Sketch, SketchAxis, WorkPlane,
};

fn a_centre() -> (Sketch, PointId) {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let centre = sketch.add_point(DVec2::ZERO);
    (sketch, centre)
}

fn a_trait(sketch: &mut Sketch, from: DVec2, to: DVec2) -> SegmentId {
    let from = sketch.add_point(from);
    let to = sketch.add_point(to);
    sketch.add_segment(from, to)
}

fn live_traits(sketch: &Sketch) -> usize {
    sketch.live_segments().count()
}

#[test]
fn a_copy_deleted_by_hand_stays_deleted_through_two_changes_in_a_row() {
    let (mut sketch, centre) = a_centre();
    let first = Element::Segment(a_trait(
        &mut sketch,
        DVec2::new(10.0, 0.0),
        DVec2::new(20.0, 0.0),
    ));
    let second = Element::Segment(a_trait(
        &mut sketch,
        DVec2::new(10.0, 5.0),
        DVec2::new(20.0, 5.0),
    ));
    let held = [first, second];
    let laid = sketch
        .lay_pattern(&held, centre, 60.0, 4)
        .expect("a pattern");
    let deleted = laid
        .copies()
        .nth(2)
        .expect("the first's copy, a half turn round");
    sketch.erase(deleted);
    assert_eq!(live_traits(&sketch), 7);

    let once = sketch
        .change_pattern(&laid, &held, centre, 60.0, 5)
        .expect("a change");
    let twice = sketch
        .change_pattern(&once.laid, &held, centre, 60.0, 6)
        .expect("a change");

    assert!(!sketch.is_drawn(deleted), "it stays deleted");
    assert_eq!(
        live_traits(&sketch),
        11,
        "two originals, ten copies, one gone"
    );
    assert_eq!(
        twice.laid.copies().count(),
        10,
        "a copy remembered once is listed once"
    );
}

#[test]
fn the_end_a_deleted_copy_left_is_remembered_and_shared_by_an_original_added_later() {
    let (mut sketch, centre) = a_centre();
    let first = sketch.add_point(DVec2::new(10.0, 0.0));
    let corner = sketch.add_point(DVec2::new(20.0, 0.0));
    let original = Element::Segment(sketch.add_segment(first, corner));
    let laid = sketch
        .lay_pattern(&[original], centre, 60.0, 4)
        .expect("a pattern");
    let deleted = laid.copies().next().expect("a copy");
    let Element::Segment(deleted_id) = deleted else {
        panic!("a trait");
    };
    let end = sketch.segments()[deleted_id.0].end;
    let held_by = a_trait_from(&mut sketch, end, DVec2::new(40.0, 40.0));
    sketch.erase(deleted);
    assert!(
        sketch.is_drawn(Element::Point(end)),
        "something stands on it"
    );
    let once = sketch
        .change_pattern(&laid, &[original], centre, 60.0, 4)
        .expect("a change");
    let beyond = sketch.add_point(DVec2::new(20.0, 6.0));
    let next = Element::Segment(sketch.add_segment(corner, beyond));
    let places = |sketch: &Sketch| {
        let at = sketch.point(end);
        sketch
            .live_points()
            .filter(|(_, place)| place.distance(at) < 1e-6)
            .count()
    };

    sketch
        .change_pattern(&once.laid, &[original, next], centre, 60.0, 4)
        .expect("a change");

    assert_eq!(
        places(&sketch),
        1,
        "the copy of the next trait starts on the end left"
    );
    assert!(sketch.is_drawn(Element::Segment(held_by)));
}

fn a_trait_from(sketch: &mut Sketch, from: PointId, to: DVec2) -> SegmentId {
    let to = sketch.add_point(to);
    sketch.add_segment(from, to)
}

const FILLET: CutShape = CutShape::Fillet { radius: 1.0 };

/// Two traits meeting at a corner, a fillet on it, and a pattern of both laid
/// about the origin.
struct Corner {
    sketch: Sketch,
    centre: PointId,
    of: Vec<Element>,
    corner: PointId,
    sides: [SegmentId; 2],
    laid: LaidPattern,
}

fn a_cut_corner(count: usize) -> Corner {
    let (mut sketch, centre) = a_centre();
    let near = sketch.add_point(DVec2::new(10.0, 0.0));
    let corner = sketch.add_point(DVec2::new(20.0, 0.0));
    let far = sketch.add_point(DVec2::new(20.0, 6.0));
    let sides = [
        sketch.add_segment(near, corner),
        sketch.add_segment(corner, far),
    ];
    let group = sketch.fresh_cut_group();
    sketch
        .cut_corner_at(corner, sides[0], sides[1], FILLET, false, group)
        .expect("a cut");
    let of: Vec<Element> = sides.iter().map(|side| Element::Segment(*side)).collect();
    let laid = sketch
        .lay_pattern(&of, centre, 60.0, count)
        .expect("a pattern");
    Corner {
        sketch,
        centre,
        of,
        corner,
        sides,
        laid,
    }
}

impl Corner {
    fn change_to(&mut self, count: usize) {
        let changed = self
            .sketch
            .change_pattern(&self.laid, &self.of, self.centre, 60.0, count)
            .expect("a change");
        self.laid = changed.laid;
    }

    fn live_cuts(&self) -> Vec<CornerCutId> {
        self.sketch.live_corner_cuts().map(|(id, _)| id).collect()
    }
}

#[test]
fn the_cuts_of_the_copies_keep_their_ranks_and_are_not_doubled() {
    let mut cut = a_cut_corner(4);
    assert_eq!(cut.live_cuts().len(), 4);
    let had = cut.live_cuts();

    cut.change_to(4);
    assert_eq!(cut.live_cuts(), had, "the same cuts, in the same ranks");
    assert_eq!(cut.sketch.corner_cuts().len(), 4, "none laid again");

    cut.change_to(6);
    assert_eq!(cut.live_cuts().len(), 6);
    assert_eq!(&cut.live_cuts()[..4], &had[..]);
    assert_eq!(cut.sketch.corner_cuts().len(), 6, "two more, and no more");
    for (_, live) in cut.sketch.live_corner_cuts() {
        assert_eq!(live.shape, FILLET);
    }
}

#[test]
fn a_cut_taken_off_a_copy_stays_off_even_once_the_original_is_cut_again() {
    let mut cut = a_cut_corner(4);
    let off = cut.live_cuts()[2];
    assert!(cut.sketch.take_cut_off(off));

    cut.change_to(4);
    assert!(cut.sketch.is_erased_cut(off), "it stays off");
    assert_eq!(cut.live_cuts().len(), 3);

    let group = cut.sketch.fresh_cut_group();
    cut.sketch
        .cut_corner_at(
            cut.corner,
            cut.sides[0],
            cut.sides[1],
            CutShape::Fillet { radius: 2.0 },
            false,
            group,
        )
        .expect("the corner is cut again");
    cut.change_to(4);

    assert!(cut.sketch.is_erased_cut(off), "still off");
    assert_eq!(
        cut.sketch.corner_cuts()[off.0].shape,
        FILLET,
        "and what it was is not written over"
    );
    assert_eq!(cut.live_cuts().len(), 3);
    assert!(
        cut.sketch
            .live_corner_cuts()
            .all(|(_, live)| live.shape == CutShape::Fillet { radius: 2.0 }),
        "the others took the original's new value"
    );
}

/// Three traits in a chain, a fillet of radius 1 at the first corner and of
/// radius 2 at the second, cut in one gesture or in two.
fn a_chain_cut_twice(one_gesture: bool) -> Corner {
    let (mut sketch, centre) = a_centre();
    let points: Vec<PointId> = [(10.0, 0.0), (20.0, 0.0), (20.0, 6.0), (30.0, 6.0)]
        .iter()
        .map(|(x, y)| sketch.add_point(DVec2::new(*x, *y)))
        .collect();
    let traits: Vec<SegmentId> = points
        .windows(2)
        .map(|ends| sketch.add_segment(ends[0], ends[1]))
        .collect();
    let group = sketch.fresh_cut_group();
    sketch
        .cut_corner_at(
            points[1],
            traits[0],
            traits[1],
            CutShape::Fillet { radius: 1.0 },
            false,
            group,
        )
        .expect("a cut");
    let second_group = if one_gesture { group } else { group + 1 };
    sketch
        .cut_corner_at(
            points[2],
            traits[1],
            traits[2],
            CutShape::Fillet { radius: 2.0 },
            false,
            second_group,
        )
        .expect("a cut");
    let of: Vec<Element> = traits.iter().map(|id| Element::Segment(*id)).collect();
    let laid = sketch.lay_pattern(&of, centre, 60.0, 4).expect("a pattern");
    Corner {
        sketch,
        centre,
        of,
        corner: points[1],
        sides: [traits[0], traits[1]],
        laid,
    }
}

fn the_radii(corner: &Corner) -> Vec<f64> {
    corner
        .sketch
        .live_corner_cuts()
        .map(|(_, cut)| match cut.shape {
            CutShape::Fillet { radius } => radius,
            CutShape::Chamfer(_) => panic!("a fillet"),
        })
        .collect()
}

#[test]
fn each_corner_is_cut_on_a_copy_as_it_is_on_the_original_whatever_the_change() {
    let mut chain = a_chain_cut_twice(false);
    let alternating = |ranks: usize| -> Vec<f64> { (0..ranks).flat_map(|_| [1.0, 2.0]).collect() };
    assert_eq!(the_radii(&chain), alternating(4));

    chain.change_to(4);
    assert_eq!(the_radii(&chain), alternating(4));
    chain.change_to(6);
    assert_eq!(the_radii(&chain), alternating(6));
    chain.change_to(2);
    assert_eq!(the_radii(&chain), alternating(2));
}

#[test]
fn the_corners_cut_in_one_gesture_keep_a_group_of_their_own_on_each_copy() {
    let mut chain = a_chain_cut_twice(true);
    let groups = |chain: &Corner| -> Vec<usize> {
        chain
            .sketch
            .live_corner_cuts()
            .map(|(_, cut)| cut.group)
            .collect()
    };
    let one_per_rank = |groups: &[usize]| -> Vec<usize> {
        groups
            .chunks(2)
            .map(|pair| {
                assert_eq!(pair[0], pair[1], "one gesture, one group: {groups:?}");
                pair[0]
            })
            .collect()
    };
    let ranks = one_per_rank(&groups(&chain));
    assert_eq!(ranks.len(), 4);
    for (at, group) in ranks.iter().enumerate() {
        assert!(
            ranks.iter().skip(at + 1).all(|other| other != group),
            "each rank has a group of its own, the originals' included: {ranks:?}"
        );
    }

    chain.change_to(5);

    let now = one_per_rank(&groups(&chain));
    assert_eq!(
        &now[..4],
        &ranks[..],
        "the copies already laid keep their group"
    );
    assert!(now[..4].iter().all(|group| *group != now[4]), "{now:?}");
}

#[test]
fn two_gestures_keep_two_groups_on_a_copy_as_they_were_on_the_original() {
    let mut chain = a_chain_cut_twice(false);
    let groups = |chain: &Corner| -> Vec<usize> {
        chain
            .sketch
            .live_corner_cuts()
            .map(|(_, cut)| cut.group)
            .collect()
    };
    let was = groups(&chain);
    for rank in was.chunks(2) {
        assert_ne!(rank[0], rank[1], "two gestures, two groups: {was:?}");
    }
    let mut all = was.clone();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), was.len(), "no two cuts share a group: {was:?}");

    chain.change_to(4);

    assert_eq!(groups(&chain), was, "each copy keeps the group it had");
}

#[test]
fn two_cuts_standing_at_one_point_are_each_kept_for_their_own_pair_of_sides() {
    let (mut sketch, centre) = a_centre();
    let at = sketch.add_point(DVec2::new(20.0, 0.0));
    let west = sketch.add_point(DVec2::new(10.0, 0.0));
    let north = sketch.add_point(DVec2::new(20.0, 10.0));
    let east = sketch.add_point(DVec2::new(30.0, 0.0));
    let traits = [west, north, east].map(|end| sketch.add_segment(at, end));
    let group = sketch.fresh_cut_group();
    for (sides, radius) in [([traits[0], traits[1]], 1.0), ([traits[1], traits[2]], 2.0)] {
        sketch
            .cut_corner_at(
                at,
                sides[0],
                sides[1],
                CutShape::Fillet { radius },
                false,
                group,
            )
            .expect("a cut");
    }
    let of: Vec<Element> = traits.iter().map(|id| Element::Segment(*id)).collect();
    let laid = sketch.lay_pattern(&of, centre, 60.0, 4).expect("a pattern");
    let mut star = Corner {
        sketch,
        centre,
        of,
        corner: at,
        sides: [traits[0], traits[1]],
        laid,
    };
    let alternating = |ranks: usize| -> Vec<f64> { (0..ranks).flat_map(|_| [1.0, 2.0]).collect() };
    assert_eq!(the_radii(&star), alternating(4));

    star.change_to(4);
    assert_eq!(the_radii(&star), alternating(4));
    star.change_to(5);

    assert_eq!(the_radii(&star), alternating(5));
    assert_eq!(star.sketch.corner_cuts().len(), 10, "none laid twice");
}

#[test]
fn an_original_s_cut_taken_off_takes_its_copies_cuts_with_it() {
    let mut chain = a_chain_cut_twice(false);
    let first_corner = chain.live_cuts()[0];
    assert!(chain.sketch.take_cut_off(first_corner));

    chain.change_to(4);

    assert_eq!(
        the_radii(&chain),
        vec![2.0; 4],
        "only the second corner is cut, on the original and its three copies"
    );
}

#[test]
fn a_cut_whose_copy_was_trimmed_by_hand_is_kept_on_the_piece_left() {
    let mut cut = a_cut_corner(4);
    let side = cut.laid.copies().next().expect("the first side's copy");
    let Element::Segment(trimmed) = side else {
        panic!("a trait");
    };
    let (start, end) = cut.sketch.endpoints(trimmed);
    let from = cut.sketch.add_point(start + (end - start) * 0.3);
    let to = cut.sketch.add_point(start + (end - start) * 0.6);
    cut.sketch.trim(trimmed, from, to).expect("a trim");
    assert!(!cut.sketch.is_drawn(side), "the side is no copy any more");
    let had = cut.live_cuts();
    assert_eq!(had.len(), 4, "the cut went to the piece at the corner");

    cut.change_to(4);

    assert_eq!(cut.live_cuts(), had, "the cut stays where the hand left it");
}

#[test]
fn a_cut_with_its_sides_swapped_is_swapped_on_the_copies_and_what_hangs_on_it_follows() {
    let (mut sketch, centre) = a_centre();
    let near = sketch.add_point(DVec2::new(10.0, 0.0));
    let corner = sketch.add_point(DVec2::new(20.0, 0.0));
    let far = sketch.add_point(DVec2::new(20.0, 6.0));
    let sides = [
        sketch.add_segment(near, corner),
        sketch.add_segment(corner, far),
    ];
    let sided = CutShape::Chamfer(Chamfer::Sided {
        first: 1.0,
        second: 2.0,
    });
    let group = sketch.fresh_cut_group();
    sketch
        .cut_corner_at(corner, sides[0], sides[1], sided, false, group)
        .expect("a cut");
    let of: Vec<Element> = sides.iter().map(|side| Element::Segment(*side)).collect();
    let laid = sketch.lay_pattern(&of, centre, 60.0, 4).expect("a pattern");
    let copy_cut = sketch
        .live_corner_cuts()
        .map(|(id, _)| id)
        .nth(1)
        .expect("the first copy's cut");
    let was = sketch.corner_cuts()[copy_cut.0];
    let free = sketch.add_point(DVec2::new(-40.0, 40.0));
    let hung = Constraint::AtCutPoint {
        point: free,
        cut: copy_cut,
        at: CutPoint::First,
    };
    sketch.add_constraint(hung);
    let group = sketch.fresh_cut_group();
    sketch
        .cut_corner_at(corner, sides[1], sides[0], sided, false, group)
        .expect("the corner is cut again, its sides the other way round");

    sketch
        .change_pattern(&laid, &of, centre, 60.0, 4)
        .expect("a change");

    assert!(
        !sketch.is_erased_cut(copy_cut),
        "the copy's cut is kept in its rank"
    );
    assert_eq!(
        sketch.corner_cuts()[copy_cut.0].sides,
        [was.sides[1], was.sides[0]],
        "the copy names its sides in the order the original does"
    );
    assert!(
        sketch.constraints().contains(&Constraint::AtCutPoint {
            point: free,
            cut: copy_cut,
            at: CutPoint::Second,
        }),
        "the point hung on the copy's first side follows it: {:?}",
        sketch.constraints()
    );
}

fn a_circle(sketch: &mut Sketch, at: DVec2) -> Element {
    let centre = sketch.add_point(at);
    Element::Circle(sketch.add_circle(centre, 2.0))
}

fn circle_id(element: Element) -> CircleId {
    match element {
        Element::Circle(id) => id,
        other => panic!("a circle, got {other:?}"),
    }
}

fn symmetric(sketch: &mut Sketch, circle: Element, twin: Element) {
    sketch.add_constraint(Constraint::SymmetricCircles(CircleSymmetry {
        circle: circle_id(circle),
        twin: circle_id(twin),
        axis: ChosenAxis::Sketch(SketchAxis::V),
    }));
}

/// Circles drawn about the origin, a pattern of the first ones turning them
/// by a third, and what the copy of the first one at the second rank — the one
/// dropped when the count falls to two — is twin to.
struct Twinned {
    sketch: Sketch,
    centre: PointId,
    originals: Vec<Element>,
    laid: LaidPattern,
}

fn circles_laid_by_thirds(originals: usize) -> Twinned {
    let (mut sketch, centre) = a_centre();
    let originals: Vec<Element> = (0..originals)
        .map(|rank| a_circle(&mut sketch, DVec2::new(15.0 + 10.0 * rank as f64, 5.0)))
        .collect();
    let laid = sketch
        .lay_pattern(&originals, centre, 120.0, 3)
        .expect("a pattern");
    Twinned {
        sketch,
        centre,
        originals,
        laid,
    }
}

impl Twinned {
    fn the_copy_dropped(&self) -> Element {
        self.laid
            .copies()
            .nth(self.originals.len())
            .expect("the first original's copy, one turn on")
    }

    fn change_to(&mut self, of: &[Element], count: usize) {
        self.sketch
            .change_pattern(&self.laid, of, self.centre, 120.0, count)
            .expect("a change");
    }
}

#[test]
fn a_dropped_copy_takes_the_twin_a_symmetry_gave_it() {
    let mut pattern = circles_laid_by_thirds(1);
    let free = a_circle(&mut pattern.sketch, DVec2::new(-40.0, 40.0));
    let dropped = pattern.the_copy_dropped();
    symmetric(&mut pattern.sketch, dropped, free);

    let of = pattern.originals.clone();
    pattern.change_to(&of, 2);

    assert!(!pattern.sketch.is_drawn(dropped));
    assert!(
        !pattern.sketch.is_drawn(free),
        "its mirror image goes with it"
    );
}

#[test]
fn a_dropped_copy_leaves_an_original_that_is_its_twin() {
    let mut pattern = circles_laid_by_thirds(2);
    let (dropped, original) = (pattern.the_copy_dropped(), pattern.originals[1]);
    symmetric(&mut pattern.sketch, dropped, original);

    let of = pattern.originals.clone();
    pattern.change_to(&of, 2);

    assert!(!pattern.sketch.is_drawn(dropped));
    assert!(pattern.sketch.is_drawn(original), "an original stays");
}

#[test]
fn a_dropped_copy_leaves_another_copy_that_is_its_twin() {
    let mut pattern = circles_laid_by_thirds(1);
    let dropped = pattern.the_copy_dropped();
    let kept = pattern.laid.copies().next().expect("the copy that stays");
    symmetric(&mut pattern.sketch, dropped, kept);

    let of = pattern.originals.clone();
    pattern.change_to(&of, 2);

    assert!(!pattern.sketch.is_drawn(dropped));
    assert!(pattern.sketch.is_drawn(kept), "a copy that stays stays");
}

#[test]
fn a_dropped_copy_leaves_a_twin_that_was_an_original_once() {
    let mut pattern = circles_laid_by_thirds(2);
    let (dropped, once) = (pattern.the_copy_dropped(), pattern.originals[1]);
    symmetric(&mut pattern.sketch, dropped, once);

    let of = pattern.originals[..1].to_vec();
    pattern.change_to(&of, 2);

    assert!(!pattern.sketch.is_drawn(dropped));
    assert!(
        pattern.sketch.is_drawn(once),
        "taken out of the pattern, it is a circle of its own and stays"
    );
}

#[test]
fn an_element_past_the_end_or_erased_is_not_drawn() {
    let (mut sketch, centre) = a_centre();
    let end = sketch.add_point(DVec2::new(5.0, 0.0));
    let segment = sketch.add_segment(centre, end);
    let circle = circle_id(a_circle(&mut sketch, DVec2::new(9.0, 9.0)));
    let arc_centre = sketch.add_point(DVec2::new(20.0, 0.0));
    let start = sketch.add_point(DVec2::new(21.0, 0.0));
    let arc_end = sketch.add_point(DVec2::new(20.0, 1.0));
    let arc = sketch.add_arc(arc_centre, start, arc_end);
    let middle = sketch.add_point(DVec2::new(40.0, 0.0));
    let [east, west, north, south] = [(45.0, 0.0), (35.0, 0.0), (40.0, 3.0), (40.0, -3.0)]
        .map(|(x, y)| sketch.add_point(DVec2::new(x, y)));
    let ellipse = sketch.add_ellipse(middle, [east, west], [north, south]);
    let live = [
        Element::Point(end),
        Element::Segment(segment),
        Element::Circle(circle),
        Element::Arc(arc),
        Element::Ellipse(ellipse),
    ];
    for element in live {
        assert!(sketch.is_drawn(element), "{element:?} is drawn");
    }

    let past = [
        Element::Point(PointId(sketch.points().len())),
        Element::Segment(SegmentId(sketch.segments().len())),
        Element::Circle(CircleId(sketch.circles().len())),
        Element::Arc(larissa_sketch::ArcId(sketch.arcs().len())),
        Element::Ellipse(larissa_sketch::EllipseId(sketch.ellipses().len())),
    ];
    for element in past {
        assert!(!sketch.is_drawn(element), "{element:?} is past the end");
    }

    sketch.erase(Element::Circle(circle));
    sketch.erase(Element::Arc(arc));
    sketch.erase(Element::Ellipse(ellipse));
    sketch.erase(Element::Segment(segment));
    sketch.erase(Element::Point(end));
    for element in live {
        assert!(!sketch.is_drawn(element), "{element:?} is erased");
    }
}

fn snapshot(sketch: &Sketch) -> String {
    let segments: Vec<_> = sketch
        .live_segments()
        .map(|(id, segment)| (id, segment.start, segment.end))
        .collect();
    format!(
        "{:?} {segments:?}",
        sketch.live_points().collect::<Vec<_>>()
    )
}

#[test]
fn a_pattern_about_a_centre_erased_lays_nothing_and_leaves_the_drawing_untouched() {
    let mut sketch = Sketch::new(WorkPlane::XY);
    let centre = sketch.add_point(DVec2::new(1.0, 1.0));
    let held = [Element::Segment(a_trait(
        &mut sketch,
        DVec2::new(10.0, 0.0),
        DVec2::new(20.0, 0.0),
    ))];
    let laid = sketch
        .lay_pattern(&held, centre, 60.0, 4)
        .expect("a pattern");
    sketch.erase(Element::Point(centre));
    let was = snapshot(&sketch);

    assert!(
        sketch
            .change_pattern(&laid, &held, centre, 60.0, 5)
            .is_none()
    );
    assert_eq!(snapshot(&sketch), was);
    assert!(sketch.lay_pattern(&held, centre, 60.0, 4).is_none());
    assert_eq!(snapshot(&sketch), was);
}

#[test]
fn a_pattern_about_a_point_its_own_copies_stand_on_lays_nothing_and_leaves_the_drawing_untouched() {
    let (mut sketch, centre) = a_centre();
    let held = [Element::Segment(a_trait(
        &mut sketch,
        DVec2::new(10.0, 0.0),
        DVec2::new(20.0, 0.0),
    ))];
    let laid = sketch
        .lay_pattern(&held, centre, 60.0, 4)
        .expect("a pattern");
    let Some(Element::Segment(copy)) = laid.copies().next() else {
        panic!("a copy");
    };
    let theirs = sketch.segments()[copy.0].end;
    let was = snapshot(&sketch);

    assert!(
        sketch
            .change_pattern(&laid, &held, theirs, 60.0, 5)
            .is_none()
    );
    assert_eq!(snapshot(&sketch), was);
}

/// A trait turned three times by 60°, its first copy deleted by hand, and the
/// pattern given a step of 45°: where the end the copy left stands now.
fn the_end_left_by_a_deleted_copy_after_a_new_step(something_stands_on_it: bool) -> (DVec2, DVec2) {
    let (mut sketch, centre) = a_centre();
    let held = [Element::Segment(a_trait(
        &mut sketch,
        DVec2::new(10.0, 0.0),
        DVec2::new(20.0, 0.0),
    ))];
    let laid = sketch
        .lay_pattern(&held, centre, 60.0, 4)
        .expect("a pattern");
    let copy = laid.copies().next().expect("a copy");
    let Element::Segment(copy_id) = copy else {
        panic!("a trait");
    };
    let end = sketch.segments()[copy_id.0].end;
    if something_stands_on_it {
        a_trait_from(&mut sketch, end, DVec2::new(-40.0, 40.0));
    }
    let left_at = sketch.point(end);
    sketch.erase(copy);

    sketch
        .change_pattern(&laid, &held, centre, 45.0, 4)
        .expect("a change");

    (left_at, sketch.point(end))
}

#[test]
fn a_point_a_deleted_copy_left_with_something_standing_on_it_is_not_moved_by_a_change_of_step() {
    let (was, now) = the_end_left_by_a_deleted_copy_after_a_new_step(true);

    assert!(
        was.distance(now) < 1e-9,
        "it stays where it was: {was:?} {now:?}"
    );
}

#[test]
fn a_point_a_deleted_copy_left_with_nothing_on_it_follows_a_change_of_step() {
    let (was, now) = the_end_left_by_a_deleted_copy_after_a_new_step(false);

    assert!(
        now.distance(DVec2::from_angle(45.0_f64.to_radians()) * 20.0) < 1e-9,
        "it goes where the new step would have put the copy's end: {was:?} {now:?}"
    );
}

/// A whole ellipse about (40, 0), five wide and three high, a pattern of it
/// turning by 60°, and the first copy trimmed by hand between two points of
/// its curve, which are the ends left on it.
fn an_ellipse_copy_trimmed_by_hand() -> (Sketch, PointId, [Element; 1], LaidPattern, [PointId; 2]) {
    let (mut sketch, centre) = a_centre();
    let middle = sketch.add_point(DVec2::new(40.0, 0.0));
    let [east, west, north, south] = [(45.0, 0.0), (35.0, 0.0), (40.0, 3.0), (40.0, -3.0)]
        .map(|(x, y)| sketch.add_point(DVec2::new(x, y)));
    let held = [Element::Ellipse(sketch.add_ellipse(
        middle,
        [east, west],
        [north, south],
    ))];
    let laid = sketch
        .lay_pattern(&held, centre, 60.0, 3)
        .expect("a pattern");
    let Some(Element::Ellipse(copy)) = laid
        .copies()
        .find(|copy| matches!(copy, Element::Ellipse(_)))
    else {
        panic!("an ellipse among the copies");
    };
    let turned = |at: DVec2| DVec2::from_angle(60.0_f64.to_radians()).rotate(at);
    let angle = std::f64::consts::FRAC_PI_4;
    let on_the_curve = |angle: f64| DVec2::new(40.0 + 5.0 * angle.cos(), 3.0 * angle.sin());
    let ends =
        [on_the_curve(angle), on_the_curve(3.0 * angle)].map(|at| sketch.add_point(turned(at)));
    sketch
        .trim_ellipse(copy, Some((ends[0], ends[1])))
        .expect("the copy is cut by hand");
    assert!(
        sketch.ellipse_ends(copy).is_some(),
        "the copy is left a stretch"
    );
    (sketch, centre, held, laid, ends)
}

#[test]
fn an_ellipse_copy_made_whole_again_leaves_no_lone_end_point_behind() {
    let (mut sketch, centre, held, laid, ends) = an_ellipse_copy_trimmed_by_hand();

    sketch
        .change_pattern(&laid, &held, centre, 60.0, 3)
        .expect("a change");

    assert!(
        ends.iter()
            .all(|end| !sketch.is_drawn(Element::Point(*end))),
        "the ends the hand left are gone with the cut"
    );
}

#[test]
fn an_ellipse_copy_trimmed_by_hand_and_dropped_leaves_no_end_point_behind() {
    let (mut sketch, centre, held, laid, ends) = an_ellipse_copy_trimmed_by_hand();

    sketch
        .change_pattern(&laid, &held, centre, 60.0, 2)
        .expect("a change");

    assert!(
        ends.iter()
            .all(|end| !sketch.is_drawn(Element::Point(*end)))
    );
    assert_eq!(
        sketch.live_points().count(),
        12,
        "the origin, the centre, and five handles on each of the two ellipses"
    );
}
