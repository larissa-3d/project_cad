"""The fixtures whose edges are trimmed curves and polylines, whose faces are
offset surfaces, and those written again in inches, every other instance left
as FreeCAD wrote it.

Run from this folder with any Python 3:
`python3 -I write_the_trimmed_offset_and_inch_fixtures.py`.

- `a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step`:
  FreeCAD's box with a hole, each straight edge written in turn as a
  `TRIMMED_CURVE` of its line trimmed at its two ends by points, by
  parameters, or by both against a line running the other way with
  `sense_agreement` false, or as a `POLYLINE` of its two ends; each rim of
  the hole as a `TRIMMED_CURVE` of its circle, the one from 0 to 2π along it,
  the other from 2π to 0 against a circle turning the other way.
- `a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces.step`:
  FreeCAD's box with a hole, each plane an `OFFSET_SURFACE` of a parallel
  plane 5 away, facing either way, offset by 5 or by -5 along that plane's
  own normal, and the hole's wall an offset by -3 of a cylinder of radius 9;
  each face's sense turned over where the plane it is offset from faces the
  other way. Written again in inches, with
  `a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step`.
- `a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces.step`: FreeCAD's
  turned dome, its planes offsets of parallel planes, its wall an offset by 5
  of a cylinder of radius 10, its half ball an offset by -5 of a ball of
  radius 20.
- `a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step`: the
  box whose faces are offsets, its top offset from a B-spline surface bulging
  over the box rather than from a plane.
"""

import math
import re
import sys

INCH = 25.4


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
    return "(" + ",".join(real(0.0 if abs(v) < 1e-15 else v) for v in values) + ")"


def references(body):
    return [int(r) for r in re.findall(r"#(\d+)", body)]


def coordinates(body):
    return [float(v) for v in re.findall(r"\(([^()]*)\)\s*\)", flat(body))[0].split(",")]


def plus(a, b):
    return [x + y for x, y in zip(a, b)]


def minus(a, b):
    return [x - y for x, y in zip(a, b)]


def scaled(a, k):
    return [x * k for x in a]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


class File:
    def __init__(self, path):
        self.head, entities, self.tail = split(open(path).read())
        self.body = {number: flat(text).rstrip(";") for number, text in entities}
        self.order = [number for number, _ in entities]
        self.fresh = max(self.order) + 1

    def keyword(self, number):
        return self.body[number].split("(")[0]

    def add(self, after, text):
        number = self.fresh
        self.fresh += 1
        self.body[number] = text
        self.order.insert(self.order.index(after) + 1, number)
        return number

    def point(self, number):
        return coordinates(self.body[number])

    def placement(self, number):
        origin, axis, across = references(self.body[number])
        return self.point(origin), self.point(axis), self.point(across)

    def faces(self):
        return [n for n in self.order if self.keyword(n) == "ADVANCED_FACE"]

    def turn_over(self, face):
        text = self.body[face]
        sense = ".F." if text.endswith(".T.)") else ".T."
        self.body[face] = text[: -len(".T.)")] + sense + ")"

    def write(self, path):
        numbers = {number: rank for rank, number in enumerate(self.order, start=1)}
        lines = [
            f"#{numbers[n]} = "
            + re.sub(r"#(\d+)", lambda m: f"#{numbers[int(m.group(1))]}", self.body[n])
            + ";"
            for n in self.order
        ]
        with open(path, "w") as out:
            out.write(self.head + "\n".join(lines) + "\n" + self.tail)


class Chain:
    def __init__(self, file, after):
        self.file, self.last = file, after

    def add(self, text):
        self.last = self.file.add(self.last, text)
        return self.last

    def point(self, xyz):
        return self.add(f"CARTESIAN_POINT('',{triple(xyz)})")

    def direction(self, xyz):
        return self.add(f"DIRECTION('',{triple(xyz)})")

    def placement(self, origin, axis, across):
        frame = self.add("")
        at, up, out = self.point(origin), self.direction(axis), self.direction(across)
        self.file.body[frame] = f"AXIS2_PLACEMENT_3D('',#{at},#{up},#{out})"
        return frame


