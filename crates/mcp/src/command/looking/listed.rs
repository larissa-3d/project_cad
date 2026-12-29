//! What a view is told to show, in lists no longer than a model reads: past a
//! number of names of a kind the rest is counted.

use serde_json::{Value, json};

use crate::describing::MOST_WRITTEN;
use crate::names::kind_and_number;
use crate::pictures::Taken;

/// The kinds of names, each by what counts it.
const COUNTED: [(&str, &str); 4] = [
    ("face", "faces"),
    ("edge", "edges"),
    ("corner", "corners"),
    ("dimension", "dimensions"),
];

/// The names that serve most are kept first: those written, then those another
/// question brings out.
pub(super) fn told(taken: &Taken) -> Value {
    let mut told = json!({ "view": taken.view.called() });
    let mut room = COUNTED.map(|_| MOST_WRITTEN);
    for (list, names) in [
        ("written", &taken.written),
        ("left_off", &taken.left_off),
        ("not_drawn", &taken.not_drawn),
        ("hidden", &taken.hidden),
    ] {
        let mut cut = COUNTED.map(|_| 0);
        let kept = names.iter().filter(|name| {
            let Some(kind) = kind_of(name) else {
                return true;
            };
            let has_room = room[kind] > 0;
            room[kind] -= usize::from(has_room);
            cut[kind] += usize::from(!has_room);
            has_room
        });
        told[list] = kept.cloned().collect();
        for ((_, kind), cut) in COUNTED.iter().zip(cut) {
            if cut > 0 {
                told["more"][list][kind] = json!(cut);
            }
        }
    }
    told
}

fn kind_of(name: &str) -> Option<usize> {
    let (kind, _) = kind_and_number(name)?;
    COUNTED.iter().position(|(one, _)| *one == kind)
}
