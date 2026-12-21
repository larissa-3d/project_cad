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
//! - decided on opening: an answer that nothing is published is a check too —
//!   `a_launch_after_nothing_was_published_the_same_day_asks_nothing`
//! - decided on opening: a launch whose last check is more than a day old asks
//!   again — `a_launch_a_day_after_the_last_check_asks_again`, which lays a
//!   check 25 hours old through `larissa_prefs::VersionCheck`: a day counted in
//!   hours or in dates, either asks again then
//! - decided on opening: an ask that got no answer records nothing, so the
//!   next launch asks again — `a_launch_after_an_unanswered_ask_asks_again`
//! - decided on the way: what a check remembers is the release it found,
//!   never whether it was newer, so a version that has caught up with it shows
//!   no notice the same day —
//!   `a_release_found_today_that_this_version_has_caught_up_with_shows_no_notice`
//! - decided on opening: the line stands on every screen, the part screen as
//!   well as the start menu, since the answer often arrives once a part is
//!   already open —
//!   `an_answer_arriving_once_a_part_is_open_shows_over_the_part_screen`
//! - decided on opening: the line can be dismissed —
//!   `dismissing_the_notice_takes_it_off_the_screen`: its « Masquer » takes it
//!   off for the rest of the launch, a part opened afterwards included
//! - decided on the way: a notice dismissed shows again at the next
//!   launch, a dismissal lasting the launch alone and nothing of it being kept
//!   — `a_notice_dismissed_shows_again_at_the_next_launch`
//! - from What it does: the preferences have a switch to turn the check off,
//!   on by default, and off is honoured with no request at all —
//!   `with_the_check_switched_off_no_request_is_made` for no request, the
//!   installation's settings holding it off
//! - decided with the human: the switch is the installation's, kept beside
//!   the profiles in `settings.json` and in none of them, so that putting
//!   another profile in use, resetting the one in use or importing one never
//!   turns the check back on — no test: in this file; held by
//!   `the_version_check_s_switch_writes_the_installation_s_check_and_no_profile`
//!   and `choosing_another_profile_in_the_header_leaves_the_version_check_off`
//!   in `the_preferences.rs`, the switch still « Chercher une nouvelle version
//!   au démarrage » on the « Apparence » page; and by
//!   `checking_for_a_newer_version_is_on_by_default` and the four tests after
//!   it in `crates/prefs/src/profiles/tests.rs`, each file under its own block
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
//!   test: in this file; held by `only_an_adapter_of_the_shell_reaches_the_network`
//!   in `crates/app/tests/architecture.rs`, under its own block, which refuses
//!   `ureq`, `rustls` and `std::net` anywhere in the sources but
//!   `crates/app/src/adapters/`, and `ureq` and `rustls` in any manifest but
//!   `larissa_app`'s
//! - decided on opening: GitHub's answer reads as the latest release on a 200,
//!   as nothing published on a 404, and as no answer on any other status or on
//!   a body that does not name both a tag and a page — no test: in this file;
//!   held by `a_latest_release_answered_by_github_reads_as_its_tag_and_its_page`
//!   and the three tests after it, in
//!   `crates/app/src/adapters/github_releases/tests.rs`, under its own block
//! - from What must not break: start time, the request never blocks the first
//!   frame — `an_answer_arriving_once_a_part_is_open_shows_over_the_part_screen`:
//!   the release page holds its answer back while the test opens a part, which
//!   a shell asking on its frame thread could not let it do
//! - decided on opening: a tag's leading `v` reads as the same version —
//!   `the_same_version_published_shows_no_notice`, which publishes the current
//!   version with its `v` and without
//! - decided on opening: no test ever reaches the network — no test: in this
//!   file; held by `only_the_real_launch_names_the_releases_that_reach_github`
//!   in `crates/app/tests/architecture.rs`, under its own block. The shell
//!   built by `CaoApp::new` asks nothing until it is handed releases, and only
//!   `crates/app/src/main.rs` hands it the ones that ask GitHub; the driver
//!   hands its launches a fake answering that nothing is published, and a test
//!   that builds `CaoApp::new` by hand gets no check at all
//!
//! The release page is played by `driver::Published`, which answers what its
//! test gives it and counts the times it was asked. The shell asks it on a
//! thread of its own, so a test waits for the answer by running frames a few
//! milliseconds apart, a bounded number of them, rather than by sleeping once
//! and hoping.
//!
//! No request is read after as many frames as the same launch with the check
//! on took to ask, and more: a check that never asked at all would otherwise
//! pass for one switched off.
//!
//! Two launches of the same test share its folder, as two starts of the
//! application share the user's: `driver::open_again_with_releases` opens over
//! what the first left, and the first is dropped before, as a user quits.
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

