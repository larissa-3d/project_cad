//! The driver's clicks, told by `egui` for clicks however the machine is
//! loaded. `egui` takes no press held 0.8 s for one, and the harness moves its
//! clock a quarter of a second a frame: a click that waits, the button down,
//! for the frames to settle is lost as soon as a thread asks for one more
//! meanwhile, as the search for a newer version does whenever the machine gets
//! to it.

mod driver;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use egui::{Modifiers, PointerButton};

const A_BUTTON: &str = "À propos";

const FRAMES_ASKED_WHILE_THE_BUTTON_IS_DOWN: usize = 4;

/// The clicks of `button` that `egui` counts while `gesture` is played on the
/// home screen, more frames being asked for as long as a button is down.
fn clicks_counted(test: &str, button: PointerButton, gesture: fn(&mut driver::App)) -> usize {
    let mut app = driver::open(test);
    let clicks = Arc::new(AtomicUsize::new(0));
    let counted = clicks.clone();
    let asked = AtomicUsize::new(0);
    app.ctx.on_end_pass(
        "frames asked while a button is down",
        Arc::new(move |ui| {
            let (down, clicked) = ui.input(|input| {
                (
                    input.pointer.any_down(),
                    input.pointer.button_clicked(button),
                )
            });
            if clicked {
                counted.fetch_add(1, Ordering::Relaxed);
            }
            if down && asked.fetch_add(1, Ordering::Relaxed) < FRAMES_ASKED_WHILE_THE_BUTTON_IS_DOWN
            {
                ui.request_repaint();
            }
        }),
    );
    gesture(&mut app);
    clicks.load(Ordering::Relaxed)
}

fn on_the_button(app: &driver::App) -> egui::Pos2 {
    driver::where_it_reads(app, A_BUTTON)
        .unwrap_or_else(|| panic!("no « {A_BUTTON} » on screen: {:?}", driver::on_screen(app)))
        .center()
}

#[test]
fn a_click_of_the_driver_is_one_however_many_frames_are_asked_meanwhile() {
    let clicks = [
        clicks_counted("a_click_is_one", PointerButton::Primary, |app| {
            let at = on_the_button(app);
            driver::click_at(app, at);
        }),
        clicks_counted("a_click_with_a_key_is_one", PointerButton::Primary, |app| {
            let at = on_the_button(app);
            driver::click_with(app, at, Modifiers::SHIFT);
        }),
        clicks_counted("a_right_click_is_one", PointerButton::Secondary, |app| {
            driver::right_click(app, A_BUTTON);
        }),
    ];

    assert_eq!(
        clicks,
        [1, 1, 1],
        "with frames asked while the button is down, `egui` does not count one click a gesture, \
         as [a click, a click with a key held, a right click]",
    );
}
