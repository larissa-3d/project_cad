//! A report as the blocks of an answer: its text first, then each picture after
//! the line that says which view it is.

use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::Value;

use crate::base64;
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
        blocks.push(ContentBlock::image(base64::written(&png), "image/png"));
    }
    Ok(CallToolResult::success(blocks))
}
