# Soundness: the rules every area of a drawing keeps

Nobody can write down the areas of a random drawing, so they have no expected
answer to be held against. What can be written down is what the areas of
**every** drawing must satisfy, whatever is drawn — and a generator of random
drawings that throws them at the walk until one of them breaks a rule. That is
#500, the same idea as [the one for solids](soundness.md) turned on the drawing.

The hand-written scenarios in `crates/sketch/src/regions/tests.rs`,
`arc_regions/tests.rs` and `crates/sketch/tests/` stay: a named case that once
failed is worth more than a random one that passes. This adds the cases nobody
listed.

Everything lives in new files under `crates/sketch/tests/`, which reach
`larissa_sketch` and nothing else — no crate is added, and nothing is borrowed from
`larissa_solid`'s harness: the random numbers, the shrinking and the campaign are
written again in `random_sketches/`, after the same ideas.

## Where each section went

This page is an index. Each section of it is now a page of the agents' tree, short enough to read at once; start from the [index of the pages](agents/README.md) or pick one below.

- [`soundness_rules.md`](agents/sketch/soundness_rules.md): Soundness of a drawing: the rules every area keeps. Sections: The rules, The promises, What the rules cannot see.
- [`soundness_drawings.md`](agents/sketch/soundness_drawings.md): Soundness of a drawing: the drawings and their drags. Sections: The drawings, Values, rules and drags.
- [`soundness_campaigns.md`](agents/sketch/soundness_campaigns.md): Soundness of a drawing: running a campaign and reading a finding. Sections: Running a campaign, Reading a finding, Where a finding goes, What the first campaigns found.
