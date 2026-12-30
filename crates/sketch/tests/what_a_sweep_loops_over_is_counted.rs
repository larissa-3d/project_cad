//! Every loop a sweep of the solver goes through counts what it visits, so that
//! the counts held by `crates/sketch/src/solver/visits/tests.rs` hide no work:
//! what a visit is, is said there.
//!
//! Each function of the files below has as many counts as it has loops, whether
//! it was there before #1473 or laid since, in a new file of `src/solver/` too.
//! A loop laid in any other file is not seen.

/// The functions of those files a sweep does not go through.
const APART_FROM_A_SWEEP: [&str; 13] = [
    "ownership",
    "weld",
    "solve",
    "settle_once",
    "untouched_blocks",
    "root",
    "worst_error",
    "pinned_points",
    "equations_pinned_by",
    "pulled_elsewhere",
    "arc_equations",
    "ellipse_equations",
    "kept_equations",
];

const THE_SWEEPS: &str = "for iteration in 1..=MAX_ITERATIONS {";

/// The loops of a sweep over its rows, which are what it is made of.
const OVER_THE_ROWS: [&str; 5] = [
    "for index in 0..self.equation_count()",
    "for equation in entry.iter_mut()",
    "for equation in entry.drain(..)",
    "for equation in &mut into[written..]",
    "for mut equation in std::iter::once(equation).chain(held)",
];

/// The files of `src/solver/` that were there before #1473, or came with
/// #1407: read by name below where a sweep goes through them and they loop, or
/// writing rows of a few points. One laid since is read whole.
const THERE_BEFORE: [&str; 14] = [
    "angle_solver.rs",
    "arc_solver.rs",
    "axis_solver.rs",
    "distance_solver.rs",
    "effort.rs",
    "ellipse_solver.rs",
    "hold_solver.rs",
    "kept_solver.rs",
    "orientation.rs",
    "polish.rs",
    "squaring.rs",
    "stall.rs",
    "symmetry_solver.rs",
    "tangent_solver.rs",
];

/// The files a sweep goes through and loops in.
const GONE_THROUGH: [&str; 7] = [
    "equation.rs",
    "rigid.rs",
    "solver.rs",
    "solver/ellipse_solver.rs",
    "solver/kept_solver.rs",
    "sketch/settling/held_size.rs",
    "arc.rs",
];

fn source(file: &str) -> String {
    let path = format!("{}/src/{file}", env!("CARGO_MANIFEST_DIR"));
    let source = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{path} is read"));
    match file {
        "arc.rs" => (source.split_once("What being an arc asks"))
            .expect("the rows of an arc")
            .1
            .to_owned(),
        _ => source,
    }
}

fn laid_since() -> Vec<String> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/solver");
    (std::fs::read_dir(folder).expect("the folder of the solver"))
        .map(|entry| entry.expect("a file of it").file_name())
        .map(|name| name.into_string().expect("a name"))
        .filter(|name| name.ends_with(".rs") && name != "visits.rs")
        .filter(|name| !THERE_BEFORE.contains(&name.as_str()))
        .map(|name| format!("solver/{name}"))
        .collect()
}

#[test]
fn what_loops_in_a_sweep_counts_it() {
    let mut found = 0;
    assert!(source("solver.rs").contains(THE_SWEEPS));
    let named = GONE_THROUGH.map(str::to_owned).into_iter();
    for file in named.chain(laid_since()) {
        let source = source(&file);
        for function in source.split("fn ").skip(1) {
            let name = function.split(['(', '<']).next().unwrap_or_default();
            if APART_FROM_A_SWEEP.contains(&name) {
                continue;
            }
            // What is laid out once, before the first sweep, is no part of one.
            let swept = function.split_once(THE_SWEEPS).map(|(_, swept)| swept);
            let code: Vec<&str> = (swept.unwrap_or(function).lines().map(str::trim))
                .filter(|line| !line.starts_with("//"))
                .collect();
            let loops = (code.iter())
                .filter(|line| line.starts_with("for ") || line.starts_with("while "))
                .filter(|line| !OVER_THE_ROWS.iter().any(|rows| line.starts_with(rows)))
                // Over a list written out there, as long whatever the sketch.
                .filter(|line| !line.contains(" in ["))
                .count();
            let code = code.join("\n");
            let gone_through: usize = [
                ".sum",
                ".fold(",
                ".count()",
                ".for_each(",
                ".any(",
                ".all(",
                ".fill(",
                ".resize(",
                ".retain(",
                ".position(",
                ".collect",
                ".extend_from_slice(",
            ]
            .iter()
            .map(|sign| code.matches(sign).count())
            .sum();
            let counts: usize = ["visits::correcting(", "visits::reading("]
                .iter()
                .map(|count| code.matches(count).count())
                .sum();
            assert!(
                counts >= loops + gone_through,
                "{file}: {name} loops {} times and counts {counts}",
                loops + gone_through
            );
            found += loops + gone_through;
        }
    }
    assert!(found >= 10, "the loops are found: {found}");
}
