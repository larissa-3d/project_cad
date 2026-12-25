# Opening an issue

An issue is where the reasoning goes. It is read by whoever picks the work up,
weeks later, and it is the only thing standing between "what was asked" and
"what was built".

**The failure mode is not badly written issues. It is issues written from the
first sentence somebody said.** That sentence is the first idea, not the need.
Written down as-is, it comes back as work that answers the sentence.

Two from this repository, both checkable:

- **#180** said "part.bin caches the whole rebuilt part". Building it had to
  decide two things the issue had not: whether `.bin` meant a binary format,
  and **when** the cache is written. The first answer to the second — at every
  save — was wrong, and was undone once the human said "only when the part is
  closed". Nobody had asked.
- **#178** shipped with three open questions in its body, left to whoever
  implemented it. Two were decisions, not details.

## Before writing a line of it

Ask, and do not write until the answers are in. Writing the issue and asking
afterwards is the same as not asking: the shape is already fixed, and the human
reads their own words back instead of thinking.

1. **What is the software able to do afterwards, seen by the user?** Not the
   mechanism — the gesture, the screen, what appears. If that cannot be said in
   a sentence, the issue is not one issue.
2. **What must not break?** The answer names the tests to keep, and often a
   whole part of the work nobody had counted.
3. **Argue at least one point.** Propose another way of doing it, with what it
   costs, so the human chooses against something rather than by default. The
   aim is not to be right; it is that the decision exists. An issue that only
   repeats the request hides the choice that was never made.
4. **Walk the edge cases out loud, one at a time**, and get an answer for each.
   "And if the face no longer exists?" "And if two of them fit?" "And if the
   file was written by an older version?" One question, one answer, then the
   next: a list of five gets one answer for the easiest of them.
5. **Ask what is out of scope**, and write it down. An issue with no borders is
   an issue that grows in the branch.

**Do not raise old parts or old settings.** The software is in development: a
part drawn earlier that no longer opens, or a saved settings profile that keeps
old colours, is not a problem. Write no line about "parts drawn before this"
(replay, conversion, compatibility) in an issue, and do not ask the question,
until a human brings it up (decided on 2026-09-15; confirmed for the profiles on
2026-11-06, #724, where changed default colours needed no migration of a saved
`settings.json`). When a changed default does not show because of a profile
already saved on one's own machine, put that profile aside before trying.

## Before saying that no issue covers it

Search the closed issues too, with several words: the symptom, the file, the
platform. `gh issue list --state all --search "<words>"`, not one word among
the open ones. A symptom already settled often returns under another number.
On #565 (2026-10-14), two fingerprints of `random_turned_solids` broke the gate
on a Mac; one search for "fingerprint" among the open issues said "none", while
#541, closed, treated the same symptom and had been reopened by #573. The right
move was to read the closest closed issue and open the new one as its follow-up
(#586), naming it.

## A list of bugs in one breath

A report often arrives as several bugs in one loosely punctuated sentence, of
different scope: a real defect of what was just delivered, and symptoms already
described in another issue. On #316 (2026-09-20), three of four points were
word for word in #315, which was in `backlog` precisely because it waited for
#316. Piling all four on the branch in progress would have drowned its pull
request and left #315 with no reason to exist.

Split the list before coding. For each point, look for an issue that covers it
(`gh issue list`, the whole body: the *Out of scope* and *Sits on #n* sections
often hold the answer). Keep on the branch only what belongs to its subject,
and say so. If a blocked issue is freed by the delivery, move its label.

## What the issue says

- **Title**: a sentence saying what the software can do then — the same voice
  as a commit, `An arc keeps its centre when the trait it leans on moves`, not
  `Fix arc bug`.
- **Why now**: what is annoying today, in the user's terms.
- **What it does**, seen from the outside.
- **What must not break.**
- **Out of scope**, explicitly.
- **What was decided on the way**, and what was set aside, with the reason.
  That is the part nobody can reconstruct later.

English, as `AGENTS.md`, *Language*, says; a sentence the user sees is quoted
inside it.

## An issue on the kernel says how likely it is

The kernel can be worked on for ever by curing corner cases: each one cured
turns up others. So an issue on the exact kernel, or on what the STEP reader
hands it, carries one label that says how likely a user is to meet it, and *Why
now* says what that rests on: which gesture, or which real file.

- `odds:very-likely`: a gesture most users make, or a file most programs write.
- `odds:likely`: an ordinary part or file meets it now and then.
- `odds:unlikely`: a real part could meet it, and none is known to.
- `odds:very-unlikely`: met only by a random draw, a file made by hand, or an
  extreme value, such as a gap of a hair or a part half a kilometre from the
  origin. It also carries `parked`.

Between two, take the lower. An issue about tests or tools alone carries none.

The likeliest is worked on first, and an unlikely one only when no likelier one
is ready. A case the kernel declines still gets its issue: opening it is not
doing it.

## An issue that decides rather than builds

Label it `decision`. It carries the options, **what each one costs**, and a
recommendation. Never a neutral catalogue: whoever reads it a month later needs
to know what the person closest to the code thought.

It closes on a decision written down, not on code — and the issues that build
on it come after, naming it.

## When not to interrogate

A typo, a crash with one obvious right behaviour, a rule already written in
`AGENTS.md` that the code breaks: open the issue and get on with it. The
questions above are for an issue about **behaviour**, an **architecture
decision**, or anything with more than one sensible shape.

The test is simple: if two competent people could build two different things
from the sentence, ask.

## One issue, one behaviour

If the answers name three things, that is three issues. Open them, and say in
each what it sits on. An epic carries none of the `todo` / `in-progress` /
`backlog` labels — it is tracked by its sub-issues.

Then hand the work over the way [`open_a_task.md`](open_a_task.md) says: a
branch from the issue, and nothing on `main` any other way.
