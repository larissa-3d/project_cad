"""The fixtures whose B-spline edges run between a face and itself, or
between two faces on one surface, written the way OpenCascade 8.0 writes a
file for FreeCAD: no curve on a surface around an edge, every instance
numbered in the order it is written.

Run from this folder with any Python 3: `python3 -I write_the_seam_fixtures.py`.

- `a_chamfered_shaft_whose_seams_are_written_as_b_splines.step` is
  `a_chamfered_shaft_exported_by_freecad.step` with the seam of its wall, a
  line, written as a B-spline of degree one from end to end, as OpenCascade
  writes a line it converts, and the seam of its chamfer as a B-spline of
  degree three whose poles stand evenly along the ruling.
- `a_shaft_split_in_halves_along_b_spline_edges.step` is written whole: a
  shaft of radius 10 standing from 0 to 30 about Z, its wall two faces, the
  half on the side of +Y and the half on the side of -Y, each on a
  cylindrical surface of its own, the two equal; its ends two discs, each
  bounded by two half circles. The two rulings parting the halves, at +X and
  at -X, are B-splines: of degree one, and of degree two on three poles.
"""

import math
import re
import sys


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


def point(xyz):
    return f"CARTESIAN_POINT('',({','.join(real(c) for c in xyz)}));"


def spline(degree, poles, multiplicities, knots):
    references = ",".join(f"#{pole}" for pole in poles)
    return (
        f"B_SPLINE_CURVE_WITH_KNOTS('',{degree},({references}),.UNSPECIFIED.,.F.,.F.,"
        f"({','.join(str(m) for m in multiplicities)}),({','.join(real(k) for k in knots)}),"
        ".UNSPECIFIED.);"
    )


def point_of(body):
    return [float(v) for v in re.findall(r"\(([^()]*)\)\s*\)", flat(body))[0].split(",")]


def renumbered(entities):
    numbers = {number: rank for rank, (number, _) in enumerate(entities, start=1)}
    return [
        [numbers[number], re.sub(r"#(\d+)", lambda m: f"#{numbers[int(m.group(1))]}", body)]
        for number, body in entities
    ]


def write(target, head, entities, tail):
    lines = [f"#{number} = {body}" for number, body in entities]
    with open(target, "w") as out:
        out.write(head + "\n".join(lines) + "\n" + tail)


def seams(source, target):
    """Each line a face runs along twice rewritten as a B-spline: of degree
    one for the first, of degree three for the next."""
    head, entities, tail = split(open(source).read())
    body = {number: text for number, text in entities}
    order = [number for number, _ in entities]
    uses = {}
    for number, text in entities:
        if text.startswith("ADVANCED_FACE"):
            for bound in re.findall(r"#(\d+)", flat(text).split(",(")[1].split(")")[0]):
                lap = re.findall(r"#(\d+)", body[int(bound)])[0]
                for used in re.findall(r"#(\d+)", body[int(lap)]):
                    edge = int(re.findall(r"#(\d+)", body[int(used)])[0])
                    uses.setdefault(edge, []).append(number)
    seamed = [edge for edge, faces in sorted(uses.items()) if faces[0] == faces[1]]
    assert len(seamed) == 2, seamed
    fresh = max(order) + 1
    for degree, edge in zip([1, 3], seamed):
        start, end, curve = [int(r) for r in re.findall(r"#(\d+)", body[edge])]
        assert body[curve].startswith("LINE("), body[curve]
        origin, vector = [int(r) for r in re.findall(r"#(\d+)", body[curve])]
        direction = int(re.findall(r"#(\d+)", body[vector])[0])
        a = point_of(body[body_point(body, start)])
        b = point_of(body[body_point(body, end)])
        length = math.dist(a, b)
        along = [[a[i] + (b[i] - a[i]) * k / degree for i in range(3)] for k in range(degree + 1)]
        poles = [origin]
        body[origin] = point(along[0])
        body[vector] = point(along[1])
        poles.append(vector)
        del body[direction]
        order.remove(direction)
        for extra in along[2:]:
            body[fresh] = point(extra)
            order.insert(order.index(poles[-1]) + 1, fresh)
            poles.append(fresh)
            fresh += 1
        body[curve] = spline(degree, poles, [degree + 1, degree + 1], [0.0, length])
    write(target, head, renumbered([[n, body[n]] for n in order]), tail)


def body_point(body, vertex):
    return int(re.findall(r"#(\d+)", body[vertex])[0])


class Draft:
    def __init__(self):
        self.entities = []

    def add(self, text):
        self.entities.append(text)
        return len(self.entities) + 9

    def placement(self, origin, axis, reference):
        o = self.add(point(origin))
        a = self.add(f"DIRECTION('',({','.join(real(c) for c in axis)}));")
        r = self.add(f"DIRECTION('',({','.join(real(c) for c in reference)}));")
        return self.add(f"AXIS2_PLACEMENT_3D('',#{o},#{a},#{r});")


