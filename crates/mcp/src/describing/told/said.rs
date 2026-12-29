//! The lines of the text of a part, a case for each, what it is of handed to it
//! already written.

/// What is said of a part, whole lines and the ends some of them take.
#[derive(Debug, thiserror::Error)]
pub(super) enum Said<'a> {
    #[error("part {0}, in millimetres")]
    Part(String),
    #[error(", a reference: a file of another program, which nothing changes")]
    AReference,
    #[error(", no scale yet: the first length set gives it")]
    NoScale,
    #[error(", {0} to a unit drawn")]
    Scale(String),
    #[error(", version {0}")]
    Version(u64),
    #[error("working at {0}: the body, its faces and its edges told here are those just after it")]
    WorkingAt(String),
    #[error("changes step {0}")]
    ChangesStep(u64),
    #[error("taken at {0}")]
    TakenAt(String),
    #[error("not built")]
    NotBuilt,
    #[error("variable {0}: no number = {1}")]
    NoNumber(&'a str, &'a str),
    #[error(", used by {0}")]
    UsedBy(String),
    #[error("section {number}: {on}, distance {away}, tilts {x} and {y} degrees")]
    Section {
        number: u64,
        on: String,
        away: String,
        x: String,
        y: String,
    },
    #[error(", in front {0}, behind {1}")]
    Sides(&'a str, &'a str),
    #[error(", broken: its face is gone")]
    FaceGone,
    #[error(", origin {0}, normal {1}")]
    Lies(String, String),
    #[error(", under sketch {0}")]
    UnderSketch(u64),
    #[error("degrees of freedom {0}")]
    Freedom(u64),
    #[error("of which grips {0}")]
    Grips(u64),
    #[error("dimension {number} of sketch {sketch}: {kind} of {of} = {value}")]
    Dimension {
        number: &'a str,
        sketch: u64,
        kind: &'a str,
        of: String,
        value: String,
    },
    #[error(", only read")]
    OnlyRead,
    #[error("body: no matter yet")]
    NoMatter,
    #[error("body: volume {volume}, size {size}, from {from}, to {to}")]
    Matter {
        volume: String,
        size: String,
        from: String,
        to: String,
    },
    #[error(", not closed: its volume means nothing")]
    NotClosed,
    #[error("{name}: {kind}, at {at}, normal {normal}, area {area}")]
    Face {
        name: &'a str,
        kind: &'a str,
        at: String,
        normal: String,
        area: String,
    },
    #[error("{name}: {from} to {to}, length {length}")]
    Edge {
        name: &'a str,
        from: String,
        to: String,
        length: String,
    },
    #[error("and {0} {1} more, left out here: describe_body gives them all")]
    LeftOut(usize, &'a str),
}
