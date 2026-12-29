//! Why a command was not carried out, said to the model that gave it.

use larissa_part::{FileError, PartDocument, PartFileError};

use crate::application::{Busy, Unanswered};
use crate::bad_formula::BadFormula;
use crate::cut_values::CutKind;
use crate::file_words::FileWhy;
use crate::not_built::NotBuilt;
use crate::not_exported::NotExported;
use crate::not_held::{HoldLost, Unheld};
use crate::not_made_editable::NotMadeEditable;
use crate::not_shown::NotShown;
use crate::place::Spot;
use crate::selection::NotSelected;
use crate::steps;
use crate::variable_words::NameWhy;

/// Nothing is left of a command refused: not in the part, not in its file.
#[derive(Debug, thiserror::Error)]
pub enum Refusal {
    #[error("there is no command named {0}")]
    UnknownCommand(String),
    #[error("the arguments of {command} are not usable: {reason}")]
    Arguments { command: String, reason: String },
    #[error("an argument of {0} is of no kind it takes: its schema says which")]
    NoSuchKind(String),
    #[error("no part is open: use create_part or open_part first")]
    NoPartOpen,
    #[error("the system offers no folder to keep parts in: give one as folder")]
    NowhereToSave,
    #[error(transparent)]
    File(FileWhy),
    #[error("nothing done, the part changed outside, now at version {version}: {changed}")]
    ChangedSince { version: u64, changed: String },
    #[error("nothing was done, the user took {0} back: you hold nothing any more")]
    TakenBack(String),
    /// A hold that is no more, and what else is news to the model: one refusal
    /// for both.
    #[error("{unheld}; the part changed too, now at version {version}: {changed}")]
    UnheldAndChanged {
        unheld: Box<Refusal>,
        version: u64,
        changed: String,
    },
    #[error(transparent)]
    HoldLost(#[from] HoldLost),
    #[error(transparent)]
    Unheld(#[from] Unheld),
    #[error("the file can no longer be read, open or create a part: {0}")]
    LostOnDisk(FileWhy),
    #[error("the part would not read back from its file: nothing done, try smaller values")]
    WouldNotReadBack,
    #[error("the command was cancelled: nothing was done")]
    CalledOff,
    #[error("{asked:e} is past what a part holds: {most} millimetres at most, either way")]
    TooFar { asked: f64, most: f64 },
    #[error("the part has no sketch {number}; its sketches: {standing}")]
    NoSuchSketch { number: u32, standing: String },
    #[error("\"{0}\" names nothing: say origin, or point 3, line 2, circle 1, arc 4, ellipse 1")]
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
    #[error("the arc ends at {0}, so far from its centre, and not at the end named: name none")]
    EndsElsewhere(Spot),
    #[error("the places are aligned or the same, and no circle passes through them")]
    Aligned,
    #[error("a shape takes two or three {what}, not {got}")]
    NotTwoOrThree { what: &'static str, got: usize },
    #[error("{0} is not a line")]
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
    #[error("\"{text}\" is not a usable size: {why}")]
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
    #[error("the origin stays: it cannot be moved nor erased, and a merge can only keep it")]
    OriginStays,
    #[error("nothing is named in the list: name at least one thing")]
    NothingNamed,
    #[error("{0} is not a corner cut: say cut 1, as describe_sketch lists it")]
    NotACut(String),
    #[error("there is no {0}: a cut has first and second, and a fillet that has its place centre")]
    NoSuchCutPoint(String),
    #[error("name at least one corner")]
    NoCornerNamed,
    #[error("{0} is no corner to cut: exactly two sides end at one, or name them with between")]
    NotACorner(String),
    #[error("{0} is no side of a corner: say a line, an arc or an ellipse cut open")]
    NotASide(String),
    #[error("{0} do not end at one point: they make no corner")]
    SidesDoNotMeet(String),
    #[error("{0} meet at both their ends: say at, the point of the corner meant")]
    MeetTwice(String),
    #[error("the corner {0} is named twice")]
    CornerTwice(String),
    #[error("a side of the corner {0} is a curve, which takes no chamfer: use fillet_corners")]
    ChamferOnACurve(String),
    #[error("a corner has no place for that cut at any size: straight, or too wide an angle")]
    NoRoomToCut,
    #[error("too big: the largest that fits every corner of the cut is {largest}")]
    CutTooBig { largest: String },
    #[error("{0} is that cut already: use change_corner_cut to change it")]
    AlreadyCut(String),
    #[error("a chamfer takes distance, or first_distance and second_distance, or along and angle")]
    NoCutValue,
    #[error("{given} goes with {missing}: give both")]
    CutValueAlone {
        given: &'static str,
        missing: &'static str,
    },
    #[error("those values are of several kinds of cut: give the values of one")]
    ValuesOfTwoCuts,
    #[error("{name} has to be more than zero, not {value}")]
    NoSuchCutValue { name: &'static str, value: f64 },
    #[error("angle has to be more than 0 and less than 180 degrees, not {0}")]
    NoSuchCutAngle(f64),
    #[error("give either new values for the cut or construction, one of the two")]
    ValuesOrConstruction,
    #[error("{cut} already has construction {construction}")]
    ConstructionAlready { cut: String, construction: bool },
    #[error("{0} already has those values")]
    CutAlreadySo(String),
    #[error("{cut} is {kind}: it takes no other value")]
    OtherCut { cut: String, kind: CutKind },
    #[error("{cut} is {kind}: it has no sides to swap")]
    NoSideToSwap { cut: String, kind: CutKind },
    #[error("{0} is not something to trim: say a line, an arc, a circle or an ellipse")]
    NotTrimmable(String),
    #[error("there is nothing of {0} to take there: an axis of an ellipse stays whole")]
    NothingToTrim(String),
    #[error("no curves cross there, within a hundredth of a millimetre, short of their ends")]
    NothingCrosses,
    #[error("a circle or an ellipse passes there, and cannot be split: trim it instead")]
    RoundCrossing,
    #[error("{0} is not a line: say a line of the sketch, x axis or y axis")]
    NotAnAxis(String),
    #[error("count has to be a whole number, not {0}")]
    CountNotWhole(f64),
    #[error("count has to be at least {least}, the original among them, not {got}")]
    TooFewCopies { least: usize, got: f64 },
    #[error("a count of {asked} is too many: a pattern holds {most} at most, original included")]
    TooManyCopies { asked: usize, most: usize },
    #[error("that value would break {step}: a pattern holds {most} at most, original included")]
    PatternPastTheMost { step: String, most: usize },
    #[error("a count of 1 each way is the original alone: give a count of 2 or more")]
    NothingRepeated,
    #[error("step has to be other than 0 where count is more than 1: the copies would pile up")]
    NoStepBetween,
    #[error("an angle of {0} degrees from one copy to the next puts them all on the original")]
    NoAngleBetweenCopies(f64),
    #[error("give either angle_between or total_angle, one of the two")]
    OneAngle,
    #[error("the part has no step {0}")]
    NoSuchStep(usize),
    #[error("step {0} is not a circular pattern in effect: describe_sketch lists those there are")]
    NotACircularPattern(usize),
    #[error("give at least one of count, angle_between, total_angle, centre and elements")]
    NoPatternValue,
    #[error("the pattern of step {0} already stands with those values")]
    PatternAlreadySo(usize),
    #[error("a full turn holds {most} copies at most, as the pattern of step {step} already has")]
    AlreadyAtTheMost { step: usize, most: usize },
    #[error("{0} is a copy that pattern laid: name what it was copied from")]
    OwnCopy(String),
    #[error("nothing would change: {0} is that way already")]
    NothingMoved(String),
    #[error("{0} cannot go there: a rule, a value or a fixed point holds it back")]
    CannotGo(String),
    #[error("{0} cannot go there, held as it is: let_go pulls it off what holds it")]
    HeldStill(String),
    #[error("{0} is the centre of a curve and carries it: give x and y alone, then merge_points")]
    CarriesItsCurve(String),
    #[error("let_go leaves the point held by nothing: move it to a place it is not held at")]
    LetGoHolds,
    #[error("by is not square to {line}; the part of it that is: x {x}, y {y}")]
    NotSquare { line: String, x: f64, y: f64 },
    #[error("{0} is an axis of an ellipse and no side: use move_elements or resize_curve")]
    AxisOfAnEllipse(String),
    #[error("{0} is no curve to resize: say a circle, an arc or an ellipse")]
    NotResizable(String),
    #[error("say what the sketch lies on by either plane, face or section, and only one")]
    PlaneFaceOrSection,
    #[error("say what the section lies on by either plane or face, one of the two")]
    PlaneOrFace,
    #[error("the part has no section {number}; its sections: {standing}")]
    NoSuchSection { number: usize, standing: String },
    #[error("section {0} lost its face and cuts nothing: change_section lays it on another")]
    SectionCutsNothing(usize),
    #[error("give at least one of distance, plane, face, the tilts, in_front and behind")]
    NoSectionValue,
    #[error("section {0} is already that way")]
    SectionAlreadySo(usize),
    #[error("{sketches} on section {section} would follow nothing more: say leave_sketches true")]
    SectionStoodOn { section: usize, sketches: String },
    #[error("the part has no face called {0}: describe_body lists those it has now")]
    NoSuchFace(String),
    #[error("the part has no edge called {0}: describe_body lists those it has now")]
    NoSuchEdge(String),
    #[error("the part had no {edge} before step {step}: describe_body lists them by before_step")]
    NoSuchEdgeBefore { edge: String, step: usize },
    #[error("the part has no corner called {0}: describe_body lists those it has now")]
    NoSuchCorner(String),
    #[error("\"{0}\" is no face, edge or corner of the part: for a thing drawn, give its sketch")]
    NotOfTheBody(String),
    #[error("{0} is curved: it has to be a flat face, as describe_body tells by its kind")]
    CurvedFace(String),
    #[error("{0} is named twice")]
    EdgeTwice(String),
    #[error("sketch {0} has no closed area: describe_sketch lists the areas of a sketch")]
    NoAreaAtAll(u32),
    #[error("no closed area at {0}: describe_sketch gives a place inside each")]
    NoAreaThere(Spot),
    #[error("the sketch has {0} closed areas: say which in areas, as describe_sketch gives them")]
    SeveralAreas(usize),
    #[error("the place at {0} is in the same area as another: name each area once")]
    AreaTwice(Spot),
    #[error("the distance has to be other than 0")]
    NoDistanceToRaise,
    #[error("the angle has to be other than 0")]
    NoAngleToTurn,
    #[error("the angle cannot be {0} degrees: a whole turn is 360, either way")]
    PastAWholeTurn(f64),
    #[error("that adds nothing: the part already holds that matter")]
    AddsNothing,
    #[error("that removes nothing, no matter being there: a negative size goes the other way")]
    RemovesNothing,
    #[error("that cannot be built, and nothing was done: {0}")]
    NotBuilt(NotBuilt),
    #[error("step {0} is not an extrusion in effect: describe_part lists the steps")]
    NotAnExtrusion(usize),
    #[error("step {0} is not a revolution in effect: describe_part lists the steps")]
    NotARevolution(usize),
    #[error("step {0} is not a fillet or a chamfer in effect: describe_part lists the steps")]
    NotABlend(usize),
    #[error("step {0} is not an extrusion, a revolution or an edge blend in effect")]
    NotAStepOfMatter(usize),
    #[error("give at least one of distance, areas and mode")]
    NoExtrusionValue,
    #[error("give at least one of angle, axis, areas and mode")]
    NoRevolutionValue,
    #[error("give at least one of size, shape and edges")]
    NoBlendValue,
    #[error("step {0} already stands with those values")]
    StepAlreadySo(usize),
    #[error("name one or two things to measure")]
    OneOrTwo,
    #[error("say what to measure by either of or inside, and inside only with a sketch")]
    OfOrInside,
    #[error("{0} has no measure by itself: name two things to measure between")]
    MeasuredAlone(String),
    #[error("{0} is named twice: there is nothing between it and itself")]
    MeasuredTwice(String),
    #[error("{0} is a face, which is measured alone")]
    FaceAlone(String),
    #[error("nothing is measured of {0}: the description of measure says what is")]
    NothingRead(String),
    #[error("the name \"{name}\" does not do: {why}")]
    BadName { name: String, why: NameWhy },
    #[error("that makes a loop: {0} lean on one another, and a variable cannot lean on itself")]
    VariableLoop(String),
    #[error("{name} is still used by {uses}: change those first")]
    VariableInUse { name: String, uses: String },
    #[error("that value would break {0}: a size, or a face a sketch stands on, would not hold")]
    WouldBreak(String),
    #[error("the part has no variable named {0}: describe_variables lists them")]
    NoSuchVariable(String),
    #[error("{0} is already so: nothing would change")]
    VariableAlreadySo(String),
    #[error("the part is a reference, never changed: make_import_editable makes one that can be")]
    ReferencePart,
    #[error("the part is a reference read from an STL file, which is not changed: only looked at")]
    ReferenceMesh,
    #[error("an STL file says no unit: give mm_per_unit, how many millimetres 1 is worth in it")]
    NoUnit,
    #[error("mm_per_unit goes with an STL file alone: this one says its own unit")]
    UnitSaidAlready,
    #[error("mm_per_unit has to be more than zero, not {0}")]
    NoSuchUnit(f64),
    #[error(transparent)]
    NotMadeEditable(#[from] NotMadeEditable),
    #[error(transparent)]
    NotExported(#[from] NotExported),
    #[error(transparent)]
    NotShown(#[from] NotShown),
    #[error(transparent)]
    NotSelected(#[from] NotSelected),
    #[error(transparent)]
    Unanswered(#[from] Unanswered),
    #[error("{0}")]
    SaidByTheApplication(String),
    #[error("nothing was done, the user is busy on this part, {0}: try again in a moment")]
    UserBusy(Busy),
    #[error("nothing was done, the user is in {0}, which that rests on: try again in a moment")]
    UserIn(String),
    #[error("nothing was done, the user kept changing the part meanwhile: try again")]
    ChangedMeanwhile,
    #[error("the command is about files: the server does it, and never the application")]
    AboutFiles,
    #[error("the user stopped you: change nothing more, and ask the user what to do")]
    Stopped,
    #[error("the part does not take that step")]
    NotTaken,
    #[error("{asked} steps cannot be undone: {possible} can")]
    NotSoFarBack { asked: usize, possible: usize },
    #[error("there is nothing to redo")]
    NothingToRedo,
    #[error("the part already stands at step {0}")]
    AlreadyAtStep(usize),
    #[error("there is nothing to compact: nothing was done to the part")]
    NothingToCompact,
    #[error("the user alone compacts the history of a part on the screen, in the application")]
    CompactedByTheUser,
    #[error("the command stopped on a bug and nothing was changed: try it another way")]
    Crashed,
}

impl Refusal {
    /// Of a new step that would be held, and that one under it.
    pub fn the_user_is_in(part: &PartDocument, step: u32) -> Self {
        Self::UserIn(steps::name(part, step))
    }

    /// Of a change asked not knowing of those, by the lines that tell them.
    pub(crate) fn changed_since(part: &PartDocument, changed: &[String]) -> Self {
        Self::ChangedSince {
            version: part.version(),
            changed: changed.join("; "),
        }
    }
}

impl From<PartFileError> for Refusal {
    fn from(error: PartFileError) -> Self {
        Self::File(error.into())
    }
}

impl From<FileError> for Refusal {
    fn from(error: FileError) -> Self {
        Self::File(FileWhy::Disk(error))
    }
}
