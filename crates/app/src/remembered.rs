use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use larissa_prefs::{Locations, Profiles, RecentEntry, RecentList, StorageError};

use crate::adapters::files::DiskFiles;
use crate::lang::Catalogue;

/// What the installation remembers — the settings and the parts lately
/// opened — together with the place the platform gave to keep them.
///
/// Held here rather than in the open part: what is remembered outlives the
/// part being drawn. A platform that offers nowhere leaves `at` empty; what is
/// remembered then lasts as long as the window and nothing is written.
pub struct Remembered {
    at: Option<Locations>,
    projects: Option<PathBuf>,
    pub profiles: Profiles,
    recents: RecentList,
    lang: Catalogue,
    unsaved_at_launch: Option<StorageError>,
}

impl Remembered {
    pub fn read(at: Option<Locations>) -> Self {
        let place = at.as_ref();
        let mut recents = place
            .and_then(|at| RecentList::load(&DiskFiles, at).ok())
            .unwrap_or_default();
        let settled = place.map(|at| (at, settle_projects_dir(&DiskFiles, at, &mut recents)));
        let unsaved_at_launch = settled
            .as_ref()
            .filter(|(_, settled)| settled.recents_moved)
            .and_then(|(at, _)| recents.save(&DiskFiles, at).err());
        let projects = settled.map(|(_, settled)| settled.projects);
        recents.prune_missing(&DiskFiles);
        let profiles = place.map_or_else(Profiles::default, |at| Profiles::load(&DiskFiles, at));
        let lang = place.map_or_else(Catalogue::french, |at| {
            Catalogue::load(
                &DiskFiles,
                &at.config.join("lang"),
                &profiles.active().language,
            )
        });
        Self {
            projects,
            at,
            profiles,
            recents,
            lang,
            unsaved_at_launch,
        }
    }

    /// What could not be written while the installation was read, once.
    pub fn take_unsaved_at_launch(&mut self) -> Option<StorageError> {
        self.unsaved_at_launch.take()
    }

    /// What the interface says things with, in the language the settings ask
    /// for. A language dropped in by hand lands in `<config>/lang`.
    pub fn lang(&self) -> &Catalogue {
        &self.lang
    }

    /// `profiles` and `lang` borrowed apart, for a caller that edits one while
    /// reading the other — a single method call would borrow all of `self`.
    pub fn profiles_and_lang(&mut self) -> (&mut Profiles, &Catalogue) {
        (&mut self.profiles, &self.lang)
    }

    pub fn recents(&self) -> &[RecentEntry] {
        self.recents.entries()
    }

    /// Where what is remembered is kept, or nothing when the platform offers
    /// nowhere.
    pub fn locations(&self) -> Option<&Locations> {
        self.at.as_ref()
    }

    /// Where new parts land, or nothing when the platform offers nowhere.
    pub fn projects_dir(&self) -> Option<PathBuf> {
        self.projects.clone()
    }

    /// Whether the platform offered nowhere at all, in which case nothing is
    /// ever written and the methods below have nothing to report.
    pub fn has_nowhere_to_keep(&self) -> bool {
        self.at.is_none()
    }

    pub fn save_profiles(&self) -> Option<StorageError> {
        self.at
            .as_ref()
            .and_then(|at| self.profiles.save(&DiskFiles, at).err())
    }

    /// Puts a part at the head of the list, and writes the list down.
    pub fn remember_part(
        &mut self,
        path: &Path,
        name: &str,
        now: DateTime<Utc>,
    ) -> Option<StorageError> {
        self.recents.push(path.to_path_buf(), name, now);
        self.save_recents()
    }

    /// Points the entry of a part moved from `from` at `to`, and writes the
    /// list down.
    pub fn part_moved(&mut self, from: &Path, to: &Path) -> Option<StorageError> {
        self.recents.moved(from, to);
        self.save_recents()
    }

    fn save_recents(&self) -> Option<StorageError> {
        self.at
            .as_ref()
            .and_then(|at| self.recents.save(&DiskFiles, at).err())
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Settled {
    pub projects: PathBuf,
    pub recents_moved: bool,
}

/// The parts folder, `CAO` from an earlier version renamed into it first when
/// it stands alone, its recent parts following. A rename the system refuses
/// leaves the parts, and the recents, where they were.
pub(crate) fn settle_projects_dir(
    files: &(impl larissa_part::Files + larissa_part::Folders),
    at: &Locations,
    recents: &mut RecentList,
) -> Settled {
    let projects = larissa_prefs::default_projects_dir(at);
    let unmoved = |projects| Settled {
        projects,
        recents_moved: false,
    };
    let Some(earlier) = larissa_prefs::earlier_projects_dir(at) else {
        return unmoved(projects);
    };
    if files.exists(&projects) || !files.exists(&earlier) {
        return unmoved(projects);
    }
    match files.rename(&earlier, &projects) {
        Ok(()) => Settled {
            recents_moved: recents.folder_moved(&earlier, &projects),
            projects,
        },
        Err(_) => unmoved(earlier),
    }
}

#[cfg(test)]
mod tests;
