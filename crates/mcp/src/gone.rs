//! What left a sketch besides what a command was asked to take away.

use larissa_sketch::Sketch;

use crate::describing::rules;
use crate::names;

/// The names, as they were before, of what `after` no longer holds: `asked`
/// aside, which the model named itself. `renamed` gives the name a thing goes
/// by after, for a point merged into another.
pub(crate) fn besides(
    asked: &[String],
    before: &Sketch,
    after: &Sketch,
    renamed: impl Fn(String) -> String,
) -> Vec<String> {
    let held = |(kind, of): (&'static str, Vec<String>)| {
        let mut of: Vec<String> = of.into_iter().map(&renamed).collect();
        of.sort_unstable();
        (kind, of)
    };
    let dimensions = numbered(
        asked,
        names::of_dimension,
        before.dimensions(),
        |dimension| held(rules::target(dimension.target)),
    );
    let still_measured = after.dimensions().iter();
    let dimensions = missing_from(
        dimensions,
        still_measured
            .map(|dimension| held(rules::target(dimension.target)))
            .collect(),
    );
    let laid = numbered(asked, names::of_rule, before.constraints(), |rule| {
        held(rules::rule(*rule))
    });
    let still_laid = after.constraints().iter();
    let laid = missing_from(
        laid,
        still_laid.map(|rule| held(rules::rule(*rule))).collect(),
    );
    drawn_besides(asked, before, after)
        .into_iter()
        .chain(dimensions)
        .chain(laid)
        .collect()
}

/// The same of what is drawn alone, rules and dimensions left out.
pub(crate) fn drawn_besides(asked: &[String], before: &Sketch, after: &Sketch) -> Vec<String> {
    let elements = missing(
        names::drawn(before).map(names::of_element).collect(),
        names::drawn(after).map(names::of_element).collect(),
    );
    let cuts = missing(cuts_of(before), cuts_of(after));
    elements
        .into_iter()
        .chain(cuts)
        .filter(|name| !asked.contains(name))
        .collect()
}

type Held = (&'static str, Vec<String>);

fn cuts_of(sketch: &Sketch) -> Vec<String> {
    sketch
        .live_corner_cuts()
        .map(|(cut, _)| names::of_cut(cut))
        .collect()
}

fn missing(before: Vec<String>, after: Vec<String>) -> Vec<String> {
    before
        .into_iter()
        .filter(|name| !after.contains(name))
        .collect()
}

/// Each thing of a list not asked for, with the number it is called by and what
/// it says: numbers close up, so only what it says tells it afterwards.
fn numbered<T>(
    asked: &[String],
    called: fn(usize) -> String,
    list: &[T],
    says: impl Fn(&T) -> Held,
) -> Vec<(String, Held)> {
    list.iter()
        .enumerate()
        .map(|(rank, thing)| (called(rank), says(thing)))
        .filter(|(name, _)| !asked.contains(name))
        .collect()
}

fn missing_from(before: Vec<(String, Held)>, mut after: Vec<Held>) -> Vec<String> {
    before
        .into_iter()
        .filter(
            |(_, held)| match after.iter().position(|still| still == held) {
                Some(rank) => {
                    after.swap_remove(rank);
                    false
                }
                None => true,
            },
        )
        .map(|(name, _)| name)
        .collect()
}
