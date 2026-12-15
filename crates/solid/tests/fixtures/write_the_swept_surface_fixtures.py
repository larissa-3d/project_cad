"""The fixtures whose analytic surfaces are written as swept ones, the way
OpenCascade writes a surface of revolution or of linear extrusion:
`SURFACE_OF_REVOLUTION('',#swept_curve,#axis1_placement)` and
`SURFACE_OF_LINEAR_EXTRUSION('',#swept_curve,#vector)`.

Run from this folder with any Python 3: `python3 -I write_the_swept_surface_fixtures.py`.
It reads four FreeCAD exports beside it and writes four more, every other
instance left as FreeCAD wrote it.

- `a_turned_shaft_with_a_rounded_shoulder_written_with_surfaces_of_revolution.step`,
  `a_turned_shaft_with_a_cone_written_with_surfaces_of_revolution.step` and
  `a_turned_dome_written_with_surfaces_of_revolution.step`: each cylinder a
  line parallel to the axis turned about it, the cone a slanted line, the
  sphere a circle about a point of the axis, the torus a circle about a point
  off it.
  The dome is written three times more, its half ball turned in each of the
  other three ways its axis and its circle can run:
  `a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_axis_and_circle_along_its_own.step`,
  `..._the_ball_s_circle_against_its_own.step` and
  `..._the_ball_s_axis_against_its_own.step`, the first file's ball having
  both against.
- `a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step`: each
  plane a line raised along the plane, the hole's wall its circle raised
  along its axis.

A surface swept the other way faces the other way: a surface of revolution's
normal is the turn's derivative crossed with the curve's, an extrusion's the
curve's crossed with the vector. The surfaces are written in each of the
four ways the axis, or the vector, and the curve can run, in turns; where
the two together turn the normal over, the face's sense is turned over with
it, so that every face still faces where it did. A whole circle about a
point of the axis is the one exception: it sweeps its ball twice over, once
each way, which ISO 10303-42 does not allow, and OpenCascade reads it, in
`StepToGeom::MakeSurfaceOfRevolution`, as the half of the circle on the side
the axis crossed with the circle's normal points to, which faces out
whichever way the two run. Files are written for that reader, so the face of
such a ball keeps the sense FreeCAD gave it.
"""

import re
import sys
from math import cos, sin

WAYS = [(1, 1), (1, -1), (-1, 1), (-1, -1)]


def split(text):
    head, rest = text.split("DATA;\n", 1)
    data, tail = rest.split("ENDSEC;\n", 1)
    starts = [match.start() for match in re.finditer(r"^#\d+ = ", data, re.M)]
    entities = []
    for start, end in zip(starts, starts[1:] + [len(data)]):
        chunk = data[start:end]
        number = int(re.match(r"#(\d+) = ", chunk).group(1))
        entities.append([number, chunk[chunk.index("=") + 2 :].rstrip("\n")])
    return head + "DATA;\n", entities, "ENDSEC;\n" + tail


def flat(body):
    return re.sub(r"\s*\n\s*", "", body)


def real(value):
    if value == 0.0:
        return "0."
    if value == int(value) and abs(value) < 1e15:
        return f"{int(value)}."
    text = f"{value:.13G}"
    if "E" in text:
        mantissa, exponent = text.split("E")
        if "." not in mantissa:
            mantissa += "."
        return f"{mantissa}E{int(exponent):+03d}"
    if "." not in text:
        text += "."
    return text


def triple(values):
    return "(" + ",".join(real(v) for v in values) + ")"


def references(body):
    return [int(r) for r in re.findall(r"#(\d+)", body)]


def coordinates(body):
    return [float(v) for v in re.findall(r"\(([^()]*)\)\s*\)", flat(body))[0].split(",")]


def scaled(vector, factor):
    return [c * factor for c in vector]


def plus(a, b):
    return [x + y for x, y in zip(a, b)]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def tidy(vector):
    return [0.0 if abs(c) < 1e-15 else c for c in vector]


