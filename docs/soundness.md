# Soundness: the rules every solid keeps

A geometry kernel has no expected answer to be tested against. Nobody can
write down the faces two tilted cylinders should come out as, so a boolean
cannot be checked the way a function returning a number is. What can be
written down is what **every** result must satisfy, whatever it is — and a
generator of random solids that throws cases at the kernel until one of them
breaks a rule. That is #448.

The scenario tests in `crates/solid/tests/the_exact_kernel_joins_and_cuts.rs` and
`crates/part/tests/extruding.rs` stay: a named case that once failed is worth
more than a random one that passes. This adds the cases nobody listed.

## Where each section went

This page is an index. Each section of it is now a page of the agents' tree, short enough to read at once; start from the [index of the pages](agents/README.md) or pick one below.

- [`random_solids_soundness.md`](agents/solid/random_solids_soundness.md): Soundness of a solid: the rules, the cases and the campaigns. Sections: The rules, The cases, Running a campaign, Reading a finding, Where a finding goes.