def trimmed(source, target):
    file = File(source)
    edges = [n for n in list(file.order) if file.keyword(n) == "EDGE_CURVE"]
    straight = circular = 0
    for edge in edges:
        start, end, curve = references(file.body[edge])[:3]
        a = file.point(references(file.body[start])[0])
        b = file.point(references(file.body[end])[0])
        chain = Chain(file, curve)
        if file.keyword(curve) == "LINE":
            origin, vector = references(file.body[curve])
            way = file.point(references(file.body[vector])[0])
            at = lambda p: dot(minus(p, file.point(origin)), way)
            kind = straight % 5
            straight += 1
            if kind == 4:
                one, other = chain.point(a), chain.point(b)
                file.body[curve] = f"POLYLINE('',(#{one},#{other}))"
                continue
            basis = chain.add("")
            if kind == 3:
                line_at = chain.point(b)
                direction = chain.direction(scaled(way, -1.0))
                trims = (
                    f"(#{chain.point(a)},PARAMETER_VALUE({real(math.dist(a, b))}))",
                    f"(#{chain.point(b)},PARAMETER_VALUE(0.))",
                    ".F.",
                    ".CARTESIAN.",
                )
            else:
                line_at = chain.point(file.point(origin))
                direction = chain.direction(way)
                if kind == 0:
                    trims = (f"(#{chain.point(a)})", f"(#{chain.point(b)})", ".T.", ".CARTESIAN.")
                elif kind == 1:
                    trims = (
                        f"(PARAMETER_VALUE({real(at(a))}))",
                        f"(PARAMETER_VALUE({real(at(b))}))",
                        ".T.",
                        ".PARAMETER.",
                    )
                else:
                    trims = (
                        f"(#{chain.point(a)},PARAMETER_VALUE({real(at(a))}))",
                        f"(#{chain.point(b)},PARAMETER_VALUE({real(at(b))}))",
                        ".T.",
                        ".PARAMETER.",
                    )
            vector_of = chain.add(f"VECTOR('',#{direction},1.)")
            file.body[basis] = f"LINE('',#{line_at},#{vector_of})"
        elif file.keyword(curve) == "CIRCLE":
            frame, radius = references(file.body[curve])[0], file.body[curve].split(",")[-1][:-1]
            origin, axis, across = file.placement(frame)
            basis = chain.add("")
            if circular == 0:
                placement = chain.placement(origin, axis, across)
                trims = ("(PARAMETER_VALUE(0.))", "(PARAMETER_VALUE(6.28318530718))", ".T.", ".PARAMETER.")
            else:
                placement = chain.placement(origin, scaled(axis, -1.0), across)
                trims = ("(PARAMETER_VALUE(6.28318530718))", "(PARAMETER_VALUE(0.))", ".F.", ".PARAMETER.")
            circular += 1
            file.body[basis] = f"CIRCLE('',#{placement},{radius})"
        else:
            continue
        first, second, sense, master = trims
        file.body[curve] = f"TRIMMED_CURVE('',#{basis},{first},{second},{sense},{master})"
    drop_unreferenced(file)
    file.write(target)


def drop_unreferenced(file):
    while True:
        used = {r for n in file.order for r in references(file.body[n])}
        loose = [
            n
            for n in file.order
            if n not in used
            and file.keyword(n) in ("CARTESIAN_POINT", "DIRECTION", "VECTOR", "AXIS2_PLACEMENT_3D", "LINE", "CIRCLE", "PLANE", "CYLINDRICAL_SURFACE", "SPHERICAL_SURFACE")
        ]
        if not loose:
            return
        for n in loose:
            file.order.remove(n)
            del file.body[n]


PLANE_WAYS = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]


def offsets(source, target, cylinder, sphere):
    """Each plane offset from a parallel plane 5 away, which faces the
    plane's way or the other, by 5 or -5; the cylinder from one of radius
    `cylinder[0]` by `cylinder[1]`, the sphere from one of radius `sphere[0]`
    by `sphere[1]`."""
    file = File(source)
    planes = 0
    for face in file.faces():
        surface = references(file.body[face])[-1]
        kind = file.keyword(surface)
        frame = references(file.body[surface])[0]
        origin, axis, across = file.placement(frame)
        chain = Chain(file, surface)
        basis = chain.add("")
        if kind == "PLANE":
            facing, along = PLANE_WAYS[planes % 4]
            planes += 1
            distance = 5.0 * along
            normal = scaled(axis, facing)
            placement = chain.placement(minus(origin, scaled(normal, distance)), normal, across)
            file.body[basis] = f"PLANE('',#{placement})"
            if facing < 0:
                file.turn_over(face)
        elif kind == "CYLINDRICAL_SURFACE":
            radius, distance = cylinder
            placement = chain.placement(origin, axis, across)
            file.body[basis] = f"CYLINDRICAL_SURFACE('',#{placement},{real(radius)})"
        elif kind == "SPHERICAL_SURFACE":
            radius, distance = sphere
            placement = chain.placement(origin, axis, across)
            file.body[basis] = f"SPHERICAL_SURFACE('',#{placement},{real(radius)})"
        else:
            raise ValueError(kind)
        file.body[surface] = f"OFFSET_SURFACE('',#{basis},{real(distance)},.F.)"
    drop_unreferenced(file)
    file.write(target)
    return file


