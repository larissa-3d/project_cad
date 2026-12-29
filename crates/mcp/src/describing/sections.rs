//! The sections a part keeps, each with what it was asked and how it cuts.

use larissa_part::history::SideDrawing;
use larissa_part::{PartDocument, SavedSection};
use serde_json::{Value, json};

use super::part::of_plane;
use super::space::lies;
use crate::names;
use crate::section_names::number;

pub(super) fn sections(document: &PartDocument) -> Vec<Value> {
    document
        .sections()
        .iter()
        .map(|kept| section(document, kept))
        .collect()
}

fn section(document: &PartDocument, kept: &SavedSection) -> Value {
    let sketches: Vec<u32> = document
        .drawings_on_sections()
        .filter(|(_, under)| *under == kept.id)
        .map(|(sketch, _)| names::sketch_number(document, sketch))
        .collect();
    let mut said = cut_of(document, kept);
    for (field, value) in [
        ("section", json!(number(kept.id))),
        (
            "on",
            json!(match kept.on {
                Some(_) => "face",
                None => of_plane(&kept.plane),
            }),
        ),
        ("distance", json!(kept.offset * document.scale())),
        ("tilt_about_x", json!(kept.tilt_about_u_degrees)),
        ("tilt_about_y", json!(kept.tilt_about_v_degrees)),
        ("in_front", json!(side(kept.in_front))),
        ("behind", json!(side(kept.behind))),
        ("sketches", json!(sketches)),
        ("broken", json!(kept.broken)),
    ] {
        said[field] = value;
    }
    said
}

/// How the cut of a section lies, or that it cuts nothing, the face it was on
/// being gone.
pub(crate) fn cut_of(document: &PartDocument, kept: &SavedSection) -> Value {
    match kept.cutting_plane() {
        Some(cut) => lies(&cut, document.scale()),
        None => json!({"broken": true}),
    }
}

fn side(drawn: SideDrawing) -> &'static str {
    match drawn {
        SideDrawing::Hidden => "hidden",
        SideDrawing::SeeThrough => "see_through",
        SideDrawing::Opaque => "opaque",
    }
}
