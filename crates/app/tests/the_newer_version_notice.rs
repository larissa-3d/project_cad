//! The notice that a newer version is published: the application asks at
//! start, at most once a day, and says so in a quiet line with the version and
//! a link to its release page. It never downloads nor installs anything.
//!
//! Closes #1187.
//! - With a newer version published, the notice shows; with the same version,
//!   nothing shows —
//!   `a_newer_version_published_shows_a_notice_whose_link_opens_its_release_page`,
//!   `the_same_version_published_shows_no_notice`
//! - With the switch off, a test proves no request is made —
//!   `with_the_check_switched_off_no_request_is_made`
//! - With the network cut, the application starts and no error is shown —
//!   `with_the_network_cut_the_application_starts_and_shows_no_error`
//! - from What it does: a quiet notice with the version and a link to the
//!   release page —
//!   `a_newer_version_published_shows_a_notice_whose_link_opens_its_release_page`:
//!   the link, clicked, asks the system to open the page the release names
//! - from What it does: the application asks once a day: a second launch the
//!   same day makes no request, and still shows a newer version the first one
//!   found —
//!   `a_second_launch_the_same_day_asks_nothing_and_still_shows_the_newer_version`
//! - decided on opening: an ask that got no answer records nothing, so the
//!   next launch asks again — `a_launch_after_an_unanswered_ask_asks_again`
//! - decided on opening: the line stands on every screen, the part screen as
//!   well as the start menu, since the answer often arrives once a part is
//!   already open —
//!   `an_answer_arriving_once_a_part_is_open_shows_over_the_part_screen`
//! - decided on opening: the line can be dismissed —
//!   `dismissing_the_notice_takes_it_off_the_screen`
//! - from What it does: the preferences have a switch to turn the check off,
//!   on by default, and off is honoured with no request at all —
//!   `with_the_check_switched_off_no_request_is_made`
//! - from What it does: no network, no notice: the application starts as if
//!   nothing happened —
//!   `with_the_network_cut_the_application_starts_and_shows_no_error`
//! - from What it does: it never downloads or installs anything itself — no
//!   test: an absence. The port hands back a version and a page and nothing
//!   else, and the shell does nothing with them but show them; read at review
//! - from What it does: nothing about the user is sent but the current version
//!   number — no test: the port takes nothing from the shell, and what the real
//!   adapter puts on the wire is out of reach of a test that never touches the
//!   network; read at review in `crates/app/src/adapters/`
//! - from What must not break: `architecture.rs`, network only in an adapter
//!   behind a port, as the disk is; `cao_part` and the domains take none — no
//!   test: `architecture.rs` holds `larissa_part` and the domains to their
//!   dependencies and to `std::net`, but leaves `larissa_app` out of its rule on
//!   reaching outside, so the adapter standing in `crates/app/src/adapters/`
//!   alone is read at review
//! - from What must not break: start time, the request never blocks the first
//!   frame — `an_answer_arriving_once_a_part_is_open_shows_over_the_part_screen`:
//!   the release page holds its answer back while the test opens a part, which
//!   a shell asking on its frame thread could not let it do
//! - decided on opening: a tag's leading `v` reads as the same version —
//!   `the_same_version_published_shows_no_notice`, which publishes the current
//!   version with its `v` and without
//! - decided on opening: the driver hands every launch a fake answering that
//!   nothing is published, so that no test ever reaches the network — no
//!   test: held by `launched_with` in the driver, through which every launch
//!   goes; read at review
//!
//! The release page is played by `driver::Published`, which answers what its
//! test gives it and counts the times it was asked. The shell asks it on a
//! thread of its own, so a test waits for the answer by running frames a few
//! milliseconds apart, a bounded number of them, rather than by sleeping once
//! and hoping.
//!
//! The current version is the one the about box shows, and "newer" and "same"
//! are built from it, never written out: a release tag changes it.
//!
//! Whether nothing shows is read against the same start menu with nothing
//! published, rather than against a wording: the line's French is the
//! interface's to choose, and a notice says something the plain start menu
//! does not, whatever it says.

mod driver;

use std::collections::BTreeSet;
use std::time::Duration;

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// How many frames a test runs while it waits on the shell's own thread, and
/// how far apart: three seconds and more at most, where a fake answers at once.
const FRAMES_TO_WAIT: usize = 300;
const BETWEEN_FRAMES: Duration = Duration::from_millis(10);

/// How many frames a test runs once the application has asked, for whatever
/// the answer brings to have reached the screen.
const FRAMES_AFTER_THE_ASK: usize = 50;

/// The version this build is, as the about box shows it.
fn current_version() -> &'static str {
    larissa_app::app::version_shown(option_env!("LARISSA_VERSION"), env!("CARGO_PKG_VERSION"))
}