def halves(source, target):
    """The shaft of radius 10 from 0 to 30 about Z, its wall in two halves."""
    head = open(source).read().split("DATA;\n")[0] + "DATA;\n"
    draft = Draft()
    radius, height = 10.0, 30.0
    corners = {}
    for name, xyz in [
        ("a", (radius, 0.0, 0.0)),
        ("b", (-radius, 0.0, 0.0)),
        ("c", (radius, 0.0, height)),
        ("d", (-radius, 0.0, height)),
    ]:
        corners[name] = (draft.add(f"VERTEX_POINT('',#{len(draft.entities) + 11});"), xyz)
        draft.add(point(xyz))

    def arc(start, end, z):
        placement = draft.placement((0.0, 0.0, z), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0))
        circle = draft.add(f"CIRCLE('',#{placement},{real(radius)});")
        return draft.add(f"EDGE_CURVE('',#{corners[start][0]},#{corners[end][0]},#{circle},.T.);")

    def ruling(start, end, degree):
        a, b = corners[start][1], corners[end][1]
        poles = [
            draft.add(point([a[i] + (b[i] - a[i]) * k / degree for i in range(3)]))
            for k in range(degree + 1)
        ]
        curve = draft.add(spline(degree, poles, [degree + 1, degree + 1], [0.0, height]))
        return draft.add(f"EDGE_CURVE('',#{corners[start][0]},#{corners[end][0]},#{curve},.T.);")

    lower_front, lower_back = arc("a", "b", 0.0), arc("b", "a", 0.0)
    upper_front, upper_back = arc("c", "d", height), arc("d", "c", height)
    plus_x, minus_x = ruling("a", "c", 1), ruling("b", "d", 2)

    def face(uses, surface, same_sense):
        oriented = [draft.add(f"ORIENTED_EDGE('',*,*,#{edge},{way});") for edge, way in uses]
        lap = draft.add(f"EDGE_LOOP('',({','.join(f'#{o}' for o in oriented)}));")
        bound = draft.add(f"FACE_BOUND('',#{lap},.T.);")
        return draft.add(f"ADVANCED_FACE('',(#{bound}),#{surface},{same_sense});")

    def wall():
        placement = draft.placement((0.0, 0.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0))
        return draft.add(f"CYLINDRICAL_SURFACE('',#{placement},{real(radius)});")

    def plane(z):
        placement = draft.placement((0.0, 0.0, z), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0))
        return draft.add(f"PLANE('',#{placement});")

    front = face(
        [(lower_front, ".T."), (minus_x, ".T."), (upper_front, ".F."), (plus_x, ".F.")],
        wall(),
        ".T.",
    )
    back = face(
        [(lower_back, ".T."), (plus_x, ".T."), (upper_back, ".F."), (minus_x, ".F.")],
        wall(),
        ".T.",
    )
    bottom = face([(lower_back, ".F."), (lower_front, ".F.")], plane(0.0), ".F.")
    top = face([(upper_front, ".T."), (upper_back, ".T.")], plane(height), ".T.")
    shell = draft.add(f"CLOSED_SHELL('',(#{front},#{back},#{bottom},#{top}));")
    solid = draft.add(f"MANIFOLD_SOLID_BREP('',#{shell});")
    first = [
        "APPLICATION_PROTOCOL_DEFINITION('international standard',\n  'automotive_design',2000,#2);",
        "APPLICATION_CONTEXT(\n  'core data for automotive mechanical design processes');",
        "SHAPE_DEFINITION_REPRESENTATION(#4,#10);",
        "PRODUCT_DEFINITION_SHAPE('','',#5);",
        "PRODUCT_DEFINITION('design','',#6,#9);",
        "PRODUCT_DEFINITION_FORMATION('','',#7);",
        "PRODUCT('shaft_split_in_halves','shaft_split_in_halves','',(#8));",
        "PRODUCT_CONTEXT('',#2,'mechanical');",
        "PRODUCT_DEFINITION_CONTEXT('part definition',#2,'design');",
    ]
    write_halves(target, head, first, draft, solid)


def write_halves(target, head, first, draft, solid):
    entities = [[n, text] for n, text in enumerate(first, start=1)]
    entities += [[n, text] for n, text in enumerate(draft.entities, start=10)]
    base = 10 + len(draft.entities)
    representation, placement, origin, axis, reference = range(base, base + 5)
    context, length, angle, solid_angle, uncertainty, category = range(base + 5, base + 11)
    entities += [
        [representation, f"ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{placement},#{solid}),#{context});"],
        [placement, f"AXIS2_PLACEMENT_3D('',#{origin},#{axis},#{reference});"],
        [origin, point((0.0, 0.0, 0.0))],
        [axis, "DIRECTION('',(0.,0.,1.));"],
        [reference, "DIRECTION('',(1.,0.,-0.));"],
        [
            context,
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) \n"
            f"GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{uncertainty})) GLOBAL_UNIT_ASSIGNED_CONTEXT(\n"
            f"(#{length},#{angle},#{solid_angle})) REPRESENTATION_CONTEXT('Context #1',\n"
            "  '3D Context with UNIT and UNCERTAINTY') );",
        ],
        [length, "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );"],
        [angle, "( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );"],
        [solid_angle, "( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() );"],
        [
            uncertainty,
            f"UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),#{length},\n"
            "  'distance_accuracy_value','confusion accuracy');",
        ],
        [category, "PRODUCT_RELATED_PRODUCT_CATEGORY('part',$,(#7));"],
    ]
    entities[2][1] = f"SHAPE_DEFINITION_REPRESENTATION(#4,#{representation});"
    entities.sort()
    write(target, head, entities, "ENDSEC;\nEND-ISO-10303-21;\n")


if __name__ == "__main__":
    folder = sys.argv[1] if len(sys.argv) > 1 else "."
    seams(
        f"{folder}/a_chamfered_shaft_exported_by_freecad.step",
        f"{folder}/a_chamfered_shaft_whose_seams_are_written_as_b_splines.step",
    )
    halves(
        f"{folder}/a_chamfered_shaft_exported_by_freecad.step",
        f"{folder}/a_shaft_split_in_halves_along_b_spline_edges.step",
    )
