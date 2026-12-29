//! Bytes as text, the way the protocol carries a picture and a message of the
//! application a file.

use serde::{Deserialize, Deserializer, Serializer, de::Error};

#[derive(Debug, thiserror::Error)]
#[error("the text holds no bytes")]
struct NotBytes;

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub(crate) fn written(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let held = (0..3).fold(0, |held, rank| {
            held << 8 | u32::from(three.get(rank).copied().unwrap_or(0))
        });
        for digit in 0..4 {
            text.push(match digit <= three.len() {
                true => DIGITS[(held >> (18 - 6 * digit) & 63) as usize] as char,
                false => '=',
            });
        }
    }
    text
}

/// The bytes of a text [`written`] made, or nothing for any other.
fn read(text: &str) -> Option<Vec<u8>> {
    let digits = text.trim_end_matches('=').as_bytes();
    if !text.len().is_multiple_of(4) || text.len() - digits.len() > 2 {
        return None;
    }
    let mut worth = [None; 256];
    for (value, digit) in (0u32..).zip(DIGITS) {
        worth[usize::from(*digit)] = Some(value);
    }
    let mut bytes = Vec::with_capacity(digits.len() / 4 * 3 + 2);
    for four in digits.chunks(4) {
        let mut held = 0;
        for rank in 0..4 {
            let value = match four.get(rank) {
                Some(digit) => worth[usize::from(*digit)]?,
                None => 0,
            };
            held = held << 6 | value;
        }
        let [_, three @ ..] = held.to_be_bytes();
        bytes.extend(&three[..four.len() - 1]);
    }
    Some(bytes)
}

pub(crate) fn serialize<S: Serializer>(bytes: &[u8], to: S) -> Result<S::Ok, S::Error> {
    to.serialize_str(&written(bytes))
}

pub(crate) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<u8>, D::Error> {
    read(&String::deserialize(from)?).ok_or_else(|| D::Error::custom(NotBytes))
}

/// The same for bytes there may be none of.
pub(crate) mod if_any {
    use super::*;

    pub(crate) fn serialize<S: Serializer>(
        bytes: &Option<Vec<u8>>,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        match bytes {
            Some(bytes) => super::serialize(bytes, to),
            None => to.serialize_none(),
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        from: D,
    ) -> Result<Option<Vec<u8>>, D::Error> {
        let text = Option::<String>::deserialize(from)?;
        text.map(|text| read(&text).ok_or_else(|| D::Error::custom(NotBytes)))
            .transpose()
    }
}