class Sweeper:
    """The file's entities, new ones taken after the surface they serve."""

    def __init__(self, entities):
        self.body = {number: text for number, text in entities}
        self.order = [number for number, _ in entities]
        self.fresh = max(self.order) + 1

    def add(self, after, text):
        number = self.fresh
        self.fresh += 1
        self.body[number] = text
        self.order.insert(self.order.index(after) + 1, number)
        return number

    def drop(self, number):
        del self.body[number]
        self.order.remove(number)

    def placement(self, number):
        origin, axis, reference = references(self.body[number])
        frame = [coordinates(self.body[each]) for each in (origin, axis, reference)]
        for each in (number, origin, axis, reference):
            self.drop(each)
        return frame


class Chain:
    def __init__(self, sweeper, after):
        self.sweeper, self.last = sweeper, after

    def add(self, text):
        self.last = self.sweeper.add(self.last, text)
        return self.last


def revolution(sweeper, surface, way):
    """The surface `surface` written as a curve turned about its axis, the
    axis and the curve each running the way `way` says."""
    text = flat(sweeper.body[surface])
    keyword = text.split("(")[0]
    values = text[text.index("(") + 1 : -2].split(",")
    placement = int(values[1].lstrip("#"))
    numbers = [float(v) for v in values[2:]]
    origin, axis, across = sweeper.placement(placement)
    turn, run = way
    chain = Chain(sweeper, surface)
    curve = chain.add("")
    if keyword in ("CYLINDRICAL_SURFACE", "CONICAL_SURFACE"):
        radius = numbers[0]
        if keyword == "CONICAL_SURFACE":
            lean = numbers[1]
            along = plus(scaled(across, sin(lean)), scaled(axis, cos(lean)))
        else:
            along = axis
        start = chain.add(f"CARTESIAN_POINT('',{triple(plus(origin, scaled(across, radius)))});")
        vector = chain.add("")
        direction = chain.add(f"DIRECTION('',{triple(tidy(scaled(along, run)))});")
        sweeper.body[vector] = f"VECTOR('',#{direction},1.);"
        sweeper.body[curve] = f"LINE('',#{start},#{vector});"
    else:
        if keyword == "SPHERICAL_SURFACE":
            centre, radius = origin, numbers[0]
        else:
            centre, radius = plus(origin, scaled(across, numbers[0])), numbers[1]
        normal = tidy(scaled(cross(across, axis), run))
        frame = chain.add("")
        at = chain.add(f"CARTESIAN_POINT('',{triple(centre)});")
        up = chain.add(f"DIRECTION('',{triple(normal)});")
        out = chain.add(f"DIRECTION('',{triple(across)});")
        sweeper.body[frame] = f"AXIS2_PLACEMENT_3D('',#{at},#{up},#{out});"
        sweeper.body[curve] = f"CIRCLE('',#{frame},{real(radius)});"
    about = chain.add("")
    at = chain.add(f"CARTESIAN_POINT('',{triple(origin)});")
    up = chain.add(f"DIRECTION('',{triple(tidy(scaled(axis, turn)))});")
    sweeper.body[about] = f"AXIS1_PLACEMENT('',#{at},#{up});"
    sweeper.body[surface] = f"SURFACE_OF_REVOLUTION('',#{curve},#{about});"
    return keyword != "SPHERICAL_SURFACE" and turn * run < 0


