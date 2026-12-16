use super::CaoApp;
use super::about_window::this_version;
use crate::adapters::github_releases::GithubReleases;
use crate::newer_version::NewerVersion;
use crate::ports::releases::Releases;
use crate::ui::notice_line::notice_line;

impl CaoApp {
    /// The line telling of a newer version, at the foot of whatever is open.
    /// The first frame puts the question, unless the active profile switched
    /// the check off, and the frame its answer wakes shows what it earns.
    pub(super) fn show_the_newer_version(&mut self, ui: &mut egui::Ui) {
        let wanted = self.remembered.profiles.active().check_for_newer_version;
        let ctx = ui.ctx().clone();
        self.newer_version
            .ask(wanted, move || ctx.request_repaint());
        let Some(notice) = self.newer_version.notice() else {
            return;
        };
        let lang = self.remembered.lang();
        let said = lang.t_with("app.newer_version", &[("version", &notice.version)]);
        let link = lang.t("app.newer_version_page");
        egui::Panel::bottom("newer_version").show(ui, |ui| {
            notice_line(ui, &said, (&link, &notice.page));
        });
    }

    /// The same application, asking `releases` whether a newer version is
    /// published rather than the project's GitHub page.
    pub fn with_releases(mut self, releases: impl Releases + 'static) -> Self {
        self.newer_version = NewerVersion::asking(releases, this_version());
        self
    }
}

/// The question put to the project's GitHub page, which a launch asks unless
/// it is handed other releases.
pub(super) fn asked_of_github() -> NewerVersion {
    NewerVersion::asking(GithubReleases::asked_by(this_version()), this_version())
}
