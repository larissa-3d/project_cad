//! What app · screens/title_bar/state.rs is held to: which of an error and a
//! message the pill keeps once a frame is over, and what the part's problems
//! come to as alerts.
//!
//! Closes #726.
//! - a fresh error, raised in the frame or since the last one was settled (the
//!   Preferences, the copy panel's place), takes the pill, and the message
//!   under it is left where it was —
//!   `a_fresh_error_takes_the_pill_and_leaves_the_message_under_it`
//! - a standing error gives way to a command —
//!   `a_standing_error_gives_way_to_a_command`
//! - or to a message other than the one the frame began with —
//!   `a_standing_error_gives_way_to_a_message_said_since`
//! - a message said again unchanged every frame, as choosing a plane says
//!   « Choisissez un plan d'esquisse », does not make it give way —
//!   `a_message_said_again_unchanged_leaves_the_error_standing`
//! - when it gives way and the message is still the one it covered, that
//!   message goes too: the message before the error never comes back —
//!   `the_message_an_error_covered_does_not_come_back_once_it_gives_way`
//! - a fresh error wins over a message said in the same frame —
//!   `a_fresh_error_wins_over_a_message_said_in_the_same_frame`
//! - a save the disk keeps refusing is a fresh error at every frame, and keeps
//!   the pill whatever is said or asked — decided: a save that keeps failing
//!   stays seen — `a_save_the_disk_keeps_refusing_keeps_the_pill`
//! - a standing error alone stays, a later save that succeeds taking nothing
//!   back — `a_standing_error_alone_stays`
//!
//! The rule replaces one that cleared the message as a frame began, so that
//! any message found at its end read as said in it: choosing a plane says its
//! sentence again at every frame, and an error from the Preferences went at
//! the first move of the mouse. A message is now said in a frame when the one
//! at its end is not the one at its start; one cleared by a gesture, at its end
//! `None`, is not a message said, and the rule leaves that case to the
//! implementation.
//!
//! Closes #736 — the whole transcription is in `crates/app/tests/the_alerts.rs`;
//! these bullets are the ones the title bar's presenter holds.
//! - Two levels. Warning, yellow: an unstable case (`unstable_at`); a sketch
//!   whose face is lost and that stays where it was (`is_adrift`). Error, red:
//!   a volume not built (`is_declined`); a lost area —
//!   `each_problem_of_the_part_is_an_alert_at_its_level`
//! - a kept section whose face is lost, which wears « face perdue » in the tree
//!   today, is a warning like a sketch off its face —
//!   `each_problem_of_the_part_is_an_alert_at_its_level`
//! - « ⚠ N alertes » on the right of the title bar, only when N > 0 — what the
//!   count reads, « 1 alerte » for one, and that a sound part has none —
//!   `the_title_bar_counts_the_alerts_only_while_there_is_one`; where it stands
//!   is the view's, held in `crates/app/tests/the_alerts.rs`
//! - in the colour of the worst level — the level the count is drawn at,
//!   whichever of the two comes first in the part —
//!   `the_count_wears_the_level_of_the_worst_alert`
//! - Each alert: the warning or error icon, « Élément · problème »
//!   (« Extrusion 3 · instable »), one sentence of explanation — what it is
//!   titled, the element named as the tree names it —
//!   `each_alert_is_titled_by_its_element_and_its_problem`; and the sentence it
//!   says — `each_alert_says_why_in_a_sentence`. The icon, and the sentence
//!   standing under the title, are the view's, held in
//!   `crates/app/tests/the_alerts.rs`
//! - and « Modifier » (reopens the step) — for a sketch and a kept section, it
//!   asks the tree what a double-click on the row asks, `EditSketch` and
//!   `EditSection` —
//!   `modify_asks_what_a_double_click_on_the_sketch_or_the_section_s_row_asks`;
//!   that the sketch or the section is then open is held in
//!   `crates/app/tests/the_alerts.rs`
//! - decided by Tom when the work opened: « Montrer » on a volume's alert
//!   selects the volume and lights it in the view — what the button asks, to
//!   mark that volume, for one not built, one built unstably and one whose
//!   area is lost — `show_asks_to_mark_the_volume_the_alert_is_about`; its
//!   row selected is held in `crates/app/tests/the_alerts.rs`, and its light in
//!   `crates/app/src/screens/viewport/render/tests.rs`
//! - decided by Tom when the work opened: « Modifier » on an extrusion's alert
//!   reopens the extrusion, its panel filled with its values — what the button
//!   asks, the step's panel reopened, for an extrusion not built, a revolution
//!   built unstably and an extrusion whose area is lost, the list closing —
//!   `modify_asks_to_reopen_the_extrusion_or_revolution_the_alert_is_about_and_closes_the_list`
//! - Every problem detected today is still shown: as an alert now —
//!   `each_problem_of_the_part_is_an_alert_at_its_level`, one part for each
//!   problem the tree wears a badge for today; and what the pill said of a
//!   volume not built or built unstably, its lean included, is what its alert
//!   says — `each_alert_says_why_in_a_sentence`
//!
//! An element counts once, however many problems it has: P2 counts the
//! elements that wear a badge, lost, refused, unstable or drifting, and a
//! volume wears its gravest.
//!
//! A volume not built reads « non construite », where its badge in the tree
//! reads « non construit »: the issue's own example is « Extrusion 2 · non
//! construite », the word agreeing with « Extrusion » and « Révolution » alike.
//! What a volume not built or built unstably says is the sentence the pill
//! said of it until now, so that taking it out of the pill loses nothing; an
//! area lost and a face lost had no sentence, and are held only to say one,
//! not the same. The parts are those the tree's own tests are made
//! of, in `crates/app/src/screens/part_tree/state/tests.rs`, written here so
//! that two can be laid one after the other in a part.
//!
//! Closes #979 — the whole transcription is in
//! `crates/app/tests/several_edges_in_one_step.rs`; found on the way, beyond
//! the issue's eight:
//! - a chamfer or a fillet holding several edges, not built once the part
//!   replays, says so of its edges, in the plural, where one holding a single
//!   edge speaks of « son arête » —
//!   `a_blend_of_several_edges_not_built_speaks_of_its_edges_in_the_plural`
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`; this is the bullet the title
//! bar's presenter holds.
//! - An open mesh shows the alert — a part opened from an STL file whose mesh
//!   has a hole lists one alert, a warning since the part opens all the same,
//!   titled by the part and its open mesh, saying that its volume is not
//!   reliable, and offering no « Modifier » on a body nothing modifies; the
//!   part of a closed mesh lists none —
//!   `an_open_mesh_is_one_warning_saying_its_volume_is_not_reliable_and_a_closed_one_none`
//!
//! Closes #1196 — the whole transcription is in
//! `crates/app/tests/making_an_import_editable.rs`; this is the bullet the
//! title bar's presenter holds.
//! - from the design: a part made of an import says for as long as it is open
//!   that it stands on one, experimentally, and names its file, where the
//!   import it was made from said it could not be modified; a part of one's
//!   own says neither, and none of the three is an alert —
//!   `a_part_standing_on_an_import_says_so_and_names_its_file`

use chrono::{DateTime, Utc};
use glam::{DVec2, DVec3};
use larissa_part::history::{
    BlendShape, ExtrusionMode, FaceAnchor, Operation, PointRef, RevolutionAxis, SectionAsked,
    SideDrawing,
};
use larissa_sketch::{DimensionTarget, Element, PointId, SegmentId, SketchAxis, WorkPlane};

use super::*;
use crate::screens::part_tree::TreeAction;
use crate::ui::badge::Level;

const SAVE_FAILED: &str = "L'échange avec /CAO/Platine.lpart s'est arrêté en chemin.";
const CHOOSE_A_PLANE: &str = "Choisissez un plan d'esquisse";
const ARC_HINT: &str = "Cliquez le centre, puis le départ de la courbe, puis son arrivée";

/// What a frame hands the rule: the error the pill held as it began, the one
/// raised since, the message at its start, and whether a command ran in it.
struct Frame<'a> {
    standing: Option<Covering>,
    fresh: Option<&'a str>,
    at_start: Option<&'a str>,
    commanded: bool,
}

/// The error the pill keeps once the frame is over, and the message left in
/// the slot, from the message the frame ended with.
fn settled(frame: Frame<'_>, at_end: Option<&str>) -> (Option<Covering>, Option<String>) {
    let mut message = at_end.map(str::to_owned);
    let kept = settle(
        frame.standing,
        frame.fresh.map(str::to_owned),
        frame.at_start,
        &mut message,
        frame.commanded,
    );
    (kept, message)
}

fn covering(error: &str, covers: Option<&str>) -> Covering {
    Covering {
        error: error.to_owned(),
        covers: covers.map(str::to_owned),
    }
}

#[test]
fn a_fresh_error_takes_the_pill_and_leaves_the_message_under_it() {
    let frame = Frame {
        standing: None,
        fresh: Some(SAVE_FAILED),
        at_start: Some(ARC_HINT),
        commanded: false,
    };

    let (kept, message) = settled(frame, Some(ARC_HINT));

    assert_eq!(kept, Some(covering(SAVE_FAILED, Some(ARC_HINT))));
    assert_eq!(
        message.as_deref(),
        Some(ARC_HINT),
        "the error lies over the message, and does not wipe it",
    );
}

#[test]
fn a_standing_error_gives_way_to_a_command() {
    let frame = Frame {
        standing: Some(covering(SAVE_FAILED, None)),
        fresh: None,
        at_start: None,
        commanded: true,
    };

    let (kept, _) = settled(frame, None);

    assert_eq!(
        kept, None,
        "a command was asked, and the error is still kept"
    );
}

#[test]
fn a_standing_error_gives_way_to_a_message_said_since() {
    let frame = Frame {
        standing: Some(covering(SAVE_FAILED, Some(CHOOSE_A_PLANE))),
        fresh: None,
        at_start: Some(CHOOSE_A_PLANE),
        commanded: false,
    };

    let (kept, message) = settled(frame, Some(ARC_HINT));

    assert_eq!(
        kept, None,
        "a new message was said, and the error is still kept"
    );
    assert_eq!(
        message.as_deref(),
        Some(ARC_HINT),
        "the message said in the frame is the one the pill is left with",
    );
}

#[test]
fn a_message_said_again_unchanged_leaves_the_error_standing() {
    let standing = covering(SAVE_FAILED, Some(CHOOSE_A_PLANE));
    let frame = Frame {
        standing: Some(standing.clone()),
        fresh: None,
        at_start: Some(CHOOSE_A_PLANE),
        commanded: false,
    };

    let (kept, message) = settled(frame, Some(CHOOSE_A_PLANE));

    assert_eq!(
        kept,
        Some(standing),
        "the sentence choosing a plane says again at every frame took the error away",
    );
    assert_eq!(message.as_deref(), Some(CHOOSE_A_PLANE));
}

#[test]
fn the_message_an_error_covered_does_not_come_back_once_it_gives_way() {
    let frame = Frame {
        standing: Some(covering(SAVE_FAILED, Some(ARC_HINT))),
        fresh: None,
        at_start: Some(ARC_HINT),
        commanded: true,
    };

    let (kept, message) = settled(frame, Some(ARC_HINT));

    assert_eq!(kept, None);
    assert_eq!(
        message, None,
        "a command that leaves the message alone, as opening the Preferences does, \
         brought back the message the error had covered",
    );
}

#[test]
fn a_fresh_error_wins_over_a_message_said_in_the_same_frame() {
    let frame = Frame {
        standing: None,
        fresh: Some(SAVE_FAILED),
        at_start: Some(CHOOSE_A_PLANE),
        commanded: false,
    };

    let (kept, message) = settled(frame, Some(ARC_HINT));

    assert_eq!(kept, Some(covering(SAVE_FAILED, Some(ARC_HINT))));
    assert_eq!(message.as_deref(), Some(ARC_HINT));
}

#[test]
fn a_save_the_disk_keeps_refusing_keeps_the_pill() {
    let frame = Frame {
        standing: Some(covering(SAVE_FAILED, Some(CHOOSE_A_PLANE))),
        fresh: Some(SAVE_FAILED),
        at_start: Some(CHOOSE_A_PLANE),
        commanded: true,
    };

    let (kept, message) = settled(frame, Some(ARC_HINT));

    assert_eq!(
        kept,
        Some(covering(SAVE_FAILED, Some(ARC_HINT))),
        "a save failing again in a frame where a command ran and a hint was said is \
         not kept, or not over that hint",
    );
    assert_eq!(message.as_deref(), Some(ARC_HINT));
}

#[test]
fn a_standing_error_alone_stays() {
    let standing = covering(SAVE_FAILED, None);
    let frame = Frame {
        standing: Some(standing.clone()),
        fresh: None,
        at_start: None,
        commanded: false,
    };

    let (kept, message) = settled(frame, None);

    assert_eq!(
        kept,
        Some(standing),
        "a frame where nothing was said nor asked took the error away",
    );
    assert_eq!(message, None);
}

#[test]
fn each_problem_of_the_part_is_an_alert_at_its_level() {
    let read = [
        ("an area lost", levels_listed(&[a_block_whose_area_is_gone])),
        (
            "a volume not built",
            levels_listed(&[a_ball_under_a_slanted_ellipse_raised]),
        ),
        (
            "a step built unstably",
            levels_listed(&[a_shaft_cut_by_a_slice_a_hundredth_of_a_degree_thin]),
        ),
        (
            "a sketch off its face",
            levels_listed(&[a_sketch_off_its_face]),
        ),
        (
            "a section off its face",
            levels_listed(&[a_block, two_sections_one_off_its_face]),
        ),
        ("a sound part", levels_listed(&[a_block])),
    ];

    assert_eq!(
        read,
        [
            ("an area lost", vec![Level::Error]),
            ("a volume not built", vec![Level::Error]),
            ("a step built unstably", vec![Level::Warning]),
            ("a sketch off its face", vec![Level::Warning]),
            ("a section off its face", vec![Level::Warning]),
            ("a sound part", Vec::new()),
        ],
        "a problem of the part is not listed as one alert at its level, or a sound part \
         lists one",
    );
}

#[test]
fn the_title_bar_counts_the_alerts_only_while_there_is_one() {
    let unstable = a_shaft_cut_by_a_slice_a_hundredth_of_a_degree_thin;

    let read = [
        ("a sound part", the_count_s_words(&[a_block])),
        ("one problem", the_count_s_words(&[unstable])),
        (
            "two problems",
            the_count_s_words(&[unstable, a_sketch_off_its_face]),
        ),
    ];

    assert_eq!(
        read,
        [
            ("a sound part", None),
            ("one problem", Some("1 alerte".to_owned())),
            ("two problems", Some("2 alertes".to_owned())),
        ],
        "the title bar does not count the part's alerts, or counts them while there is none",
    );
}

#[test]
fn the_count_wears_the_level_of_the_worst_alert() {
    let unstable = a_shaft_cut_by_a_slice_a_hundredth_of_a_degree_thin;
    let declined = a_ball_under_a_slanted_ellipse_raised;

    let read = [
        ("a warning alone", the_count_s_level(&[unstable])),
        (
            "two warnings",
            the_count_s_level(&[unstable, a_sketch_off_its_face]),
        ),
        ("an error alone", the_count_s_level(&[declined])),
        (
            "an error after a warning",
            the_count_s_level(&[a_sketch_off_its_face, declined]),
        ),
        (
            "a warning after an error",
            the_count_s_level(&[declined, a_sketch_off_its_face]),
        ),
    ];

    assert_eq!(
        read,
        [
            ("a warning alone", Some(Level::Warning)),
            ("two warnings", Some(Level::Warning)),
            ("an error alone", Some(Level::Error)),
            ("an error after a warning", Some(Level::Error)),
            ("a warning after an error", Some(Level::Error)),
        ],
        "the count is not drawn at the level of the worst of the part's alerts",
    );
}

#[test]
fn each_alert_is_titled_by_its_element_and_its_problem() {
    let read = [
        titles_listed(&[a_block_whose_area_is_gone]),
        titles_listed(&[a_ball_under_a_slanted_ellipse_raised]),
        titles_listed(&[a_shaft_cut_by_a_slice_a_hundredth_of_a_degree_thin]),
        titles_listed(&[a_sketch_off_its_face]),
        titles_listed(&[a_block, two_sections_one_off_its_face]),
    ];

    assert_eq!(
        read,
        [
            ["Extrusion 1 · aire perdue"],
            ["Extrusion 2 · non construite"],
            ["Révolution 2 · instable"],
            ["Esquisse 1 · face perdue"],
            ["Coupe 2 · face perdue"],
        ],
        "an alert is not titled « Élément · problème », the element named as the tree names \
         it: an area lost, a volume not built, a step built unstably, a sketch then a section \
         off its face",
    );
}

#[test]
fn each_alert_says_why_in_a_sentence() {
    let lang = Catalogue::french();

    let not_built = sentences_listed(&[a_ball_under_a_slanted_ellipse_raised]);
    let unstable = sentences_listed(&[a_shaft_cut_by_a_slice_a_hundredth_of_a_degree_thin]);
    let area_lost = sentences_listed(&[a_block_whose_area_is_gone]);
    let sketch_off = sentences_listed(&[a_sketch_off_its_face]);
    let section_off = sentences_listed(&[a_block, two_sections_one_off_its_face]);

    assert_eq!(
        not_built,
        [lang.t("extrusion.declined")],
        "a volume not built does not say what the pill said of it when the kernel declined it",
    );
    assert_eq!(
        unstable,
        [lang.t_with("extrusion.unstable_along", &[("angle", "0.01")])],
        "a step built unstably does not say what the pill said of it, its lean included",
    );
    let one_said = |sentences: &[String]| {
        sentences.len() == 1 && sentences.iter().all(|said| !said.trim().is_empty())
    };
    assert!(
        one_said(&area_lost) && one_said(&sketch_off) && one_said(&section_off),
        "an area lost or a face lost does not say why in a sentence: {area_lost:?}, \
         {sketch_off:?}, {section_off:?}",
    );
    assert_ne!(
        area_lost, sketch_off,
        "an area lost and a face lost say the same thing",
    );
}

#[test]
fn modify_asks_what_a_double_click_on_the_sketch_or_the_section_s_row_asks() {
    let asked = read_off_the_bar(
        &[
            a_sketch_off_its_face,
            a_block,
            two_sections_one_off_its_face,
        ],
        |bar| -> Vec<(About, TreeAction)> {
            bar.alerts
                .iter()
                .map(|alert| (alert.about, alert.asks(AlertButton::Modify)))
                .collect()
        },
    );

    assert_eq!(
        asked,
        [
            (About::Sketch(0), TreeAction::EditSketch(0)),
            (About::Section(1), TreeAction::EditSection(1)),
        ],
        "« Modifier » on the alert of a sketch or of a kept section does not ask to reopen \
         it, as a double-click on its row in the tree does",
    );
}

#[test]
fn show_asks_to_mark_the_volume_the_alert_is_about() {
    let asked = |laid: &[fn(&mut PartDocument)]| -> Vec<(About, TreeAction)> {
        read_off_the_bar(laid, |bar| {
            bar.alerts
                .iter()
                .map(|alert| (alert.about, alert.asks(AlertButton::Show)))
                .collect()
        })
    };

    let read = [
        asked(&[a_ball_under_a_slanted_ellipse_raised]),
        asked(&[a_shaft_cut_by_a_slice_a_hundredth_of_a_degree_thin]),
        asked(&[a_block_whose_area_is_gone]),
    ];

    let wrong: Vec<&(About, TreeAction)> = read
        .iter()
        .flatten()
        .filter(|(about, action)| match about {
            About::Volume { step } => *action != TreeAction::MarkVolume(*step),
            _ => true,
        })
        .collect();
    assert!(
        read.iter().all(|alerts| alerts.len() == 1) && wrong.is_empty(),
        "« Montrer » on the alert of a volume not built, built unstably, or whose area is \
         lost, does not ask to mark that volume: {read:?}",
    );
}

#[test]
fn modify_asks_to_reopen_the_extrusion_or_revolution_the_alert_is_about_and_closes_the_list() {
    let asked = |laid: &[fn(&mut PartDocument)]| -> Vec<(About, TreeAction)> {
        read_off_the_bar(laid, |bar| {
            bar.alerts
                .iter()
                .map(|alert| (alert.about, alert.asks(AlertButton::Modify)))
                .collect()
        })
    };

    let read = [
        asked(&[a_ball_under_a_slanted_ellipse_raised]),
        asked(&[a_shaft_cut_by_a_slice_a_hundredth_of_a_degree_thin]),
        asked(&[a_block_whose_area_is_gone]),
    ];

    let wrong: Vec<&(About, TreeAction)> = read
        .iter()
        .flatten()
        .filter(|(about, action)| match about {
            About::Volume { step } => *action != TreeAction::EditExtrusion(*step),
            _ => true,
        })
        .collect();
    assert!(
        read.iter().all(|alerts| alerts.len() == 1) && wrong.is_empty(),
        "« Modifier » on the alert of an extrusion not built, a revolution built unstably, or an \
         extrusion whose area is lost, does not ask to reopen it: {read:?}",
    );
    assert!(
        AlertButton::Modify.closes_the_list(),
        "« Modifier » leaves the list open over the extrusion it reopens",
    );
}

/// What `read` takes off the title bar of a part made of `laid`, with nothing
/// open on it.
fn read_off_the_bar<T>(laid: &[fn(&mut PartDocument)], read: impl FnOnce(&TitleBar<'_>) -> T) -> T {
    let document = a_part_of(laid);
    let editor = SketchEditor::default();
    let viewport = ViewportState::default();
    let lang = Catalogue::french();
    let bar = TitleBar::of(
        &document,
        Path::new("Test.lpart"),
        &editor,
        &viewport,
        None,
        &lang,
    );
    read(&bar)
}

/// The level of each alert the title bar lists, in its order.
fn levels_listed(laid: &[fn(&mut PartDocument)]) -> Vec<Level> {
    read_off_the_bar(laid, |bar| {
        bar.alerts.iter().map(|alert| alert.level).collect()
    })
}

/// What the title bar's count reads, nothing while it is not drawn.
fn the_count_s_words(laid: &[fn(&mut PartDocument)]) -> Option<String> {
    read_off_the_bar(laid, |bar| {
        bar.alerts_button
            .as_ref()
            .map(|count| count.text.to_string())
    })
}

/// The level the title bar's count is drawn at, nothing while it is not drawn.
fn the_count_s_level(laid: &[fn(&mut PartDocument)]) -> Option<Level> {
    read_off_the_bar(laid, |bar| {
        bar.alerts_button.as_ref().map(|count| count.level)
    })
}

/// What each alert the title bar lists is titled, in its order.
fn titles_listed(laid: &[fn(&mut PartDocument)]) -> Vec<String> {
    read_off_the_bar(laid, |bar| {
        bar.alerts
            .iter()
            .map(|alert| alert.title.to_string())
            .collect()
    })
}

/// The sentence each alert the title bar lists says why with, in its order.
fn sentences_listed(laid: &[fn(&mut PartDocument)]) -> Vec<String> {
    read_off_the_bar(laid, |bar| {
        bar.alerts
            .iter()
            .map(|alert| alert.sentence.to_string())
            .collect()
    })
}

/// A part made of these, laid one after the other.
fn a_part_of(laid: &[fn(&mut PartDocument)]) -> PartDocument {
    let mut document = PartDocument::new("Test", at("2026-01-02T09:00:00Z"));
    for lay in laid {
        lay(&mut document);
    }
    document
}

fn at(text: &str) -> DateTime<Utc> {
    text.parse().expect("a date")
}

/// A rectangle on the plane XY, its first trait dimensioned, raised into a
/// block.
fn a_block(document: &mut PartDocument) {
    let sketch = document.sketches().len();
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(DVec2::ZERO),
        opposite: PointRef::New(DVec2::new(10.0, 20.0)),
        construction: false,
    });
    document.apply(Operation::SetDimension {
        sketch,
        target: DimensionTarget::Length(SegmentId(0)),
        value: 100.0.into(),
        placement: None,
    });
    document.apply(Operation::Extrude {
        sketch,
        areas: document.areas_at(sketch, &[DVec2::new(5.0, 10.0)]),
        distance: 4.0.into(),
        mode: ExtrusionMode::Add,
    });
}

/// `a_block`, the first trait of its rectangle then erased: the area the block
/// was raised from is gone.
fn a_block_whose_area_is_gone(document: &mut PartDocument) {
    let sketch = document.sketches().len();
    a_block(document);
    document.apply(Operation::EraseMany {
        sketch,
        elements: vec![Element::Segment(SegmentId(0))],
        dimensions: Vec::new(),
        constraints: Vec::new(),
    });
}

/// A ball of `radius` about `center`: a half disc drawn on the plane holding
/// the upright through it, turned whole about that line.
fn a_ball(document: &mut PartDocument, center: DVec3, radius: f64) {
    let sketch = document.sketches().len();
    document.apply(Operation::CreateSketch {
        plane: WorkPlane {
            origin: center,
            u: DVec3::X,
            v: DVec3::Z,
        },
        on: None,
    });
    let first = document.sketches()[sketch].points().len();
    document.apply(Operation::AddArc {
        sketch,
        center: PointRef::New(DVec2::ZERO),
        start: PointRef::New(DVec2::new(0.0, -radius)),
        end: PointRef::New(DVec2::new(0.0, radius)),
        construction: false,
    });
    document.apply(Operation::AddSegment {
        sketch,
        start: PointRef::Existing(PointId(first + 2)),
        end: PointRef::Existing(PointId(first + 1)),
        construction: false,
    });
    document.apply(Operation::Revolve {
        sketch,
        areas: document.areas_at(sketch, &[DVec2::new(radius / 4.0, 0.0)]),
        axis: RevolutionAxis::Sketch(SketchAxis::V),
        angle: 360.0.into(),
        mode: ExtrusionMode::Add,
    });
}

/// A ball of radius 4 about (5, 10, 0), then an ellipse 4 across and 3 high
/// on a plane tilted 30° about X raised down across its sphere, three off its
/// centre: the exact kernel cannot follow an elliptic wall where it meets a
/// sphere, and declines the ellipse's step.
fn a_ball_under_a_slanted_ellipse_raised(document: &mut PartDocument) {
    a_ball(document, DVec3::new(5.0, 10.0, 0.0), 4.0);
    let sketch = document.sketches().len();
    let (sin, cos) = (std::f64::consts::PI / 6.0).sin_cos();
    document.apply(Operation::CreateSketch {
        plane: WorkPlane {
            origin: DVec3::new(5.0, 10.0, 6.0),
            u: DVec3::X,
            v: DVec3::new(0.0, cos, sin),
        },
        on: None,
    });
    document.apply(Operation::AddEllipse {
        sketch,
        center: PointRef::New(DVec2::ZERO),
        first: [
            PointRef::New(DVec2::new(-2.0, 0.0)),
            PointRef::New(DVec2::new(2.0, 0.0)),
        ],
        second: [
            PointRef::New(DVec2::new(0.0, -1.5)),
            PointRef::New(DVec2::new(0.0, 1.5)),
        ],
        construction: false,
        drawn: None,
    });
    document.apply(Operation::Extrude {
        sketch,
        areas: document.areas_at(sketch, &[DVec2::ZERO]),
        distance: (-10.0).into(),
        mode: ExtrusionMode::Add,
    });
}

/// A shaft Ø20 raised 30 on XY, and a slice of it turned a hundredth of a
/// degree about X cut out: the slice's second side leans that much off along
/// the shaft's axis, and the kernel builds it though it reads it unstably.
fn a_shaft_cut_by_a_slice_a_hundredth_of_a_degree_thin(document: &mut PartDocument) {
    let shaft = document.sketches().len();
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    document.apply(Operation::AddCircle {
        sketch: shaft,
        center: PointRef::New(DVec2::ZERO),
        radius: 10.0,
        rim: Vec::new(),
        construction: false,
    });
    document.apply(Operation::Extrude {
        sketch: shaft,
        areas: document.areas_at(shaft, &[DVec2::ZERO]),
        distance: 30.0.into(),
        mode: ExtrusionMode::Add,
    });
    let slice = document.sketches().len();
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XZ,
        on: None,
    });
    document.apply(Operation::AddRectangle {
        sketch: slice,
        corner: PointRef::New(DVec2::new(-20.0, 0.0)),
        opposite: PointRef::New(DVec2::new(20.0, 40.0)),
        construction: false,
    });
    document.apply(Operation::Revolve {
        sketch: slice,
        areas: document.areas_at(slice, &[DVec2::new(0.0, 20.0)]),
        axis: RevolutionAxis::Sketch(SketchAxis::U),
        angle: 0.01.into(),
        mode: ExtrusionMode::Cut,
    });
}

/// A sketch laid on a face the part does not have: it stays on the plane it
/// was given, adrift.
fn a_sketch_off_its_face(document: &mut PartDocument) {
    document.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: Some(FaceAnchor {
            face: 404,
            up: DVec3::Y,
        }),
    });
}

/// Two sections kept, one on the plane XZ and one laid on a face the part
/// does not have.
fn two_sections_one_off_its_face(document: &mut PartDocument) {
    for on in [
        None,
        Some(FaceAnchor {
            face: 404,
            up: DVec3::Y,
        }),
    ] {
        document.apply(Operation::SaveSection(SectionAsked {
            plane: WorkPlane::XZ,
            on,
            offset: 3.0,
            behind: SideDrawing::SeeThrough,
            in_front: SideDrawing::Opaque,
            tilt_about_u_degrees: 0.0,
            tilt_about_v_degrees: 0.0,
            pivot: DVec3::ZERO,
        }));
    }
}

/// A block 30 by 10 by 20 notched at its foot across its back, the edges at
/// the foot and at the top of its front chamfered in one step, then the notch
/// moved across the front: the foot's edge is parted in two, and the step,
/// holding both edges, is not built.
fn a_block_whose_chamfer_of_two_edges_lost_one(document: &mut PartDocument) {
    let rectangle = |document: &mut PartDocument, sketch, corner: DVec2, opposite: DVec2| {
        document.apply(Operation::AddRectangle {
            sketch,
            corner: PointRef::New(corner),
            opposite: PointRef::New(opposite),
            construction: false,
        });
    };
    let on_xy = Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    };
    document.apply(on_xy.clone());
    rectangle(document, 0, DVec2::ZERO, DVec2::new(30.0, 10.0));
    let areas = document.areas_at(0, &[DVec2::new(15.0, 5.0)]);
    document.apply(Operation::Extrude {
        sketch: 0,
        areas,
        distance: 20.0.into(),
        mode: ExtrusionMode::Add,
    });
    document.apply(on_xy);
    rectangle(document, 1, DVec2::new(10.0, 7.0), DVec2::new(20.0, 13.0));
    rectangle(document, 1, DVec2::new(10.0, -3.0), DVec2::new(20.0, 3.0));
    let notch = |document: &PartDocument, at: DVec2| Operation::Extrude {
        sketch: 1,
        areas: document.areas_at(1, &[at]),
        distance: 5.0.into(),
        mode: ExtrusionMode::Cut,
    };
    document.apply(notch(document, DVec2::new(15.0, 10.0)));
    let notched = document
        .history
        .steps()
        .last()
        .expect("the notch")
        .operations()[0];
    let along_the_front_at = |document: &PartDocument, height: f64| {
        document
            .body()
            .drawn_edges()
            .into_iter()
            .find(|edge| {
                edge.points
                    .iter()
                    .all(|point| point.y.abs() < 1e-9 && (point.z - height).abs() < 1e-9)
            })
            .expect("an edge along the front")
            .name
    };
    let edges = vec![
        along_the_front_at(document, 0.0),
        along_the_front_at(document, 20.0),
    ];
    let outcome = document.apply(Operation::Blend {
        edges,
        shape: BlendShape::Chamfer,
        size: 2.0.into(),
    });
    assert_eq!(outcome, None, "the fixture's chamfer of two edges is built");
    document.apply(Operation::EditMatter {
        raised_by: notched,
        to: Box::new(notch(document, DVec2::new(15.0, 0.0))),
    });
}

#[test]
fn a_blend_of_several_edges_not_built_speaks_of_its_edges_in_the_plural() {
    let lang = Catalogue::french();
    let said = sentences_listed(&[a_block_whose_chamfer_of_two_edges_lost_one]);
    let of_one_edge = [
        crate::wording::alerts::blend_not_built(
            &lang,
            BlendShape::Chamfer,
            larissa_solid::Declined::Lost(larissa_solid::Lost::Split { now: 2 }),
            1,
        ),
        crate::wording::alerts::blend_not_built(
            &lang,
            BlendShape::Chamfer,
            larissa_solid::Declined::Unsupported,
            1,
        ),
    ];

    assert_eq!(
        said.len(),
        1,
        "the chamfer of two edges not built is one alert: {said:?}"
    );
    assert!(
        said[0].contains("arêtes") && !of_one_edge.contains(&said[0]),
        "a chamfer of two edges not built speaks of one edge: « {} »",
        said[0],
    );
}

/// The block `a_block` lays, written to STL at the normal level, its last
/// facet taken out when `holed`, and opened from `/imports/bracket.stl` in
/// millimetres.
fn a_mesh_opened(holed: bool) -> PartDocument {
    let block = a_part_of(&[a_block]);
    let mut bytes =
        larissa_solid::stl::of(block.body(), 0.02, 1.0).expect("the block is written to STL");
    if holed {
        let count = u32::from_le_bytes(bytes[80..84].try_into().expect("a count"));
        bytes.truncate(bytes.len() - 50);
        bytes[80..84].copy_from_slice(&(count - 1).to_le_bytes());
    }
    let files = larissa_part::InMemoryFiles::default();
    let path = Path::new("/imports/bracket.stl");
    larissa_part::Files::write(&files, path, &bytes).expect("the file is laid");
    PartDocument::imported_stl(&files, path, 1.0, at("2026-01-02T10:00:00Z"))
        .expect("the mesh opens")
}

/// Every alert the title bar of `document` lists, in its order.
fn alerts_listed_on(document: &PartDocument) -> Vec<Alert> {
    let editor = SketchEditor::default();
    let viewport = ViewportState::default();
    let lang = Catalogue::french();
    let bar = TitleBar::of(
        document,
        Path::new("/imports/bracket.stl"),
        &editor,
        &viewport,
        None,
        &lang,
    );
    bar.alerts
}

#[test]
fn an_open_mesh_is_one_warning_saying_its_volume_is_not_reliable_and_a_closed_one_none() {
    let lang = Catalogue::french();

    let of_a_closed_mesh = alerts_listed_on(&a_mesh_opened(false));
    let of_an_open_mesh = alerts_listed_on(&a_mesh_opened(true));

    assert_eq!(
        of_a_closed_mesh,
        Vec::<Alert>::new(),
        "the part of a closed mesh is alerted"
    );
    assert_eq!(
        of_an_open_mesh
            .iter()
            .map(|alert| alert.level)
            .collect::<Vec<_>>(),
        [Level::Warning],
        "the part of a mesh with a hole does not list one warning: {of_an_open_mesh:?}",
    );
    for key in ["alerts.open_mesh", "alerts.open_mesh_volume_unreliable"] {
        assert_ne!(lang.t(key), key, "the catalogue holds no « {key} »");
    }
    let alert = &of_an_open_mesh[0];
    assert_eq!(
        alert.title,
        lang.t_with(
            "alerts.title",
            &[
                ("element", "bracket"),
                ("problem", &lang.t("alerts.open_mesh"))
            ],
        ),
        "an open mesh's alert is not titled by the part and its open mesh",
    );
    assert_eq!(
        alert.sentence,
        lang.t("alerts.open_mesh_volume_unreliable"),
        "an open mesh's alert does not say its volume is not reliable",
    );
    assert!(
        alert.sentence.contains("volume"),
        "an open mesh's alert says nothing of its volume: « {} »",
        alert.sentence,
    );
    assert!(
        !alert.offers(AlertButton::Modify),
        "an open mesh's alert offers to modify a body nothing modifies",
    );
}

/// What the title bar says of `document`, opened from `path`, for as long as
/// it is open, and how many alerts it lists.
fn the_standing_notice_of(document: &PartDocument, path: &str) -> (Option<String>, usize) {
    let editor = SketchEditor::default();
    let viewport = ViewportState::default();
    let lang = Catalogue::french();
    let bar = TitleBar::of(document, Path::new(path), &editor, &viewport, None, &lang);
    (bar.notice, bar.alerts.len())
}

#[test]
fn a_part_standing_on_an_import_says_so_and_names_its_file() {
    let drawn = a_part_of(&[a_block]);
    let text = larissa_solid::step::of(drawn.body(), 1.0).expect("the block is written to STEP");
    let files = larissa_part::InMemoryFiles::default();
    let step = "/imports/bracket.step";
    larissa_part::Files::write(&files, Path::new(step), text.as_bytes()).expect("the file is laid");
    let import = PartDocument::imported(&files, Path::new(step), at("2026-01-02T10:00:00Z"))
        .expect("the block's STEP opens");
    let made_editable = import
        .made_editable(at("2026-01-02T10:00:00Z"))
        .expect("the import is made editable");

    let read = [
        the_standing_notice_of(&import, step),
        the_standing_notice_of(&made_editable, "/CAO/Support.lpart"),
        the_standing_notice_of(&drawn, "/CAO/Bloc.lpart"),
    ];

    let import_s = "Corps de référence importé de bracket.step : il ne peut pas être modifié.";
    let editable_s = "Pièce construite sur un import (expérimental) : bracket.step";
    assert_eq!(
        read,
        [
            (Some(import_s.to_string()), 0),
            (Some(editable_s.to_string()), 0),
            (None, 0),
        ],
        "the title bar does not say what each part stands on, as (its notice, its alerts), on \
         an import, on the part made of it, and on a part of one's own",
    );
}