/// A version after `current`: its last number one higher, a pre-release left
/// out — `0.1.0` gives `0.1.1`, and `0.0.1-test` gives `0.0.2`.
fn a_version_after(current: &str) -> String {
    let core = current.split(['-', '+']).next().unwrap_or(current);
    let mut numbers: Vec<u64> = core
        .split('.')
        .map(|number| {
            number.parse().unwrap_or_else(|_| {
                panic!("the current version {current} is not written major.minor.patch")
            })
        })
        .collect();
    *numbers.last_mut().expect("a version holds a number") += 1;
    numbers
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

/// Where the page of the release tagged `tag` stands, as GitHub lays it out.
fn page_of(tag: &str) -> String {
    format!("https://github.com/larissa-3d/project_cad/releases/tag/{tag}")
}

/// Runs frames a few milliseconds apart until `done` holds, `FRAMES_TO_WAIT`
/// of them at most, then lets the screen settle. Whether it held.
fn frames_until(app: &mut driver::App, done: impl Fn(&driver::App) -> bool) -> bool {
    for _ in 0..FRAMES_TO_WAIT {
        if done(app) {
            break;
        }
        app.step();
        std::thread::sleep(BETWEEN_FRAMES);
    }
    app.run();
    driver::hold_the_canvas(app);
    done(app)
}

/// Every text on screen, as a name or as a label's value.
fn texts_on_screen(app: &driver::App) -> BTreeSet<String> {
    app.get_all_by(|_| true)
        .flat_map(|node| {
            let read = node.accesskit_node();
            [read.label(), read.value()]
        })
        .flatten()
        .collect()
}

/// What the screen reads once the application has asked for the latest
/// release and had the time to hear its answer.
fn read_once_answered(
    app: &mut driver::App,
    published: &driver::Published,
    with: &str,
) -> BTreeSet<String> {
    assert!(
        frames_until(app, |_| published.asked() > 0),
        "running {} with {with}, the application never asked whether a newer version is \
         published, in {FRAMES_TO_WAIT} frames",
        current_version(),
    );
    for _ in 0..FRAMES_AFTER_THE_ASK {
        app.step();
        std::thread::sleep(BETWEEN_FRAMES);
    }
    app.run();
    driver::hold_the_canvas(app);
    texts_on_screen(app)
}

#[test]
fn a_newer_version_published_shows_a_notice_whose_link_opens_its_release_page() {
    let current = current_version();
    let newer = a_version_after(current);
    let tag = format!("v{newer}");
    let page = page_of(&tag);
    let published = driver::Published::release(&tag, &page);
    let mut app =
        driver::open_with_releases("a_newer_version_published_shows_a_notice", &published);

    assert!(
        frames_until(&mut app, |app| driver::shows_or_says(app, &newer)),
        "running {current} with {tag} published, no notice of {newer} showed in \
         {FRAMES_TO_WAIT} frames; the application asked {} times, and the screen reads {:?}",
        published.asked(),
        texts_on_screen(&app),
    );

    {
        let links: Vec<egui_kittest::Node<'_>> = app.query_all_by_role(Role::Link).collect();
        let [link] = links.as_slice() else {
            panic!(
                "the notice of {newer} carries {} links, where it carries one, to the \
                 release's page; the screen reads {:?}",
                links.len(),
                texts_on_screen(&app),
            );
        };
        let screen = app.ctx.content_rect();
        assert!(
            screen.contains(link.rect().center()),
            "the notice's link sits at {:?}, off the {screen:?} screen, where a click reaches \
             nothing",
            link.rect(),
        );
        link.click();
    }
    app.run();

    assert_eq!(
        driver::the_pages_opened(&app),
        [page],
        "a click on the notice's link did not ask for the release's page, and for it alone",
    );
    assert_eq!(
        published.asked(),
        1,
        "the application asked for the latest release more than once in one launch",
    );
}

#[test]
fn the_same_version_published_shows_no_notice() {
    let current = current_version();
    let nothing = driver::Published::nothing();
    let with_nothing_published = {
        let mut app = driver::open_with_releases("the_same_version_nothing_published", &nothing);
        read_once_answered(&mut app, &nothing, "nothing published")
    };

    for (test, tag) in [
        (
            "the_same_version_published_with_its_v",
            format!("v{current}"),
        ),
        ("the_same_version_published_as_it_reads", current.to_owned()),
    ] {
        let published = driver::Published::release(&tag, &page_of(&tag));
        let mut app = driver::open_with_releases(test, &published);
        let read = read_once_answered(&mut app, &published, &format!("{tag} published"));

        let shown: Vec<&String> = read.difference(&with_nothing_published).collect();
        assert!(
            shown.is_empty(),
            "running {current} with {tag} published, the screen reads {shown:?}, which it \
             does not with nothing published",
        );
    }
}
