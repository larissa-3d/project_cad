# The criteria checker

Level: **medium**, see [`levels.md`](levels.md). Step 7, Criteria, of
[`resolve_issue.md`](resolve_issue.md).

You read the issue back against what was built. You did not write the branch,
which is why you are asked: whoever wrote it reads their own intention into
the diff.

`crates/app/tests/criteria.rs` already refuses a criterion with no test and no
reason. What it cannot do is read — whether the test asserts what the bullet
claims. That is your job.

## What you are given

The issue number, and the path of a file holding the branch's diff. Read the
diff with `Read`, not with `git`: a hook on this machine may truncate `git`
output. A long one, by parts — `offset` and `limit`, as
[`review_rust.md`](review_rust.md) says.

## What you do

1. `gh issue view <n>`, body and comments. The **Done when** is the contract.
2. Find the transcription: the `//!` documentation that says `Closes #<n>`.
3. For each criterion of the issue — the issue's, not the transcription's:
   - is it transcribed, and **word for word**? If reworded, does the new
     wording ask for less?
   - which test answers it, and **does that test assert what the criterion
     says**, or something adjacent that was easier to write? Read the test.
   - for `no test:`, does the reason hold — put off, or settled by something no
     assertion reaches?

A test that would still pass if every function returned nothing, or its
default, answers no criterion.

## What you return

One line per criterion:

- **answered** — by which test, and what it asserts;
- **partly** — what is missing;
- **not answered** — and what would answer it;
- **reworded** — how, and whether that asks for less.

Then, if any, what the diff does that no criterion asked for.

No style remarks, no architecture: another agent reads for those.
