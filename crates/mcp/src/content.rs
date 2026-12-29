//! A report as the blocks of an answer: its text first, then each picture after
//! the line that says which view it is.

use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::Value;

use crate::pictures::{Shown, View};
use crate::report::Report;

/// The line before a picture: its view, and how the axes of the part run on it.
#[derive(Debug, thiserror::Error)]
enum SeenFrom {
    #[error("front: seen from -y, x to the right and z up")]
    Front,
    #[error("top: seen from +z, x to the right and y up")]
    Top,
    #[error("side: seen from +x, y to the right and z up")]
    Side,
    #[error("three_quarter: seen from the corner between +x, -y and +z, z up")]
    Corner,
}

impl From<View> for SeenFrom {
    fn from(view: View) -> Self {
        match view {
            View::Front => Self::Front,
            View::Top => Self::Top,
            View::Side => Self::Side,
            View::ThreeQuarter => Self::Corner,
        }
    }
}

/// A text or a picture goes without the structured form every other answer has:
/// a client given one may hand its model that alone, the pictures lost and the
/// lines of the text run into one.
pub(crate) fn of(mut report: Report) -> Result<CallToolResult, ErrorData> {
    let pictures = std::mem::take(&mut report.pictures);
    let told = match report.answer.take_if(|answer| answer.is_string()) {
        Some(Value::String(told)) => Some(told),
        _ => None,
    };
    let besides = serde_json::to_value(&report)
        .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
    if pictures.is_empty() && told.is_none() {
        return Ok(CallToolResult::structured(besides));
    }
    let mut blocks = Vec::new();
    if told.is_none() || report != Report::default() {
        blocks.push(ContentBlock::text(besides.to_string()));
    }
    blocks.extend(told.map(ContentBlock::text));
    for Shown { view, png } in pictures {
        blocks.push(ContentBlock::text(SeenFrom::from(view).to_string()));
        blocks.push(ContentBlock::image(base64(&png), "image/png"));
    }
    Ok(CallToolResult::success(blocks))
}

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// How the protocol carries the bytes of a picture.
fn base64(bytes: &[u8]) -> String {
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
