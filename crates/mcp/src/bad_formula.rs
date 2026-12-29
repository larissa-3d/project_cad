//! Why a size written as a formula cannot be used, as a model reads it.

use larissa_part::{Unreadable, Unusable};

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum BadFormula {
    #[error("it is empty")]
    Empty,
    #[error("the part has no variable named {0}: set_variable makes it")]
    UnknownName(String),
    #[error("a formula cannot hold '{0}'")]
    StrayCharacter(char),
    #[error("a value is missing before '{0}'")]
    MissingValue(char),
    #[error("a value is missing at the end")]
    MissingLastValue,
    #[error("an operator is missing between two values")]
    MissingOperator,
    #[error("a parenthesis is not closed")]
    Unclosed,
    #[error("a parenthesis is closed that was never opened")]
    Unopened,
    #[error("it holds at most {0} parentheses and signs one inside another: split it in variables")]
    TooDeep(usize),
    #[error("it holds at most {0} numbers and variables: split it in several variables")]
    TooLong(usize),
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
                Unreadable::TooDeep { most } => Self::TooDeep(most),
                Unreadable::TooLong { most } => Self::TooLong(most),
            },
        }
    }
}
