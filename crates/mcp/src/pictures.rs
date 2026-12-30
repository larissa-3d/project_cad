//! What a model is shown of the part, asked of whoever can draw: the port, and
//! the words both sides share. Nothing here draws, and no picture travels in
//! the text of a report.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use larissa_part::{PartDocument, Picture};
use larissa_sketch::DimensionTarget;
use larissa_solid::{EdgeName, VertexName};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::base64;

/// Whence the part is looked at, by the faces of the orientation cube.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum View {
    /// From -y: x runs right and z up.
    Front,
    /// From +z: x runs right and y up.
    Top,
    /// From +x, the right of the part: y runs right and z up.
    Side,
    /// From the corner between the front, the right and the top.
    ThreeQuarter,
}

impl View {
    pub const ALL: [Self; 4] = [Self::Front, Self::Top, Self::Side, Self::ThreeQuarter];

    /// What it is called, as an argument gives it.
    pub fn called(self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Top => "top",
            Self::Side => "side",
            Self::ThreeQuarter => "three_quarter",
        }
    }
}

/// Something of the part a name is written of. `body` is a rank among
/// [`PartDocument::bodies`], `sketch` one among [`PartDocument::sketches`].
#[derive(Clone, Debug, PartialEq)]
pub enum Thing {
    Face {
        body: usize,
        face: usize,
    },
    Edge {
        body: usize,
        edge: EdgeName,
    },
    Corner {
        body: usize,
        corner: VertexName,
    },
    Dimension {
        sketch: usize,
        target: DimensionTarget,
    },
}

/// A thing, and what the commands call it.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub name: String,
    pub thing: Thing,
}

/// The pictures wanted of a part, and what is to be written on them.
#[derive(Debug)]
pub struct Asked<'a> {
    pub part: &'a PartDocument,
    pub views: Vec<View>,
    pub names: Vec<Named>,
    /// The sketch given, drawn whole over the matter.
    pub sketch: Option<usize>,
    /// The others to draw, where the matter does not hide them.
    pub sketches: Vec<usize>,
    /// Whether what is named is lit too.
    pub lit: bool,
}

/// One picture, and what became of each name: written, hidden there behind the
/// matter or seen end on, left off for want of room, or of something this
/// picture could not draw.
#[derive(Clone, Debug, PartialEq)]
pub struct Taken {
    pub view: View,
    pub png: Vec<u8>,
    pub written: Vec<String>,
    pub hidden: Vec<String>,
    pub left_off: Vec<String>,
    pub not_drawn: Vec<String>,
}

/// Why no picture was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPicture {
    /// No graphics processor is there to draw with.
    NoGpu,
    /// One is there, and the drawing failed.
    Failed,
}

/// Draws the part. Whoever does it answers rather than panics.
pub trait Pictures {
    fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture>;

    /// The picture a part carries for the library, or nothing without a GPU.
    fn thumbnail(&mut self, part: &PartDocument) -> Option<Picture>;
}

/// What a session has until it is given something that draws.
pub(crate) struct NothingToDrawWith;

impl Pictures for NothingToDrawWith {
    fn take(&mut self, _: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        Err(NoPicture::NoGpu)
    }

    fn thumbnail(&mut self, _: &PartDocument) -> Option<Picture> {
        None
    }
}

/// What draws, `at_work` being locked for as long as it does, and while it is
/// let go of: a process that ends meanwhile crashes in the graphics library.
pub(crate) struct Watched {
    pictures: Box<dyn Pictures + Send>,
    at_work: Arc<Mutex<()>>,
}

impl Watched {
    pub(crate) fn new(pictures: Box<dyn Pictures + Send>, at_work: Arc<Mutex<()>>) -> Self {
        Self { pictures, at_work }
    }
}

/// A drawing that panicked is over.
fn locked(at_work: &Mutex<()>) -> MutexGuard<'_, ()> {
    at_work.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Pictures for Watched {
    fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        let _at_work = locked(&self.at_work);
        self.pictures.take(asked)
    }

    fn thumbnail(&mut self, part: &PartDocument) -> Option<Picture> {
        let _at_work = locked(&self.at_work);
        self.pictures.thumbnail(part)
    }
}

impl Drop for Watched {
    fn drop(&mut self) {
        let _at_work = locked(&self.at_work);
        self.pictures = Box::new(NothingToDrawWith);
    }
}

/// A picture on its way to the model, beside the report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shown {
    pub view: View,
    #[serde(with = "base64")]
    pub png: Vec<u8>,
}