/// How many frames the application took to ask for the latest release, past
/// those of its launch: `FRAMES_TO_WAIT` at most, after which it never asked.
fn frames_until_asked(app: &mut driver::App, published: &driver::Published, with: &str) -> usize {
    let mut frames = 0;
    while published.asked() == 0 {
        assert!(
            frames < FRAMES_TO_WAIT,
            "running {} with {with}, the application never asked whether a newer version is \
             published, in {FRAMES_TO_WAIT} frames",
            current_version(),
        );
        app.step();
        std::thread::sleep(BETWEEN_FRAMES);
        frames += 1;
    }
    frames
}

/// Runs this many frames a few milliseconds apart, then lets the screen
/// settle.
fn run_frames(app: &mut driver::App, frames: usize) {
    for _ in 0..frames {
        app.step();
        std::thread::sleep(BETWEEN_FRAMES);
    }
    app.run();
    driver::hold_the_canvas(app);
}

/// What the screen reads once the application has asked for the latest
/// release and had the time to hear its answer.
fn read_once_answered(
    app: &mut driver::App,
    published: &driver::Published,
    with: &str,
) -> BTreeSet<String> {
    frames_until_asked(app, published, with);
    run_frames(app, FRAMES_AFTER_THE_ASK);
    texts_on_screen(app)
}

/// What the start menu reads with nothing published, once the answer is in:
/// a launch with nothing to tell.
fn the_start_menu_with_nothing_published(test: &str) -> BTreeSet<String> {
    let nothing = driver::Published::nothing();
    let mut app = driver::open_with_releases(test, &nothing);
    read_once_answered(&mut app, &nothing, "nothing published")
}

/// What the part screen's ribbon offers, and the start menu does not.
const NEW_SKETCH: &str = "Nouvelle esquisse";

/// What the button that takes the notice off the screen reads.
const HIDE: &str = "Masquer";

/// Runs frames until the notice of `newer` shows, the test failing when it
/// never does.
fn wait_for_the_notice(app: &mut driver::App, newer: &str, published: &driver::Published) {
    assert!(
        frames_until(app, |app| driver::shows_or_says(app, newer)),
        "running {} with {newer} published, no notice of it showed in {FRAMES_TO_WAIT} \
         frames; the application asked {} times, and the screen reads {:?}",
        current_version(),
        published.asked(),
        texts_on_screen(app),
    );
}