def spline_top(source, target):
    """The top of the box offset from a B-spline surface of degree two each
    way over the box's top, its middle pole raised 8."""
    file = File(source)
    for face in file.faces():
        surface = references(file.body[face])[-1]
        basis = references(file.body[surface])[0]
        if file.keyword(basis) != "PLANE":
            continue
        origin, axis, _ = file.placement(references(file.body[basis])[0])
        distance = float(file.body[surface].split(",")[2])
        if abs(axis[2]) == 1.0 and plus(origin, scaled(axis, distance))[2] == 20.0:
            break
    else:
        raise ValueError("no top")
    chain = Chain(file, basis)
    rows = []
    for x in (0.0, 20.0, 40.0):
        row = []
        for y in (0.0, 15.0, 30.0):
            z = origin[2] + (8.0 if (x, y) == (20.0, 15.0) else 0.0)
            row.append(f"#{chain.point([x, y, z])}")
        rows.append("(" + ",".join(row) + ")")
    file.body[basis] = (
        f"B_SPLINE_SURFACE_WITH_KNOTS('',2,2,({','.join(rows)}),.UNSPECIFIED.,.F.,.F.,.F.,"
        "(3,3),(3,3),(0.,1.),(0.,1.),.UNSPECIFIED.)"
    )
    drop_unreferenced(file)
    file.write(target)


LENGTHS = {
    "CARTESIAN_POINT": "points",
    "CIRCLE": 1,
    "CYLINDRICAL_SURFACE": 1,
    "SPHERICAL_SURFACE": 1,
    "OFFSET_SURFACE": 1,
    "VECTOR": 1,
}


def in_inches(source, target):
    file = File(source)
    for n in file.order:
        text = file.body[n]
        kind = file.keyword(n)
        if kind == "CARTESIAN_POINT":
            file.body[n] = f"CARTESIAN_POINT('',{triple(scaled(coordinates(text), 1.0 / INCH))})"
        elif kind in LENGTHS:
            head, values = text.split("(", 1)
            values = values[:-1].split(",")
            rank = len(values) - 1 if kind != "OFFSET_SURFACE" else 2
            values[rank] = real(float(values[rank]) / INCH)
            file.body[n] = f"{head}({','.join(values)})"
        elif kind == "UNCERTAINTY_MEASURE_WITH_UNIT":
            value = float(re.search(r"LENGTH_MEASURE\(([^)]*)\)", text).group(1))
            file.body[n] = re.sub(
                r"LENGTH_MEASURE\([^)]*\)", f"LENGTH_MEASURE({real(value / INCH)})", text
            )
    millimetre = next(n for n in file.order if "SI_UNIT(.MILLI.,.METRE.)" in file.body[n])
    measure = file.add(millimetre, "")
    metric = file.add(measure, "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )")
    exponents = file.add(metric, "DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.)")
    file.body[measure] = f"LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(25.4),#{metric})"
    file.body[millimetre] = (
        f"( CONVERSION_BASED_UNIT('INCH',#{measure}) LENGTH_UNIT() NAMED_UNIT(#{exponents}) )"
    )
    file.write(target)


if __name__ == "__main__":
    folder = sys.argv[1] if len(sys.argv) > 1 else "."
    box = f"{folder}/a_box_with_a_hole_exported_by_freecad.step"
    trimmed(box, f"{folder}/a_box_with_a_hole_whose_edges_are_trimmed_curves_and_polylines.step")
    offset_box = f"{folder}/a_box_with_a_hole_whose_faces_are_offsets_of_analytic_surfaces.step"
    offsets(box, offset_box, (9.0, -3.0), None)
    in_inches(offset_box, offset_box.replace(".step", "_in_inches.step"))
    offsets(
        f"{folder}/a_turned_dome_exported_by_freecad.step",
        f"{folder}/a_turned_dome_whose_faces_are_offsets_of_analytic_surfaces.step",
        (10.0, 5.0),
        (20.0, -5.0),
    )
    spline_top(
        offset_box, f"{folder}/a_box_with_a_hole_whose_top_is_an_offset_of_a_b_spline_surface.step"
    )
    extruded = f"{folder}/a_box_with_a_hole_written_with_surfaces_of_linear_extrusion.step"
    in_inches(extruded, extruded.replace(".step", "_in_inches.step"))
