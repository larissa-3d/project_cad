// On Windows a graphical application must not open a console. It is kept in
// debug, to go on seeing the panics and the logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use std::path::Path;

use larissa_app::adapters::files::DiskFiles;
use larissa_app::adapters::github_releases::GithubReleases;
use larissa_app::adapters::local_socket::{Address, TheApplication};
use larissa_app::picture::Photographer;
use larissa_app::remembered::Remembered;
use larissa_app::{adapters, app, crash};
use larissa_prefs::Locations;

/// Asked for a model rather than for a window: the parts are served over stdin
/// and stdout.
const SERVE_A_MODEL: &str = "--mcp";

fn main() -> Result<(), Box<dyn Error>> {
    // A part named on the command line is the part this window opens: that is
    // how the library panel puts a second part beside the first one.
    let opening = std::env::args().nth(1).map(std::path::PathBuf::from);
    let locations = adapters::locations::discover();
    if let Some(at) = &locations {
        crash::record_panics(at);
    }
    if opening
        .as_deref()
        .is_some_and(|asked| asked == Path::new(SERVE_A_MODEL))
    {
        return serve_a_model(locations);
    }
    eframe::run_native(
        "Larissa 3D",
        app::native_options(),
        Box::new(|cc| {
            let releases = GithubReleases::asked_by(app::this_version());
            let reached_at = locations.as_ref().map(Address::of);
            let mut app = app::CaoApp::new(cc, locations, opening).with_releases(releases);
            if let Some(at) = reached_at {
                app.be_reached_at(&at, &cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    )?;
    Ok(())
}

/// The parts go where a window opened now would put them, the installation read
/// and settled as a launch does. The application that runs beside is reached
/// where that launch would be heard.
fn serve_a_model(locations: Option<Locations>) -> Result<(), Box<dyn Error>> {
    let beside = locations.as_ref().map(Address::of);
    let mut remembered = Remembered::read(locations);
    if let Some(error) = remembered.take_unsaved_at_launch() {
        // Stdout carries the protocol alone.
        eprintln!("{error}");
    }
    let folder = remembered.projects_dir();
    let session = larissa_mcp::Session::new(DiskFiles, chrono::Utc::now, folder)
        .with_pictures(Photographer::new());
    let session = match beside {
        Some(at) => session.with_application(TheApplication::at(&at), app::this_version()),
        None => session,
    };
    Ok(larissa_mcp::serve(session)?)
}
