"""The parts whose wall touches a face of theirs, as OpenCascade writes them.

Run headless with FreeCAD's own command line, `freecadcmd`, on OpenCascade
8.0.2. Each part is built here, then written by `exportStep`, to
`a_<part>_exported_by_freecad.step` in the folder `FIXTURES` names, or in
`~/.cache/freecad/exports` when it names none. Copy the files beside this
script to replace the ones the tests read.

Where a circle runs through the line two faces touch along, OpenCascade gives
it a vertex of its own at the very place of the line's.
"""

import os

import Part
from FreeCAD import Vector

OUT = os.environ.get("FIXTURES", os.path.expanduser("~/.cache/freecad/exports"))
os.makedirs(OUT, exist_ok=True)

ALONG_X = Vector(1, 0, 0)


def written(part, shape):
    assert shape.isValid(), part
    shape.exportStep(os.path.join(OUT, f"a_{part}_exported_by_freecad.step"))


half_ball = Part.makeSphere(5, Vector(0, 0, 0), Vector(0, 1, 0), 0, 90, 360)
for part, y, z in [
    ("half_ball_bored_along_its_flat_off_its_middle", 1, 2.5),
    ("half_ball_bored_along_its_flat_near_its_middle", 1, 1),
    ("half_ball_bored_a_hair_through_its_flat", 0.99, 2.5),
]:
    written(part, half_ball.cut(Part.makeCylinder(1, 16, Vector(-8, y, z), ALONG_X)))

box = Part.makeBox(20, 16, 10)
written(
    "box_bored_along_its_floor",
    box.cut(Part.makeCylinder(2, 22, Vector(-1, 8, 2), ALONG_X)),
)
written(
    "box_bored_twice_side_by_side",
    box.cut(Part.makeCylinder(2, 12, Vector(6, 8, -1))).cut(
        Part.makeCylinder(2, 12, Vector(10, 8, -1))
    ),
)
written(
    "shaft_bored_along_its_wall",
    Part.makeCylinder(10, 20).cut(Part.makeCylinder(3, 22, Vector(7, 0, -1))),
)
written(
    "box_with_a_boss_reaching_its_edge",
    box.fuse(Part.makeCylinder(3, 5, Vector(17, 8, 10))),
)
written(
    "box_with_a_pocket_reaching_its_edge",
    box.cut(Part.makeCylinder(3, 10, Vector(17, 8, 5))),
)
