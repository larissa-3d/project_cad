//! The text of `read_part` taken apart as a reader would: its lines by the name
//! they open with, and the names, the places and the numbers written in each.

use glam::DVec3;
use serde_json::json;

use super::Model;

pub fn read(model: &mut Model) -> String {
    let answer = model.done("read_part", json!({})).answer;
    match answer {
        Some(serde_json::Value::String(text)) => text,
        other => panic!("read_part answers with a text, not {other:?}"),
    }
}

/// The things a line may name by a kind and a number.
const KINDS: [&str; 14] = [
    "step",
    "sketch",
    "section",
    "face",
    "edge",
    "corner",
    "dimension",
    "rule",
    "point",
    "line",
    "circle",
    "arc",
    "ellipse",
    "cut",
];

/// Every name of a kind and a number in a piece of text, in order.
pub fn names_in(text: &str) -> Vec<(String, usize)> {
    let words: Vec<&str> = text
        .split(|character: char| character.is_whitespace() || ",;:()=\"".contains(character))
        .filter(|word| !word.is_empty())
        .collect();
    words
        .windows(2)
        .filter(|pair| KINDS.contains(&pair[0]))
        .filter_map(|pair| Some((pair[0].to_string(), pair[1].parse().ok()?)))
        .collect()
}

/// What stands before the first colon of a line and after it.
fn opened(line: &str) -> Option<(&str, &str)> {
    let (name, said) = line.trim().split_once(':')?;
    Some((name.trim(), said.trim()))
}

/// The lines that open with a name of that kind, as `face 3: …` or
/// `dimension 2 of sketch 1: …`: the whole name, and what is said of it.
pub fn lines_of<'a>(text: &'a str, kind: &str) -> Vec<(&'a str, &'a str)> {
    text.lines()
        .filter_map(opened)
        .filter(|(name, _)| name.split(' ').next() == Some(kind) && name.contains(' '))
        .collect()
}

pub fn said_of<'a>(text: &'a str, name: &str) -> &'a str {
    text.lines()
        .filter_map(opened)
        .find(|(opening, _)| *opening == name)
        .unwrap_or_else(|| panic!("no line opens with {name:?} in:\n{text}"))
        .1
}

/// Every place written `(x, y, z)`.
pub fn places_in(said: &str) -> Vec<DVec3> {
    said.split('(')
        .skip(1)
        .filter_map(|piece| {
            let (inside, _) = piece.split_once(')')?;
            let along: Vec<f64> = inside
                .split(',')
                .map(|number| number.trim().parse())
                .collect::<Result<_, _>>()
                .ok()?;
            (along.len() == 3).then(|| DVec3::new(along[0], along[1], along[2]))
        })
        .collect()
}

/// The number that follows a word, as in `area 1200`.
pub fn after(said: &str, word: &str) -> f64 {
    let words: Vec<&str> = said
        .split(|character: char| character.is_whitespace() || ",;:()".contains(character))
        .filter(|word| !word.is_empty())
        .collect();
    words
        .windows(2)
        .find(|pair| pair[0] == word)
        .and_then(|pair| pair[1].parse().ok())
        .unwrap_or_else(|| panic!("no number after {word:?} in {said:?}"))
}

/// As near as a text written to be read has to be: to the hundredth.
pub fn is_read(told: f64, held: f64) -> bool {
    (told - held).abs() <= 0.01 + 1e-9
}
