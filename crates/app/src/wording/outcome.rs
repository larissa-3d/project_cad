//! What the interface says about what an operation just did.
//!
//! Most operations say nothing: the drawing shows what happened. The ones that
//! changed something invisible — a scale the part now holds, a value it could
//! not honour — are applied from several call sites, and this is the one place
//! that turns what they answered into a sentence.

use larissa_part::history::BlendShape;
use larissa_part::{DimensionOutcome, Outcome};
use larissa_sketch::LengthOutcome;
use larissa_solid::Declined;

use crate::lang::Catalogue;
use crate::wording::{constraints, dimension};

pub fn message(lang: &Catalogue, outcome: Option<Outcome>) -> Option<String> {
    match outcome? {
        Outcome::Dimension(DimensionOutcome::ScaleDefined {
            millimeters_per_unit,
        }) => Some(dimension::scale_defined(lang, millimeters_per_unit)),
        Outcome::Dimension(DimensionOutcome::Reference) => Some(dimension::redundant_warning(lang)),
        Outcome::Dimension(DimensionOutcome::Geometry(LengthOutcome::BestEffort)) => {
            Some(dimension::conflict_warning(lang))
        }
        Outcome::Dimension(DimensionOutcome::Geometry(
            LengthOutcome::Exact | LengthOutcome::Degenerate,
        )) => None,
        Outcome::Cut {
            rules,
            values,
            refused,
        } => cut_cost(lang, rules, values, refused),
        Outcome::PatternChanged { rules, values } => lost_to_a_pattern(lang, rules, values),
        Outcome::RuleRefused => Some(constraints::impossible(lang)),
        Outcome::BlendDeclined(_) => None,
    }
}

/// Why the `edges` edges chosen could not be chamfered or rounded, as the
/// edge panel says it: of one edge, or of several.
pub fn blend_declined(
    lang: &Catalogue,
    shape: BlendShape,
    reason: Declined,
    edges: usize,
) -> String {
    let several = edges > 1;
    lang.t(match (reason, shape, several) {
        (Declined::Lost(_), _, false) => "blend.edge_lost",
        (Declined::Lost(_), _, true) => "blend.edge_lost_many",
        (Declined::Unsupported, BlendShape::Chamfer, false) => "blend.unsupported_chamfer",
        (Declined::Unsupported, BlendShape::Chamfer, true) => "blend.unsupported_chamfer_many",
        (Declined::Unsupported, BlendShape::Fillet, false) => "blend.unsupported_fillet",
        (Declined::Unsupported, BlendShape::Fillet, true) => "blend.unsupported_fillet_many",
        (Declined::FreeForm, BlendShape::Chamfer, _) => "blend.free_form_chamfer",
        (Declined::FreeForm, BlendShape::Fillet, _) => "blend.free_form_fillet",
        (Declined::Unproven, BlendShape::Chamfer, _) => "blend.unproven_chamfer",
        (Declined::Unproven, BlendShape::Fillet, _) => "blend.unproven_fillet",
        (_, BlendShape::Chamfer, false) => "blend.failed_chamfer",
        (_, BlendShape::Chamfer, true) => "blend.failed_chamfer_many",
        (_, BlendShape::Fillet, false) => "blend.failed_fillet",
        (_, BlendShape::Fillet, true) => "blend.failed_fillet_many",
    })
}

/// What a cut could not carry over to either piece: counted, never named. A
/// line has no room to list them, and a drawing that quietly loses a rule is
/// one whose shape moves for no reason the user can see.
fn cut_cost(lang: &Catalogue, rules: usize, values: usize, refused: usize) -> Option<String> {
    // What could not be cut at all comes first: it is the part of the gesture
    // that did not happen, and the one the user is about to look for.
    let turned_away = (refused > 0)
        .then(|| lang.t_with("sketch.corners_refused", &[("count", &refused.to_string())]));
    let lost = lost_to_the_cut(lang, rules, values);
    match (turned_away, lost) {
        (None, lost) => lost,
        (Some(turned_away), None) => Some(turned_away),
        (Some(turned_away), Some(lost)) => Some(format!("{turned_away} · {lost}")),
    }
}

/// What a cut could not carry over to either piece.
fn lost_to_the_cut(lang: &Catalogue, rules: usize, values: usize) -> Option<String> {
    let (rules, values) = (rules.to_string(), values.to_string());
    match (rules.as_str(), values.as_str()) {
        ("0", "0") => None,
        (_, "0") => Some(lang.t_with("sketch.cut_lost_rules", &[("count", &rules)])),
        ("0", _) => Some(lang.t_with("sketch.cut_lost_values", &[("count", &values)])),
        _ => Some(lang.t_with(
            "sketch.cut_lost_both",
            &[("rules", &rules), ("values", &values)],
        )),
    }
}

/// What went with the copies a changed pattern no longer lays.
fn lost_to_a_pattern(lang: &Catalogue, rules: usize, values: usize) -> Option<String> {
    let key = match (rules, values) {
        (0, 0) => return None,
        (0, 1) => "sketch.pattern_lost_value",
        (0, _) => "sketch.pattern_lost_values",
        (1, 0) => "sketch.pattern_lost_rule",
        (_, 0) => "sketch.pattern_lost_rules",
        _ => "sketch.pattern_lost_both",
    };
    Some(lang.t_with(key, &[("count", &(rules + values).to_string())]))
}

#[cfg(test)]
mod tests;
