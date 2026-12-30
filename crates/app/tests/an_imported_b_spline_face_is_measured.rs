//! A STEP file whose solid bulges on B-spline surfaces, imported from the
//! start screen: its bulge is pointed at in the view, lit and measured as any
//! other face is.
//!
//! Closes #1457 — the whole transcription is in
//! `crates/solid/tests/a_b_spline_face_read_from_step.rs`; these are the
//! bullets the view holds.
//! - The part is measured, picked: the bulge under the pointer is lit, and
//!   clicked with « Mesurer » writes its area and its perimeter where it was
//!   clicked — `the_bulge_of_an_imported_box_is_lit_and_writes_its_area`; its
//!   rim writes its length, then how far the corner under it is —
//!   `the_rim_of_an_imported_bulge_writes_its_length_and_its_distance_to_a_corner`
//! - placed in an assembly — no test: here; the application has no assembly
//!   yet, and what a file's own assembly places is held in the first file

mod driver;
#[path = "../../solid/tests/patches/mod.rs"]
mod patches;

use glam::DVec3;
use larissa_app::app::on_screen::MeasureWritten;

/// The top of the bulge, above the middle of the box.
const ON_THE_BULGE: DVec3 = DVec3::new(15.0, 10.0, 11.25);

/// The box whose top and bottom bulge, opened from the start screen,
/// « Mesurer » in hand.
fn measuring_the_bulging_box(test: &str) -> driver::App {
    let mut app = driver::open_to_import(test, "bulge.step", &patches::bulging_box());
    driver::click(&mut app, "Importer un STEP ou un STL…");
    assert!(
        app.state().where_the_view_shows(DVec3::ZERO).is_some(),
        "the bulging box does not open, the bar saying {:?}",
        driver::said(&app)
    );
    driver::click_in_the_ribbon(&mut app, "Mesurer");
    app
}

/// What the view writes that says what it measures, once `point` is clicked.
fn measured_at(app: &mut driver::App, point: DVec3) -> Vec<MeasureWritten> {
    driver::click_at_world_point(app, point);
    (app.state().what_the_measure_writes().into_iter())
        .filter(|written| {
            ["Aire ", "Longueur ", "Distance "]
                .iter()
                .any(|word| written.text.starts_with(word))
        })
        .collect()
}

#[test]
fn the_bulge_of_an_imported_box_is_lit_and_writes_its_area() {
    let test = "the_bulge_of_an_imported_box_is_lit_and_writes_its_area";
    let mut app = measuring_the_bulging_box(test);
    driver::hold_the_canvas(&mut app);
    let at = driver::world_point_on_screen(&app, ON_THE_BULGE);
    app.hover_at(at);
    app.run();
    let lit = app.state().what_the_measure_lights();
    assert!(
        matches!(lit, Some(larissa_app::app::on_screen::MeasureLit::Face(_))),
        "the bulge under the pointer is not lit as a face: {lit:?}"
    );

    let written = measured_at(&mut app, ON_THE_BULGE);

    let [only] = written.as_slice() else {
        panic!("the bulge clicked writes {written:?}, not its area alone");
    };
    assert_eq!(only.text, "Aire 604.785 mm²\nPérimètre 100 mm");
    assert!(
        only.at.distance(ON_THE_BULGE) <= 0.05,
        "its area is written at {}, not where it was clicked",
        only.at
    );
}

#[test]
fn the_rim_of_an_imported_bulge_writes_its_length_and_its_distance_to_a_corner() {
    let test = "the_rim_of_an_imported_bulge_writes_its_length_and_its_distance";
    let mut app = measuring_the_bulging_box(test);

    let rim = measured_at(&mut app, DVec3::new(15.0, 0.0, 10.0));
    let corner = measured_at(&mut app, DVec3::ZERO);

    let texts = |written: &[MeasureWritten]| -> Vec<String> {
        written.iter().map(|each| each.text.clone()).collect()
    };
    assert_eq!(texts(&rim), ["Longueur 30 mm"], "the front rim clicked");
    assert_eq!(
        texts(&corner),
        ["Distance 10 mm"],
        "the corner under the rim clicked after it"
    );
}