/// Takes the notice off the screen by its « Masquer », the one button of
/// that name on screen.
fn hide_the_notice(app: &mut driver::App) {
    {
        let buttons: Vec<egui_kittest::Node<'_>> = app
            .query_all_by_role(Role::Button)
            .filter(|node| node.accesskit_node().label().as_deref() == Some(HIDE))
            .collect();
        let [hide] = buttons.as_slice() else {
            panic!(
                "the screen holds {} « {HIDE} » buttons, where the notice carries one; it \
                 reads {:?}",
                buttons.len(),
                texts_on_screen(app),
            );
        };
        let screen = app.ctx.content_rect();
        assert!(
            screen.contains(hide.rect().center()),
            "« {HIDE} » sits at {:?}, off the {screen:?} screen, where a click reaches nothing",
            hide.rect(),
        );
        hide.click();
    }
    app.run();
    driver::hold_the_canvas(app);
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
    let with_nothing_published =
        the_start_menu_with_nothing_published("the_same_version_nothing_published");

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

#[test]
fn with_the_check_switched_off_no_request_is_made() {
    let newer = a_version_after(current_version());
    let tag = format!("v{newer}");
    let switched_on = driver::Published::release(&tag, &page_of(&tag));
    let mut app = driver::open_with_releases("with_the_check_switched_on", &switched_on);
    let frames_to_ask = frames_until_asked(
        &mut app,
        &switched_on,
        &format!("{tag} published and the check on"),
    );

    let switched_off = driver::Published::release(&tag, &page_of(&tag));
    let mut profiles = larissa_prefs::Profiles::default();
    profiles.check_for_newer_version = false;
    let mut app = driver::open_with_profiles_and_releases(
        "with_the_check_switched_off",
        &profiles,
        &switched_off,
    );
    run_frames(&mut app, frames_to_ask + FRAMES_AFTER_THE_ASK);

    assert_eq!(
        switched_off.asked(),
        0,
        "with the check switched off, the application asked whether a newer version is \
         published, where the same launch with the check on had asked {frames_to_ask} frames \
         after it opened",
    );
}

#[test]
fn with_the_network_cut_the_application_starts_and_shows_no_error() {
    let with_nothing_published =
        the_start_menu_with_nothing_published("with_the_network_cut_nothing_published");
    let cut = driver::Published::no_answer();
    let mut app = driver::open_with_releases("with_the_network_cut", &cut);
    let read = read_once_answered(&mut app, &cut, "the network cut");

    let shown: Vec<&String> = read.difference(&with_nothing_published).collect();
    let missing: Vec<&String> = with_nothing_published.difference(&read).collect();
    assert!(
        shown.is_empty() && missing.is_empty(),
        "with the network cut, the start menu reads {shown:?}, which it does not with nothing \
         published, and lacks {missing:?}, which it then reads",
    );
}

#[test]
fn an_answer_arriving_once_a_part_is_open_shows_over_the_part_screen() {
    let newer = a_version_after(current_version());
    let tag = format!("v{newer}");
    let published = driver::Published::held_back(&tag, &page_of(&tag));
    let mut app = driver::open_with_releases("an_answer_arriving_once_a_part_is_open", &published);
    frames_until_asked(
        &mut app,
        &published,
        &format!("{tag} published, its answer held back"),
    );

    driver::create_a_part(&mut app, "Support");
    assert!(
        driver::a_button_reads(&app, NEW_SKETCH),
        "no part opened while the answer was held back, the screen showing {:?}",
        driver::on_screen(&app),
    );
    published.let_it_answer();
    let shown = frames_until(&mut app, |app| driver::shows_or_says(app, &newer));

    let frames_thread = std::thread::current().id();
    assert!(
        !published.asked_from().contains(&frames_thread),
        "the application asked for the latest release on the thread that runs its frames, \
         which waits for the answer as long as the network takes to give it",
    );
    assert!(
        shown && driver::a_button_reads(&app, NEW_SKETCH),
        "the answer naming {newer} came once a part was open, and the part screen shows no \
         notice of it in {FRAMES_TO_WAIT} frames: it reads {:?}",
        texts_on_screen(&app),
    );
}

#[test]
fn a_second_launch_the_same_day_asks_nothing_and_still_shows_the_newer_version() {
    let test = "a_second_launch_the_same_day_asks_nothing";
    let newer = a_version_after(current_version());
    let tag = format!("v{newer}");
    let first = driver::Published::release(&tag, &page_of(&tag));
    let mut app = driver::open_with_releases(test, &first);
    wait_for_the_notice(&mut app, &newer, &first);
    drop(app);

    let second = driver::Published::nothing();
    let mut app = driver::open_again_with_releases(test, &second);
    let shown = frames_until(&mut app, |app| driver::shows_or_says(app, &newer));
    run_frames(&mut app, FRAMES_AFTER_THE_ASK);

    assert_eq!(
        second.asked(),
        0,
        "launched again the same day, the application asked once more whether a newer \
         version is published",
    );
    assert!(
        shown && driver::shows_or_says(&app, &newer),
        "launched again the same day, the application no longer tells of {newer}, which the \
         first launch found; the screen reads {:?}",
        texts_on_screen(&app),
    );
}

#[test]
fn a_launch_after_nothing_was_published_the_same_day_asks_nothing() {
    let test = "a_launch_after_nothing_was_published";
    let first = driver::Published::nothing();
    let mut app = driver::open_with_releases(test, &first);
    read_once_answered(&mut app, &first, "nothing published");
    drop(app);

    let newer = a_version_after(current_version());
    let tag = format!("v{newer}");
    let second = driver::Published::release(&tag, &page_of(&tag));
    let mut app = driver::open_again_with_releases(test, &second);
    run_frames(&mut app, FRAMES_AFTER_THE_ASK);

    assert_eq!(
        second.asked(),
        0,
        "launched again the same day, after an answer that nothing was published, the \
         application asked once more: that answer is a check as much as a release found",
    );
}

#[test]
fn a_launch_after_an_unanswered_ask_asks_again() {
    let test = "a_launch_after_an_unanswered_ask";
    let first = driver::Published::no_answer();
    let mut app = driver::open_with_releases(test, &first);
    read_once_answered(&mut app, &first, "the network cut");
    drop(app);

    let second = driver::Published::nothing();
    let mut app = driver::open_again_with_releases(test, &second);
    frames_until_asked(
        &mut app,
        &second,
        "nothing published, the launch before it having had no answer",
    );
}

#[test]
fn a_launch_a_day_after_the_last_check_asks_again() {
    let newer = a_version_after(current_version());
    let tag = format!("v{newer}");
    let published = driver::Published::release(&tag, &page_of(&tag));
    let yesterday = larissa_prefs::VersionCheck {
        checked_at: chrono::Utc::now() - chrono::Duration::hours(25),
        latest: None,
    };
    let mut app = driver::open_with_releases_remembering(
        "a_launch_a_day_after_the_last_check",
        &yesterday,
        &published,
    );

    frames_until_asked(
        &mut app,
        &published,
        &format!("{tag} published, the last check 25 hours old"),
    );
    wait_for_the_notice(&mut app, &newer, &published);
}

#[test]
fn a_release_found_today_that_this_version_has_caught_up_with_shows_no_notice() {
    let current = current_version();
    let with_nothing_published =
        the_start_menu_with_nothing_published("a_release_caught_up_with_nothing_published");
    let tag = format!("v{current}");
    let today = larissa_prefs::VersionCheck {
        checked_at: chrono::Utc::now() - chrono::Duration::minutes(5),
        latest: Some(larissa_prefs::LatestRelease {
            version: tag.clone(),
            page: page_of(&tag),
        }),
    };
    let published = driver::Published::nothing();
    let mut app =
        driver::open_with_releases_remembering("a_release_caught_up_with", &today, &published);
    run_frames(&mut app, FRAMES_AFTER_THE_ASK);

    let shown: Vec<String> = texts_on_screen(&app)
        .difference(&with_nothing_published)
        .cloned()
        .collect();
    assert!(
        shown.is_empty(),
        "running {current}, after a check earlier today found {tag}, the screen reads \
         {shown:?}, which it does not with nothing published",
    );
}

#[test]
fn dismissing_the_notice_takes_it_off_the_screen() {
    let newer = a_version_after(current_version());
    let tag = format!("v{newer}");
    let published = driver::Published::release(&tag, &page_of(&tag));
    let mut app = driver::open_with_releases("dismissing_the_notice", &published);
    wait_for_the_notice(&mut app, &newer, &published);

    hide_the_notice(&mut app);
    run_frames(&mut app, FRAMES_AFTER_THE_ASK);
    assert!(
        !driver::shows_or_says(&app, &newer) && app.query_all_by_role(Role::Link).count() == 0,
        "« {HIDE} » was clicked and the notice of {newer} still shows; the screen reads {:?}",
        texts_on_screen(&app),
    );

    driver::create_a_part(&mut app, "Support");
    run_frames(&mut app, FRAMES_AFTER_THE_ASK);
    assert!(
        driver::a_button_reads(&app, NEW_SKETCH) && !driver::shows_or_says(&app, &newer),
        "the notice of {newer}, taken off the start menu, came back once a part was open; the \
         screen reads {:?}",
        texts_on_screen(&app),
    );
}

#[test]
fn a_notice_dismissed_shows_again_at_the_next_launch() {
    let test = "a_notice_dismissed_shows_again";
    let newer = a_version_after(current_version());
    let tag = format!("v{newer}");
    let first = driver::Published::release(&tag, &page_of(&tag));
    let mut app = driver::open_with_releases(test, &first);
    wait_for_the_notice(&mut app, &newer, &first);
    hide_the_notice(&mut app);
    drop(app);

    let second = driver::Published::release(&tag, &page_of(&tag));
    let mut app = driver::open_again_with_releases(test, &second);
    wait_for_the_notice(&mut app, &newer, &second);
}
