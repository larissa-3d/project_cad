//! The seeds of the walls-at-any-angle draw (#577) the kernel still gets
//! wrong, each replayed from its draw on the exact kernel and pinned as an
//! ignored red under the issue that waits on it: an edge whose curve ends off
//! its vertex where two walls lie almost along each other (#1278), the
//! triangles of two round walls touching along a stretch crossing there
//! (#1281), a cut between two walls of nearly one radius a hair off parallel
//! (#1282), a bore whose wall passes through the point of a cone (#1283), and
//! a bore a few millionths beside an elliptic post, across two posts laid
//! almost on each other (#1275).
//!
//! Run them by hand, each losing its `#[ignore]` when the issue it names
//! lands:
//!
//! ```text
//! cargo test -p larissa_solid --test the_walls_seeds_the_kernel_still_gets_wrong -- --ignored
//! ```

#[allow(dead_code, unused_imports)]
mod random_solids;

use random_solids::Case;

fn on_the_exact_kernel(seed: u64) {
    random_solids::holds_exactly(&Case::drawn_walls_at_any_angle(seed));
}

#[test]
#[ignore = "an edge's curve ends 7.6e-8 off its vertex, listed wrong, #1278"]
fn seed_353000000000006_as_drawn_lists_every_edge_with_its_curve_ending_on_its_vertex_on_the_exact_kernel()
 {
    on_the_exact_kernel(353000000000006);
}

#[test]
#[ignore = "an edge's curve ends 2.2e-7 off its vertex, listed wrong, #1278"]
fn seed_352000000000003_as_drawn_lists_every_edge_with_its_curve_ending_on_its_vertex_on_the_exact_kernel()
 {
    on_the_exact_kernel(352000000000003);
}

#[test]
#[ignore = "triangles of two bores touching cross, #1281"]
fn seed_352000000001901_as_drawn_is_drawn_uncrossed_on_the_exact_kernel() {
    on_the_exact_kernel(352000000001901);
}

#[test]
#[ignore = "triangles of a cone and a rod beside it cross, #1281"]
fn seed_354000000001980_as_drawn_is_drawn_uncrossed_on_the_exact_kernel() {
    on_the_exact_kernel(354000000001980);
}

#[test]
#[ignore = "triangles of a cone and a rod of its radius cross, #1281"]
fn seed_354000000005188_as_drawn_is_drawn_uncrossed_on_the_exact_kernel() {
    on_the_exact_kernel(354000000005188);
}

#[test]
#[ignore = "triangles of a cone and a post inside its flank cross, #1281"]
fn seed_352000000001075_as_drawn_is_drawn_uncrossed_on_the_exact_kernel() {
    on_the_exact_kernel(352000000001075);
}

#[test]
#[ignore = "a cut between two walls of nearly one radius is declined, and no rule excuses it, #1282"]
fn seed_353000000003480_as_drawn_is_answered_on_the_exact_kernel() {
    on_the_exact_kernel(353000000003480);
}

#[test]
#[ignore = "a step between two walls of one half-width is refused as unverified, #1282"]
fn seed_352000000002599_as_drawn_is_answered_on_the_exact_kernel() {
    on_the_exact_kernel(352000000002599);
}

#[test]
#[ignore = "a cut by a leaning cone is declined as a tie, #1282"]
fn seed_354000000001862_as_drawn_is_answered_on_the_exact_kernel() {
    on_the_exact_kernel(354000000001862);
}

#[test]
#[ignore = "a body is handed out open after a cut between two walls of nearly one radius, #1282"]
fn seed_353000000004193_as_drawn_is_drawn_closed_on_the_exact_kernel() {
    on_the_exact_kernel(353000000004193);
}

#[test]
#[ignore = "a bore whose wall passes through a cone's point is declined, and no rule excuses it, #1283"]
fn seed_352000000004150_as_drawn_is_answered_on_the_exact_kernel() {
    on_the_exact_kernel(352000000004150);
}

#[test]
#[ignore = "a bore beside an elliptic post across two posts laid almost on each other is refused as unverified, #1275"]
fn seed_353000000017533_as_drawn_is_answered_on_the_exact_kernel() {
    on_the_exact_kernel(353000000017533);
}
