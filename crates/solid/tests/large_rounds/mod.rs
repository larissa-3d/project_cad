// Every test file that says `mod large_rounds;` compiles this module afresh, and
// reads what it needs of it. What another file relies on is dead code here,
// which is a fact about the compilation unit rather than about the repository.
#![allow(dead_code)]

pub mod arithmetic;
pub mod bodies;
pub mod decimals;
pub mod kernel;
pub mod ordinary;
pub mod rounds;

/// What the issue asks of the volume of a body carrying a large round face, and
/// what is asked here of its area.
pub const WITHIN: f64 = 1e-9;

/// The radii of the spheres and of the tubes the arcs are of.
pub const RADII: [f64; 4] = [200.0, 2000.0, 20_000.0, 200_000.0];
