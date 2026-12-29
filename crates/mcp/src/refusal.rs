//! Why a command was not carried out, said to the model that gave it.

use larissa_part::{PartFileError, Unreadable, Unusable};

/// Nothing is left of a command refused: not in the part, not in its file.
#[derive(Debug, thiserror::Error)]
pub enum Refusal {
    #[error("there is no command named {0}")]
    UnknownCommand(String),
    #[error("the arguments of {command} are not usable: {reason}")]
    Arguments { command: String, reason: String },
    #[error("no part is open: use create_part or open_part first")]
    NoPartOpen,
    #[error("the system offers no folder to keep parts in: give one as folder")]
    NowhereToSave,
    #[error(transparent)]
    File(#[from] PartFileError),
    #[error("the file changed outside: nothing done, the part was read again, look at it first")]
    ChangedOnDisk,
    #[error("the file can no longer be read, open or create a part: {0}")]
    LostOnDisk(PartFileError),
    #[error("the part has no sketch {number}; its sketches: {standing}")]
    NoSuchSketch { number: u32, standing: String },
    #[error("{0:?} names nothing: say origin, or point 3, line 2, circle 1, arc 4, ellipse 1")]
    NotAName(String),
    #[error("the sketch has no {0}: it was never drawn, or was erased")]
    NotDrawn(String),
    #[error("{0} is not a point")]
    NotAPoint(String),
    #[error("{0} is a point: a point is held on a curve or on an axis")]
    NotACurve(String),
    #[error("a place is either both x and y, or point alone; on only goes with x and y")]
    NotAPlace,
    #[error("a point is held on one curve, or on two where they cross")]
    HeldOnTooMany,
    #[error("the coordinates are not on {0}, within a hundredth of a millimetre")]
    NotOn(String),
    #[error("the two ends are at the same place: a line needs a length")]
    NoLength,
    #[error("the rectangle is flat: its corners must differ in both x and y")]
    FlatRectangle,
    #[error("the radius has to be more than zero")]
    NoRadius,
    #[error("the arc sweeps nothing: its end lies from the centre the way its start does")]
    NoSweep,
    #[error("the places are aligned or the same, and no circle passes through them")]
    Aligned,
    #[error("a shape takes two or three {what}, not {got}")]
    NotTwoOrThree { what: &'static str, got: usize },
    #[error("{0} is not a line: a circle is tangent to lines")]
    NotALine(String),
    #[error("two lines touch four circles: say near, a place close to the one meant")]
    NoNear,
    #[error("three lines settle the circle: leave out near and radius")]
    SettledByThree,
    #[error("there is no tangent circle to these lines, as drawn")]
    NoTangentCircle,
    #[error("an axis of the ellipse would have no length: the places must differ on both axes")]
    NoAxis,
    #[error("a point is already there: {0}")]
    PointThere(String),
    #[error("{text:?} is not a usable size: {why}")]
    Size { text: String, why: BadFormula },
    #[error("nothing came of it: the sketch would be as it was")]
    NothingDrawn,
    #[error("the sketch cannot hold that rule along with the others")]
    RuleRefused,
    #[error("the sketch already holds that rule")]
    RuleHeld,
    #[error("the rule {rule} does not go with {of}: the description of rule says what it takes")]
    NotRuled { rule: &'static str, of: String },
    #[error("{0} is not a dimension: say dimension 2, as describe_sketch lists it")]
    NotADimension(String),
    #[error("no {kind} is measured between the things given in of: {of}")]
    NotMeasured { kind: &'static str, of: String },
    #[error("{0} are parallel: they make no angle")]
    NoAngleBetween(String),
    #[error("one is on the line of the other, with no distance between them: {0}")]
    NoDistance(String),
    #[error("the value has to be more than zero, not {0}")]
    NotAboveZero(f64),
    #[error("that angle cannot be {0} degrees: it has to be more than 0 and less than 180")]
    NotAnAngle(f64),
    #[error("{dimension} is already {value}: move_dimension moves where it is written")]
    AlreadyWorth { dimension: String, value: f64 },
    #[error("{0} only reads what the rest of the sketch settles: erase it to set another value")]
    OnlyRead(String),
    #[error("the sketch cannot hold that value along with the others")]
    ValueRefused,
    #[error("{0} is already written there")]
    AlreadyWritten(String),
    #[error("{0} cannot be merged with itself")]
    SamePoint(String),
    #[error("the origin stays: it cannot be erased, nor dropped in a merge, only kept")]
    OriginStays,
    #[error("nothing is named to erase")]
    NothingNamed,
    #[error("the edge cannot be cut that way: {0:?}")]
    BlendDeclined(larissa_solid::Declined),
    #[error("the part does not take that step")]
    NotTaken,
    #[error("{asked} steps cannot be undone: {possible} can")]
    NotSoFarBack { asked: usize, possible: usize },
    #[error("there is nothing to redo")]
    NothingToRedo,
    #[error("the command stopped on a bug and nothing was changed: try it another way")]
    Crashed,
}

/// Why a size written as a formula cannot be used.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum BadFormula {
    #[error("it is empty")]
    Empty,
    #[error("the part has no variable named {0}")]
    UnknownName(String),
    #[error("a formula cannot hold {0:?}")]
    StrayCharacter(char),
    #[error("a value is missing before {0:?}")]
    MissingValue(char),
    #[error("a value is missing at the end")]
    MissingLastValue,
    #[error("an operator is missing between two values")]
    MissingOperator,
    #[error("a parenthesis is not closed")]
    Unclosed,
    #[error("a parenthesis is closed that was never opened")]
    Unopened,
    #[error("it comes to no number, as a division by zero does")]
    NoNumber,
}

impl From<Unusable> for BadFormula {
    fn from(unusable: Unusable) -> Self {
        match unusable {
            Unusable::NoNumber => Self::NoNumber,
            Unusable::Unreadable(reason) => match reason {
                Unreadable::Empty => Self::Empty,
                Unreadable::UnknownName(name) => Self::UnknownName(name),
                Unreadable::StrayCharacter(character) => Self::StrayCharacter(character),
                Unreadable::MissingValue(Some(instead)) => Self::MissingValue(instead),
                Unreadable::MissingValue(None) => Self::MissingLastValue,
                Unreadable::MissingOperator => Self::MissingOperator,
                Unreadable::Unclosed => Self::Unclosed,
                Unreadable::Unopened => Self::Unopened,
            },
        }
    }
}
