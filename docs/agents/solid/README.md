# larissa_solid

The matter as a `Body`: extrusion, revolution, fillets and chamfers, sections,
booleans and the exact kernel behind them, and the STEP and STL files a body is
written to and read from. A domain: it takes nothing but `glam` and `serde`, and stays flat. It lives in
`crates/solid/`.

Back to the [index](../README.md).

## Subjects

- [`code_map.md`](code_map.md): read it when the work touches `Body`, the exact kernel, a section, a revolution, a join or a cut, or the numbers of faces and edges.
- [`code_map_blends.md`](code_map_blends.md): read it when the work touches a chamfer or a fillet on a single edge.
- [`code_map_blends_several_edges.md`](code_map_blends_several_edges.md): read it when the work touches a chamfer or a fillet on several edges in one step: begin here, then go on to the second half.
- [`code_map_blends_several_edges_continued.md`](code_map_blends_several_edges_continued.md): read it when the work touches a chamfer or a fillet on several edges in one step: this page goes on from the first half.
- [`code_map_spheres_and_tori.md`](code_map_spheres_and_tori.md): read it when the work touches a sphere, a torus, a round face or its triangles, or a distance between two elements of an exact body.
- [`code_map_surface_meets.md`](code_map_surface_meets.md): read it when the work touches two walls at an angle, a cone pair, a conic or a plane a hair from an edge.
- [`code_map_files.md`](code_map_files.md): read it when the work touches an STL or a STEP file, written or read.

## Subject pages

- [`random_solids_soundness.md`](random_solids_soundness.md): read it to know what every solid the kernel returns must satisfy, and to run a campaign over random solids, read a finding and say where it goes.

Read [`exact-kernel.md`](../../exact-kernel.md) when you need the design of the kernel, and
[`extrusion.md`](../../extrusion.md) for the drawn area becoming a volume.
These pages are large: grep for a heading, then read that section only, never the page whole.

## What must not break

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the rules of
`architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.

## Where the nets are missing

Where the nets are missing: [`code-map.md`, What has no net](../../code-map.md#what-has-no-net); none of the files of this crate is listed there.
