//! Whether a refusal is of the model's own doing, which counts against it.

use crate::not_again::NotAgain;
use crate::refusal::Refusal;

/// Not what comes of the user, of the application, of the disk or of a bug: given
/// again as it is, the command may well be done. Every refusal is named, for a new
/// one to be placed by hand.
pub(crate) fn is_its_own_doing(refusal: &Refusal) -> bool {
    match refusal {
        Refusal::NotAgain(why) => match why {
            NotAgain::Undone { .. } => true,
            NotAgain::OneMore(_) | NotAgain::Last(_) | NotAgain::Blocked => false,
        },
        Refusal::UnknownCommand(_)
        | Refusal::Arguments { .. }
        | Refusal::NoSuchKind(_)
        | Refusal::NowhereToSave
        | Refusal::File(_)
        | Refusal::ChangedSince { .. }
        | Refusal::TakenBack(_)
        | Refusal::UnheldAndChanged { .. }
        | Refusal::HoldLost(_)
        | Refusal::LostOnDisk(_)
        | Refusal::CalledOff
        | Refusal::NotExported(_)
        | Refusal::NotShown(_)
        | Refusal::Unanswered(_)
        | Refusal::SaidByTheApplication(_)
        | Refusal::UserBusy(_)
        | Refusal::UserIn(_)
        | Refusal::ChangedMeanwhile
        | Refusal::AboutFiles
        | Refusal::Stopped
        | Refusal::Crashed => false,
        Refusal::NoPartOpen
        | Refusal::Unheld(_)
        | Refusal::WouldNotReadBack
        | Refusal::TooFar { .. }
        | Refusal::NoSuchSketch { .. }
        | Refusal::NotAName(_)
        | Refusal::NotDrawn(_)
        | Refusal::NotAPoint(_)
        | Refusal::NotACurve(_)
        | Refusal::NotAPlace
        | Refusal::HeldOnTooMany
        | Refusal::NotOn(_)
        | Refusal::NoLength
        | Refusal::FlatRectangle
        | Refusal::NoRadius
        | Refusal::NoSweep
        | Refusal::EndsElsewhere(_)
        | Refusal::Aligned
        | Refusal::NotTwoOrThree { .. }
        | Refusal::NotALine(_)
        | Refusal::NoNear
        | Refusal::SettledByThree
        | Refusal::NoTangentCircle
        | Refusal::NoAxis
        | Refusal::PointThere(_)
        | Refusal::Size { .. }
        | Refusal::NothingDrawn
        | Refusal::RuleRefused
        | Refusal::RuleHeld
        | Refusal::NotRuled { .. }
        | Refusal::NotADimension(_)
        | Refusal::NotMeasured { .. }
        | Refusal::NoAngleBetween(_)
        | Refusal::NoDistance(_)
        | Refusal::NotAboveZero(_)
        | Refusal::NotAnAngle(_)
        | Refusal::AlreadyWorth { .. }
        | Refusal::OnlyRead(_)
        | Refusal::ValueRefused
        | Refusal::AlreadyWritten(_)
        | Refusal::SamePoint(_)
        | Refusal::OriginStays
        | Refusal::NothingNamed
        | Refusal::NotACut(_)
        | Refusal::NoSuchCutPoint(_)
        | Refusal::NoCornerNamed
        | Refusal::NotACorner(_)
        | Refusal::NotASide(_)
        | Refusal::SidesDoNotMeet(_)
        | Refusal::MeetTwice(_)
        | Refusal::CornerTwice(_)
        | Refusal::ChamferOnACurve(_)
        | Refusal::NoRoomToCut
        | Refusal::CutTooBig { .. }
        | Refusal::AlreadyCut(_)
        | Refusal::NoCutValue
        | Refusal::CutValueAlone { .. }
        | Refusal::ValuesOfTwoCuts
        | Refusal::NoSuchCutValue { .. }
        | Refusal::NoSuchCutAngle(_)
        | Refusal::ValuesOrConstruction
        | Refusal::ConstructionAlready { .. }
        | Refusal::CutAlreadySo(_)
        | Refusal::OtherCut { .. }
        | Refusal::NoSideToSwap { .. }
        | Refusal::NotTrimmable(_)
        | Refusal::NothingToTrim(_)
        | Refusal::NothingCrosses
        | Refusal::RoundCrossing
        | Refusal::NotAnAxis(_)
        | Refusal::CountNotWhole(_)
        | Refusal::TooFewCopies { .. }
        | Refusal::TooManyCopies { .. }
        | Refusal::PatternPastTheMost { .. }
        | Refusal::NothingRepeated
        | Refusal::NoStepBetween
        | Refusal::NoAngleBetweenCopies(_)
        | Refusal::OneAngle
        | Refusal::NoSuchStep(_)
        | Refusal::NotACircularPattern(_)
        | Refusal::NoPatternValue
        | Refusal::PatternAlreadySo(_)
        | Refusal::AlreadyAtTheMost { .. }
        | Refusal::OwnCopy(_)
        | Refusal::NothingMoved(_)
        | Refusal::CannotGo(_)
        | Refusal::HeldStill(_)
        | Refusal::CarriesItsCurve(_)
        | Refusal::LetGoHolds
        | Refusal::NotSquare { .. }
        | Refusal::AxisOfAnEllipse(_)
        | Refusal::NotResizable(_)
        | Refusal::PlaneFaceOrSection
        | Refusal::PlaneOrFace
        | Refusal::NoSuchSection { .. }
        | Refusal::SectionCutsNothing(_)
        | Refusal::NoSectionValue
        | Refusal::SectionAlreadySo(_)
        | Refusal::SectionStoodOn { .. }
        | Refusal::NoSuchFace(_)
        | Refusal::NoSuchEdge(_)
        | Refusal::NoSuchEdgeBefore { .. }
        | Refusal::NoSuchCorner(_)
        | Refusal::NotOfTheBody(_)
        | Refusal::CurvedFace(_)
        | Refusal::EdgeTwice(_)
        | Refusal::NoAreaAtAll(_)
        | Refusal::NoAreaThere(_)
        | Refusal::SeveralAreas(_)
        | Refusal::AreaTwice(_)
        | Refusal::NoDistanceToRaise
        | Refusal::NoAngleToTurn
        | Refusal::PastAWholeTurn(_)
        | Refusal::AddsNothing
        | Refusal::RemovesNothing
        | Refusal::NotBuilt(_)
        | Refusal::NotAnExtrusion(_)
        | Refusal::NotARevolution(_)
        | Refusal::NotABlend(_)
        | Refusal::NotAStepOfMatter(_)
        | Refusal::NoExtrusionValue
        | Refusal::NoRevolutionValue
        | Refusal::NoBlendValue
        | Refusal::StepAlreadySo(_)
        | Refusal::OneOrTwo
        | Refusal::OfOrInside
        | Refusal::MeasuredAlone(_)
        | Refusal::MeasuredTwice(_)
        | Refusal::FaceAlone(_)
        | Refusal::NothingRead(_)
        | Refusal::BadName { .. }
        | Refusal::VariableLoop(_)
        | Refusal::VariableInUse { .. }
        | Refusal::WouldBreak(_)
        | Refusal::NoSuchVariable(_)
        | Refusal::VariableAlreadySo(_)
        | Refusal::ReferencePart
        | Refusal::ReferenceMesh
        | Refusal::NoUnit
        | Refusal::UnitSaidAlready
        | Refusal::NoSuchUnit(_)
        | Refusal::NotMadeEditable(_)
        | Refusal::NotSelected(_)
        | Refusal::NotTaken
        | Refusal::NotSoFarBack { .. }
        | Refusal::NothingToRedo
        | Refusal::AlreadyAtStep(_) => true,
    }
}
