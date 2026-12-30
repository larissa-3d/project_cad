# What gives way first

Read this page when the solver has to choose, because a drag or a value asks for what a rule forbids: the order in which rules give way.

What is left to other pages: the cases checked against the code, in [`what_gives_way_cases.md`](what_gives_way_cases.md).

Back to the [sketch index](README.md).

## What gives way first

A gesture that reshapes a drawing — a point dragged, a value typed, a rule
laid, and later the part changing shape under a sketch on its face — leaves
something to give way. Each gesture used to find its own answer (#342, #375,
#422); this is the order every one of them is checked against, set in #445.
From what never gives to what gives first:

1. **The origin.** Never.
2. **Values and rules.** A value typed and a rule that carries none — square,
   parallel, tangent, equal — weigh the same: whatever stands against them
   gives. A point they hold entirely is settled and does not answer the hand.
3. **A corner or an edge of the part**, for a sketch on one of its faces. A
   point laid on a corner follows it and attaches the drawing, as the origin
   does: a trait with no value between two corners is settled. It lets go only
   when the part changes shape so that the values measured from the origin can
   no longer all hold. A point laid on an edge follows it too, but keeps a
   freedom along it, and is settled only once a value places it there.
4. **What is fixed.** **Fixed** keeps a point where it is when a value or a rule
   would move it. It does not attach, so it settles nothing. It gives only
   when nothing else can, and then as few fixed points move as possible; among
   as many, the one nearest the origin stays, and then the one fixed first. The
   hand is the exception: a fixed point grabbed directly follows it, and is
   fixed where it is let go of.
5. **The hand.** The point being dragged goes where the hand takes it and the
   drawing settles around it; where the drawing cannot follow, the point stops
   short rather than anything above giving. A drag is never a case of no choice.
   A shape the drag can neither stretch nor turn — a trait whose length is
   typed and whose direction a rule holds, an ellipse's axis with its length
   and angle given — travels whole with the hand, as a selection moved does
   (#473). Not when it holds a point pinned — fixed, or the origin — that the
   hand did not grab: then the point stops short, and nothing moves (#1041).
   An arc's or an ellipse's centre dragged carries each curve about it whole,
   save one holding an end pinned — fixed, or the origin: that curve gives way
   around its end instead, and a centre left carrying nothing is dragged as a
   point (#1057). A centre that also ends a trait running to that fixed end
   slides along the trait, and stops short of shrinking the curve to nothing
   or turning it inside out: where the curve keeps a tenth of the size the
   press found it at, a second drag taking it further (#1065).
6. **Ordinary points.** Among them, a length no value gives yields before an
   angle no value gives: the shape stretches before it turns. A value typed
   leaves the point nearest the origin where it is and moves the other, and
   changes no size nobody typed on the way: the other point is taken where
   the value says, what lies beyond it goes the whole way, what lies between
   the two stretches, and the solver only mends what is left (#455). Where
   that stretch breaks something already decided — a side typed beside the
   one it stretches — and the other point going alone breaks nothing, it goes
   alone: mending the stretch would move a corner nobody asked to move
   (#530). A distance from a point to a trait goes square to the trait
   (#1434): the point goes, on the side it is drawn on, where an end of the
   trait is the nearest, or the whole trait by both its ends where the point
   is; where only one of the two is held for good, the other goes. It is
   tried in this order (#1439):
   - it goes alone, if that is clean: nothing left to mend, no trait
     reversed, no point across the trait it is measured to;
   - where the solver alone leaves on its line what stays, the better of two
     landings, the one that turns least, then changes the fewest sizes: the
     solver's, if what stays has not slid nor stretched either, and the one
     where the other goes with the rest. The rest is all a rule or a value
     ties to it — a circle resting on the side, the side across typed to the
     same hole — or, where that is not clean, what the solver mends;
   - what was to stay goes, if that is clean;
   - the other goes with the rest, if that is better than the solver alone;
     and last, whatever the solver gave.

   Turning nothing comes before staying: where what was landed turns a trait
   and what was to stay turns less by going itself, cleanly, it goes. A free
   trait nearest the origin goes straight rather than have the point swing the
   arm it hangs on. A point held for good is never carried, and a value the
   solver refuses alone is taken only by a landing that is clean.

   Of two points as near the origin, the one drawn first stays. Construction
   geometry is ordinary here: it settles like the profile, and gives neither
   first nor last (#452 tried otherwise, and was turned down in use).
7. **The way round the drawing was drawn.** It is not a rule, and gives to
   anything above: the hand turns it, a second point holding it turns it, an
   angle typed turns it. Nothing else does — a value that says nothing about
   direction turns nothing, wherever the drawing is nailed (#372).
   A shape drawn from the origin and lying along its axes keeps that way up
   through a rule laid too: a parallel to a free trait turns the trait, not
   the shape, whichever was clicked first. Only the hand, or a value or a rule
   that cannot hold otherwise, turns it off the axes (#471). Two shapes a rule
   ties so that neither can turn alone — a parallel between them — keep one
   way up between them, not none.

A rule laid, or an angle typed, between two things the order ranks alike leaves
**the first one clicked** where it is and brings the second to it — the
length of a trait for **Equal**, the direction of a trait for a square, a
parallel or an angle, a circle's place and size for a tangency. A free point
— one that belongs to nothing — is the exception: it comes onto the trait or
the curve it is laid on whichever was clicked first. A point that belongs to
something follows the clicks like the rest (#548): with « Coïncidence », the
point clicked first stays and the trait comes to it, turning about one of its
ends when sliding it across would squeeze its own shape; the trait clicked
first stays and the point comes onto it, an arc a point was placed on
reshaping to bring it, an arc whose centre it is travelling whole with it.
Only the second one moves, with what it belongs to: nothing else in the
drawing does. The order decides before the clicks do: where holding the first
leaves the rule no way to hold — the second is fixed — the first gives, and
where neither can come the rule is refused.

A point and an arc, a circle or an ellipse land the same way (#554). The point
clicked first stays, and the curve comes to it whole, keeping its size and the
way it is turned, until it passes through the point. When the point then falls
beyond what is drawn — of an arc, or of half an ellipse a cut left — the curve
lengthens a little past it, its opening growing and its radius kept; a circle
only moves. A fillet or a chamfer is no curve of the drawing — it is worked out
from a sharp corner — so the constraint tool cannot land a point on its curve; the
Point tool lays one there, and « Coïncidence » hangs one on its centre or on an
end (#620). Half an ellipse
drawn by its ends ends on its own axis, which no end can
slide off without turning the curve: it does not lengthen, and moves until what
is drawn reaches the point — as does an arc whose shape cannot follow it
lengthening. When the curve alone would bend what it is joined to, its whole
shape comes with it. The curve clicked first stays, and the
point comes onto what is drawn of it, at the nearest place, its shape
following. Either way the point stands a little inside the end — five degrees
round the curve — never on top of it nor made one with it, so as never to read
as a corner it is not. Where the point lands is all that is new: the curve
still holds it on the whole of itself afterwards, an arc on its whole circle.

**A direction comes by turning whole** (#532). An angle typed between two
traits, or « Parallèle » or « Perpendiculaire » laid between them, turns the
shape of the second as a hand would, before anything else moves: no size nobody
typed changes on the way. A rule turns it the short way, an angle on the side
of the first it stands on now.

The shape is the trait and whatever hangs on it: what is drawn joined to it,
what touches it, what is held on it. Never what it is held on: a rectangle
standing on the side of a plate turns about its foot, and the plate stays. It
turns about the one place it hangs at:

- on the first, the corner they share or the foot of a T;
- on something that does not turn, a point held there — on an axis, on a trait
  of another shape — or a trait whose direction is given, by « Horizontale »,
  « Verticale » or an angle to an axis typed;
- on the origin, or a fixed point.

Hanging nowhere, it turns about where the two cross, and failing that about its
point nearest the origin, as a value typed ranks them (#455). An angle typed
against a sketch axis turns the trait's shape the same way, as « Parallèle » and
« Perpendiculaire » to an axis already did (#482).

Turned, the shape is held where it turned while the drawing settles. Where that
cannot land — a corner whose height is typed has to slide — it is let go of
and slides. Where turning cannot land at all, the drawing settles as it lay,
the first one clicked held, as before. A shape held at two places cannot turn
whole: it gives as the order above says, a size nobody typed before a fixed
point. Either way it is never blown up — a free rectangle once grew past two
thousand units for 90° typed against an axis.

The first one clicked is held only while the rule lands. Afterwards the two are
as free as the rule leaves them: a length typed later on the second of two
equal traits changes both, rather than being refused. The rule keeps the order
it was clicked in, so an angle retyped later — clicked either way round —
turns the same trait again, and a part reopened lands every rule where it
landed the first time (#451).

A rule that nothing below it can let hold — it contradicts a value, another
rule or the origin — is **refused**: the drawing is as it was, the history takes
no step, and the message bar reads « Règle impossible : elle contredit le
dessin » (#467). A value refused is still recorded as a step that changes
nothing; a rule is not.
