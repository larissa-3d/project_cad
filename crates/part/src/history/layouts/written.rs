//! The layouts as the file holds them: each as what sets it apart from the one
//! before, for a part changed fifty times under its names would otherwise say
//! fifty times over what every step had laid.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{Count, Counts, Layout};
use crate::history::{History, NamesIn};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Written {
    /// The numbers of those recorded. A name of its own: a build that wrote the
    /// layouts whole called it `recorded`, and neither reads the other's file.
    of: BTreeSet<u32>,
    /// What was out of effect then and not in the layout before, or the other way
    /// round.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    out: BTreeSet<u32>,
    /// How many things of each kind those had laid that had not laid as many in
    /// the layouts before, the noughts at the end left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    laid: Option<BTreeMap<u32, Vec<usize>>>,
}

fn trimmed(count: Count) -> Vec<usize> {
    let kinds = count.iter().rposition(|laid| *laid > 0);
    count[..kinds.map_or(0, |last| last + 1)].to_vec()
}

fn whole(trimmed: &[usize]) -> Count {
    std::array::from_fn(|kind| trimmed.get(kind).copied().unwrap_or(0))
}

impl History {
    pub(crate) fn written_layouts(&self) -> Vec<Written> {
        let counted = self.counted_in();
        let (mut out, mut laid) = (BTreeSet::new(), Counts::new());
        let layouts = self.layouts.iter();
        let written = layouts.map(|layout| Written {
            of: layout.recorded.clone(),
            out: &std::mem::replace(&mut out, layout.out.clone()) ^ &layout.out,
            laid: layout.laid.as_ref().map(|now| {
                let mut apart = BTreeMap::new();
                for number in self.told_in(layout, &counted) {
                    let count = now.get(&number).copied().unwrap_or_default();
                    if laid.insert(number, count).unwrap_or_default() != count {
                        apart.insert(number, trimmed(count));
                    }
                }
                apart
            }),
        });
        written.collect()
    }

    pub(crate) fn layouts_read(&self, written: Vec<Written>) -> Vec<Layout> {
        let counted = self.counted_in();
        let (mut out, mut laid) = (BTreeSet::new(), Counts::new());
        let layouts = written.into_iter().map(|written| {
            out = &out ^ &written.out;
            let mut layout = Layout {
                recorded: written.of,
                out: out.clone(),
                laid: None,
            };
            layout.laid = written.laid.map(|apart| {
                laid.extend(apart.iter().map(|(number, count)| (*number, whole(count))));
                let told = self.told_in(&layout, &counted);
                let told = told
                    .into_iter()
                    .filter_map(|number| Some((number, *laid.get(&number)?)));
                Arc::new(
                    told.filter(|(_, count)| *count != Count::default())
                        .collect(),
                )
            });
            layout
        });
        layouts.collect()
    }

    /// The operations a layout may say the things of.
    fn told_in(&self, layout: &Layout, counted: &BTreeMap<u32, NamesIn>) -> Vec<u32> {
        let last = layout.recorded.last().copied().unwrap_or_default();
        let names = self.at(last).and_then(|operation| operation.names_in());
        let before = counted.range(..last);
        let told = before.filter(|(by, laid_in)| {
            names.is_some_and(|names| is_told(**by, **laid_in, names, &layout.out))
        });
        told.map(|(number, _)| *number).collect()
    }
}

/// Whether a layout says what that operation, done before those recorded, laid.
pub(in crate::history) fn is_told(
    by: u32,
    laid_in: NamesIn,
    names: NamesIn,
    out: &BTreeSet<u32>,
) -> bool {
    laid_in == names && !out.contains(&by)
}
