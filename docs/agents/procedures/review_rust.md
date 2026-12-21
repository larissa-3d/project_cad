# Reviewing before committing

Review the **diff**, not the file. For each point below the question is "does my
change introduce this", not "does the repository contain this".

**Read the diff by its stat first.** `git diff --stat`, then
`git diff -- <file>` one file at a time, the biggest changes first; never the
whole branch into the context at once — `git diff --cached` of one has run past 100,000
characters, and every later call reads them again. A diff handed to another
agent goes in a file, as [`resolve_issue.md`](resolve_issue.md) says, and
whoever opens that file reads it by parts, with `Read`'s `offset` and `limit`.

## Size and responsibility

The budget of lines per file is held by the gate and written in
[`docs/code-layout.md`](../../code-layout.md), *The budget*. It does not count
the module documentation, the lines that start with `//!`: a file can describe
its module in full, and only its code is weighed. The files
already over it are named in `FILES_ALLOWED_TO_REACH_OUTSIDE`'s neighbour
`FILES_OVER_THE_LINE_BUDGET`, each with the length it had the day the rule
landed. Read that list to calibrate against, rather than a figure written here
that a `cargo fmt` would falsify — it also says which files are the largest, and
it is the only place that says so without going stale.

- [ ] Is the file I touched growing again? If so, could what I am adding live
      elsewhere?
- [ ] Did a file fall back under the budget? Then drop its entry from the test — that
      is the result, and it is worth saying in the commit message.
- [ ] Does a function run past a screen? Does it do more than one thing?
- [ ] Did I add a parameter to a function that already had five? That is usually
      a missing struct.
- [ ] Does a new type carry fields that only matter half the time? That is two
      types, not one.

## What should raise an eyebrow

- [ ] `unwrap()`, `expect()` or `panic!()` outside test code. Inside a test,
      `expect("the file exists")` is normal and wanted.
- [ ] `pub` added by reflex. A field or function not used outside its module
      stays private — that is what lets it change later.
- [ ] `==` between two `f64`. Always a tolerance, chosen and justified.
- [ ] `as f32` or `as f64` far from a boundary. The conversion happens at the
      last moment, crossing to the GPU or to `egui`.
- [ ] An allocation (`Vec::new`, `to_string`, `collect`) inside a paint or
      hit-test loop that runs every frame.
- [ ] `clone()` to quiet the borrow checker. Often a reference does; otherwise
      the split is wrong.
- [ ] An error variant carrying a free `String` — the caller can decide nothing.
      See [`architecture_solid.md`](architecture_solid.md), *Errors*.
- [ ] An `enum` of constants replaced by bare integers or strings.

## The architecture

The gate runs `crates/app/tests/architecture.rs`, so a violation of the crate
graph, of the folder rules, of a line budget or of a name fails on its own.

What the test cannot see:

- [ ] Did a geometry rule end up in `crates/app/` rather than in `larissa_sketch` or
      `larissa_solid`? The test checks dependencies, not where a rule lives.
- [ ] Is a new mode a variant of `Screen` with its own `screens/<mode>/` folder,
      or a branch grafted somewhere else?
- [ ] Is a new file in the folder its role calls for, or in whichever one was
      already open? See [`docs/code-layout.md`](../../code-layout.md).
- [ ] Is a trait in `ports/` a genuine need of the layer, or the concrete type
      renamed with one implementor and no second one in sight?
- [ ] Does the decision in a `view.rs` belong in the presenter? Anything you
      cannot test without opening a window is in the wrong file.
- [ ] Would this widget serve a second screen? Then it is a `ui/` primitive, not
      a local one.
- [ ] **Did a ratchet figure go up?** Lowering one is a result; raising one
      empties the file of meaning and is a decision for the human.

## The project's rules

- [ ] **No comments**, except for what the code cannot say: a constraint
      invisible from the file, a discarded alternative that would be tried again
      without the note, a rule coming from outside the code. A paraphrase of the
      line below is deleted, not rewritten. The story of your own change goes in
      the commit message.
- [ ] **Never a comment on a test.** The test name is the sentence.
- [ ] The language rule held — `AGENTS.md`, *Language*: English everywhere a
      developer reads, French only in `larissa_app`, a named case below it.
- [ ] `larissa_part` imports no interface crate.
- [ ] Files and folders named as `docs/code-layout.md`, *The role is the
      folder* and *Names*, asks: the folder carries the role, never a suffix,
      and no name that says nothing.
- [ ] No feature, crate or abstraction that was not asked for. This project
      grows by small, explicitly requested steps.

## The tests

- [ ] Does the added behaviour have a test? If it touches `solver.rs`,
      `constraints.rs` or `crates/app/`, is there first a test that
      characterises what exists?
- [ ] Does the test describe an observable **behaviour** through the public
      interface, or the implementation? A test that breaks when a private
      function is renamed was testing the wrong thing.
- [ ] Would the test still pass if every function it reaches returned nothing,
      or its default? Then it checks nothing.
- [ ] Is the test name a sentence saying what the software does?
- [ ] Was a tolerance widened to make a red test pass? If so there is a bug
      underneath — stop there.
- [ ] If this was a refactor: did any test's assertions change? They should not
      have. See [`refactor_rust.md`](refactor_rust.md).

## What the issue asked for

Last, and the one nothing in the gate can do for you. Open the issue —
`gh issue view <n>` — and read its **Done when** against the diff, not against
your memory of the afternoon.

- [ ] Does each criterion have something in this diff that answers it, and can
      you name it? A test, or a reason there is none.
- [ ] Does the named test assert what the criterion claims, or something
      adjacent that was easier to write? `criteria.rs` checks that a test by
      that name exists; it cannot read it.
- [ ] Did the transcription reword a criterion on the way in? Say so rather than
      quietly keeping the easier wording.
- [ ] Is a criterion answered by nothing? Then the pull request delivers less
      than the issue asked, and the body says which — that is not a failure, it
      is the only way the next reader finds out.

#314 passed the gate and was answered *"It works, but it is not what was
asked"*. No test catches that, because the test was written against what was
built.

## Before validating

```sh
scripts/verify.sh
```

`cargo fmt --all --check`, `clippy -D warnings`, then `cargo test --workspace`,
what a push runs. The tests are the CI's: run `cargo test --workspace` first
when the change reaches beyond one crate, to save a round trip.

For an independent read, the
[`review-architecture-rust`](review_architecture_rust.md) subagent applies this
page and the [architecture](README.md#the-architecture-in-five-pages) pages to a diff, in a
separate context — whoever just wrote the
code is badly placed to judge it.
