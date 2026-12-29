//! The part: what a `.lpart` records, and how it is replayed.
//!
//! Keep this crate free of any UI/windowing dependency so it can be reused
//! as-is by a future tablet or web shell.

mod adapters;
pub mod anchoring;
mod blending;
mod broken;
mod compaction;
mod copying;
mod corners;
mod curves;
mod cutting;
mod descent;
pub(crate) mod dimensioning;
mod document;
pub mod dragging;
#[cfg(any(test, feature = "test-support"))]
mod drawn_to_order;
mod erasing;
mod errors;
mod extrusion;
pub mod feature;
mod file_name;
mod fineness;
pub mod formula;
pub mod history;
pub mod landing;
pub mod library;
mod nothing_raised;
mod outcome;
mod picture;
pub mod ports;
mod profile;
mod pulled;
mod recutting;
mod replay;
mod resizing;
mod revolution;
mod ruling;
mod sections;
pub mod shapes;
mod showing;
mod state;
mod straight;
mod trimming;
pub mod variables;

#[cfg(any(test, feature = "test-support"))]
pub use adapters::InMemoryFiles;
pub use blending::{Reduced, StepReopened, Tried, is_a_blend_size};
pub use broken::Broken;
pub use compaction::compact;
pub use copying::Capped;
pub use corners::{NoFit, cut_fits, cut_laid};
pub use dimensioning::DimensionOutcome;
pub use document::{
    AreasSince, Glance, HeldOff, Hold, Holder, KeptOff, NotEditable, NotHeld, NotMade,
    PartDocument, PartMetadata, Refused, RestsOn, SCHEMA_VERSION, Since, StepCounts, TypedValue,
    Use, same_value,
};
#[cfg(any(test, feature = "test-support"))]
pub use drawn_to_order::Recipe;
pub use erasing::erasure_of;
pub use errors::PartFileError;
pub use file_name::{PART_EXTENSION, is_a_step, is_an_stl, part_file_in};
pub use fineness::Fineness;
pub use formula::{Formula, Unreadable};
pub use history::{ExtrusionMode, History, Operation, PointRef, RevolutionAxis};
pub use nothing_raised::{raises, same_matter, turns};
pub use outcome::Outcome;
pub use picture::Picture;
pub use ports::{Entry, FileError, Files, Folders};
pub use ruling::{NoRule, rule_asked};
pub use sections::{SavedSection, middle_of, pivot_kept_on, pivot_of, to_the_middle};
pub use showing::{Ghost, Shown, VolumeState};
pub use state::PartState;
pub use trimming::trim_at;
pub use variables::{NameProblem, Unusable, Variable, VariableChange, VariableId, Variables};
