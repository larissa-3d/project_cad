# The exact kernel: how it is held, and where it lives

Read this page when the work touches the rules that hold the exact kernel: the harness's line rule and why it does not fit, the table, the campaign and the listing, and the place of the kernel in `crates/solid/src/brep.rs`.

It holds the sections "How it is held" and "Where it lives".

What is left to other pages: The rules every solid keeps are on [`random_solids_soundness.md`](random_solids_soundness.md).

Back to the [`larissa_solid` index](README.md).

## How it is held

The harness's line rule compares a result's triangles with its inputs'. That
works for a kernel whose result is made of its inputs' own facets, as the
flats' was, and not for the exact kernel, which facets each body afresh: a line grazing a wall sees two
different chords.

- **The table**, per case: the rules on the triangles (closed, uncrossed,
  repeatable); the volume of the triangles against the arithmetic within
  `MESHED`, the slack the maquette gave truck's column (#449), which did not
  come to `main`; the exact volume of the body,
  by the divergence theorem over its exact faces, against the arithmetic; the
  listing verified; the time of the boolean.
- **The campaign**, where there is no arithmetic for a whole case but there is
  for every line: the promise along each of the harness's lines is computed
  from the leaves by arithmetic written in the test — a slab against a
  rectangle or a disc — and combined step by step with `Spans::union` and
  `without`. Against it:
  - the body's exact spans along the same line, at `ALONG_A_LINE`;
  - the triangles' spans, with a slack of the tolerance over the cosine at each
    crossing, a line grazing a cylinder left out and counted;
  - the rules on the triangles, `within_reach` — the result inside the
    leaves' box grown by `G` (`Scale::HAIR` tolerances), the furthest
    decision 8 moves an operand — and the listing.
- **The listing** is checked by `soundness::listed`, written apart from the
  kernel with its own formulas: every edge on the surfaces of the faces beside
  it, every end on its vertex, every vertex on the surfaces around it, loops
  closed, uses balanced. A cone is held to its own meridian, measured to the
  half-line from its apex rather than to the whole line; a loop through the
  apex is closed there, in the listing's own reading, by the turn that
  leaves it going round the axis nought times, and a tip is held to the
  apex as any vertex to its surfaces. A sphere or a torus is held to the
  circle its meridian runs along, to its poles and to the cut of its own
  chart; a loop is weighed with the area form `r·ρ(φ)` rather than an
  angle unrolled at one radius, and a meridian adds nothing
  (`soundness/listed/round.rs`).

## Where it lives

`crates/solid/src/brep.rs` and `brep/`. The profile
vocabulary it reads — `Contour`, `Run`, `Frame` — is `profile.rs`.

It is public inside `larissa_solid` so that the crate's own tests can reach it,
and refused above: `the_exact_kernel_stays_behind_the_body`, in
`crates/app/tests/architecture.rs`, fails on any production file of
`larissa_part` or `larissa_app` that names `larissa_solid::brep`, and
`the_insides_of_the_matter_stay_in_larissa_solid` on any of their tests. What the
rest of the workspace computes with is `Body` (`body.rs`, `body/exact.rs`,
`body/drawn.rs`, `body/section.rs`), which holds the exact body or, behind a
plane the kernel declines to cut along, a clipped drawing of it, and declines
an operation asked of the drawing.

The tests that hold it:

- `crates/solid/tests/a_bored_cylinder_on_two_kernels.rs`, the table: the
  exact kernel on #498's cases, OpenCascade quoted from #447;
- `the_exact_kernel_joins_and_cuts.rs`, the same cases counted by hand, and
  the cuts along a conic of #552 held to their arithmetic: a hole square to
  a slanted face out through the floor, a shaft cut at a slant, a point cut
  across, through its tip and parallel to its slope;
- `the_exact_kernel_turns.rs`, turns held to Pappus's volume and to the same
  profile cut into annular slabs, each raised and joined, along a grid of
  lines; chamfers, points and countersinks held to the arithmetic, and what
  a cone cannot meet declined or passed over; its smoke campaign of turned leaves and prisms under `--ignored`,
  compiled only with `--features campaigns`;
- `the_exact_kernel_turns_an_arc.rs`, a profile holding an arc turned
  into a sphere or a torus, held to Pappus's volume and to the coaxial
  pairs it meets, and the pairs it declines named;
- `random_turned_solids.rs`, #448's harness drawing turns among prisms,
  slanted ones in a draw of their own (`Case::drawn_slanted`), tools on
  leaning planes in another (`Case::drawn_tilted`), and profiles holding
  arcs in a draw of their own (`Case::drawn_rounded`,
  `Case::drawn_rounded_off_the_lattice`), on the exact
  kernel and through `Body`, its fast cases in the gate and its
  campaigns under `--ignored`, compiled only with `--features campaigns`;
- `random_exact_solids.rs`, the harness on the exact kernel, and on it again
  through `Body` as the application computes with it (`Application`), its
  campaigns under `--ignored` and compiled only with `--features campaigns`;
- `what_the_exact_campaigns_found_in_the_kernel.rs`,
  `what_the_exact_campaigns_found_in_the_triangles.rs` and
  `the_tangency_band.rs`, what the campaigns found, still failing ones under
  `#[ignore]` with their reason;
- `a_crescent_s_tip_under_a_plane.rs`, `a_plane_a_hair_from_a_face.rs`,
  `a_surface_a_hair_from_a_line_of_touch.rs` and
  `a_rim_grazing_a_ruling_of_touch.rs`, the seeds the campaigns of 5 October
  2026 failed, shrunk and gathered by what breaks them, ignored with their
  reason; those the triangles draw badly are with the triangles' findings;
- `a_plane_a_hair_off_square_to_a_wall.rs`, decision 11 held to the
  arithmetic: a post cut a ten-millionth of a degree off square, a bore cut
  a hair off along its axis, a tool a hair off a bore of its radius merged
  onto it;
- `two_walls_at_any_angle.rs`, holes slanted at 30° and 80° through a
  shaft held to a quadrature, square and parallel pairs pinned to their
  bits, and decisions 2 and 11 for walls; `random_walls_at_any_angle.rs`,
  #448's harness drawing walls at any angle, the campaigns' seeds shrunk,
  and the families #707 holds under `#[ignore]` with their reason.