def extrusion(sweeper, surface, way):
    """The surface `surface` written as a curve raised along a vector, the
    curve and the vector each running the way `way` says."""
    text = flat(sweeper.body[surface])
    keyword = text.split("(")[0]
    values = text[text.index("(") + 1 : -2].split(",")
    placement = int(values[1].lstrip("#"))
    origin, axis, across = sweeper.placement(placement)
    run, rise = way
    chain = Chain(sweeper, surface)
    curve = chain.add("")
    if keyword == "PLANE":
        start = chain.add(f"CARTESIAN_POINT('',{triple(origin)});")
        vector = chain.add("")
        direction = chain.add(f"DIRECTION('',{triple(tidy(scaled(across, run)))});")
        sweeper.body[vector] = f"VECTOR('',#{direction},1.);"
        sweeper.body[curve] = f"LINE('',#{start},#{vector});"
        raised = cross(axis, across)
    else:
        radius = float(values[2])
        frame = chain.add("")
        at = chain.add(f"CARTESIAN_POINT('',{triple(origin)});")
        up = chain.add(f"DIRECTION('',{triple(tidy(scaled(axis, run)))});")
        out = chain.add(f"DIRECTION('',{triple(across)});")
        sweeper.body[frame] = f"AXIS2_PLACEMENT_3D('',#{at},#{up},#{out});"
        sweeper.body[curve] = f"CIRCLE('',#{frame},{real(radius)});"
        raised = axis
    vector = chain.add("")
    direction = chain.add(f"DIRECTION('',{triple(tidy(scaled(raised, rise)))});")
    sweeper.body[vector] = f"VECTOR('',#{direction},1.);"
    sweeper.body[surface] = f"SURFACE_OF_LINEAR_EXTRUSION('',#{curve},#{vector});"
    return run * rise < 0


def rewrite(source, target, kinds, sweep, first_way):
    head, entities, tail = split(open(source).read())
    sweeper = Sweeper(entities)
    faces = [number for number, text in entities if text.startswith("ADVANCED_FACE")]
    way = first_way
    for face in faces:
        surface = references(flat(sweeper.body[face]))[-1]
        if not sweeper.body[surface].split("(")[0] in kinds:
            continue
        kind = sweeper.body[surface].split("(")[0]
        turned_over = sweep(sweeper, surface, WAYS[way % 4])
        if turned_over:
            text = sweeper.body[face]
            sense = ".F." if text.endswith(".T.);") else ".T."
            sweeper.body[face] = text[: -len(".T.);")] + sense + ");"
        print(f"{target}: face #{face} on a {kind} swept {WAYS[way % 4]}, turned over: {turned_over}")
        way += 1
    entities = [[n, sweeper.body[n]] for n in sweeper.order]
    numbers = {number: rank for rank, (number, _) in enumerate(entities, start=1)}
    entities = [
        [numbers[n], re.sub(r"#(\d+)", lambda m: f"#{numbers[int(m.group(1))]}", text)]
        for n, text in entities
    ]
    with open(target, "w") as out:
        out.write(head + "\n".join(f"#{n} = {text}" for n, text in entities) + "\n" + tail)


if __name__ == "__main__":
    folder = sys.argv[1] if len(sys.argv) > 1 else "."
    turned = {"CYLINDRICAL_SURFACE", "CONICAL_SURFACE", "SPHERICAL_SURFACE", "TOROIDAL_SURFACE"}
    for first_way, part in enumerate(
        ["a_turned_shaft_with_a_rounded_shoulder", "a_turned_shaft_with_a_cone", "a_turned_dome"]
    ):
        rewrite(
            f"{folder}/{part}_exported_by_freecad.step",
            f"{folder}/{part}_written_with_surfaces_of_revolution.step",
            turned,
            revolution,
            first_way,
        )
    for first_way, ball in [
        (3, "the_ball_s_axis_and_circle_along_its_own"),
        (0, "the_ball_s_circle_against_its_own"),
        (1, "the_ball_s_axis_against_its_own"),
    ]:
        rewrite(
            f"{folder}/a_turned_dome_exported_by_freecad.step",
            f"{folder}/a_turned_dome_written_with_surfaces_of_revolution_{ball}.step",
            turned,
            revolution,
            first_way,
        )
    rewrite(
        f"{folder}/a_box_with_a_hole_exported_by_freecad.step",
        f"{folder}/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step",
        {"PLANE", "CYLINDRICAL_SURFACE"},
        extrusion,
        0,
    )
