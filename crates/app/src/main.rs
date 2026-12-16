// On Windows a graphical application must not open a console. It is kept in
// debug, to go on seeing the panics and the logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use larissa_app::adapters::github_releases::GithubReleases;
use larissa_app::{adapters, app, crash};

fn main() -> eframe::Result<()> {
    // A part named on the command line is the part this window opens: that is
    // how the library panel puts a second part beside the first one.
    let opening = std::env::args().nth(1).map(std::path::PathBuf::from);
    let locations = adapters::locations::discover();
    if let Some(at) = &locations {
        crash::record_panics(at);
    }
    eframe::run_native(
        "Larissa 3D",
        app::native_options(),
        Box::new(|cc| {
            let releases = GithubReleases::asked_by(app::this_version());
            let app = app::CaoApp::new(cc, locations, opening).with_releases(releases);
            Ok(Box::new(app))
        }),
    )
}
