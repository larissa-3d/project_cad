"""The fixtures whose curves are written as rational B-splines, the way
OpenCascade writes one: a complex instance of BOUNDED_CURVE, B_SPLINE_CURVE,
B_SPLINE_CURVE_WITH_KNOTS, CURVE, GEOMETRIC_REPRESENTATION_ITEM,
RATIONAL_B_SPLINE_CURVE and REPRESENTATION_ITEM, in that alphabetical order.

Run from this folder with any Python 3: `python3 -I write_the_rational_b_spline_fixtures.py`.
It reads two fixtures beside it and writes two more.

- `a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines.step` is
  `a_box_with_a_hole_whose_rims_are_written_as_b_splines.step` with each rim,
  a cubic B-spline near the circle, written instead as the circle itself: a
  rational B-spline of degree two, of four quarter arcs, its corner poles
  weighed sqrt(2)/2.
- `a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines.step`
  is FreeCAD's export of the shaft drilled from the side with each meet, a
  B-spline of degree six, written as the very same curve run at another
  pace: its poles kept, its knots carried through the map
  t -> t / (LEAN - (LEAN - 1) t) of its range onto itself, and each pole
  weighed by the product of 1 + (LEAN - 1) s over the knots s it spans after
  it, which is Marsden's identity. Read without its weights, it would stray
  from the meet far past what the file's uncertainty allows.
"""

import math
import re
import sys

LEAN = 2.0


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


def wrapped(number, body, indent):
    words = re.findall(r"[^,\s]+,?|\s", f"#{number} = {body}")
    lines, line = [], ""
    for word in words:
        if word.isspace():
            word = " "
        if len(line) + len(word) > 76 and line.strip():
            lines.append(line.rstrip())
            line = indent
        line += word
    lines.append(line.rstrip())
    return "\n".join(lines)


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


def rational(degree, poles, form, closed, multiplicities, knots, weights):
    references = ",".join(f"#{pole}" for pole in poles)
    return (
        f"( BOUNDED_CURVE() B_SPLINE_CURVE({degree},({references}),{form},"
        f"{closed},.F.) B_SPLINE_CURVE_WITH_KNOTS(({','.join(str(m) for m in multiplicities)}),"
        f"({','.join(real(k) for k in knots)}),.UNSPECIFIED.) CURVE() "
        f"GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(("
        f"{','.join(real(w) for w in weights)})) REPRESENTATION_ITEM('') );"
    )


def renumbered(entities):
    numbers = {number: rank for rank, (number, _) in enumerate(entities, start=1)}
    for entity in entities:
        entity[0] = numbers[entity[0]]
        entity[1] = re.sub(r"#(\d+)", lambda match: f"#{numbers[int(match.group(1))]}", entity[1])
    return entities


def point_of(body):
    return [float(value) for value in re.findall(r"\(([^()]*)\)\s*\)", flat(body))[0].split(",")]


def de_boor(knots, poles, weights, degree, u):
    span = max(
        index
        for index in range(degree, len(poles))
        if knots[index] <= u and (knots[index] < knots[index + 1] or index == len(poles) - 1)
    )
    span = min(span, len(poles) - 1)
    points = [
        [weights[i] * c for c in poles[i]] + [weights[i]] for i in range(span - degree, span + 1)
    ]
    for round_ in range(1, degree + 1):
        for rank in range(degree, round_ - 1, -1):
            at = rank + span - degree
            share = (u - knots[at]) / (knots[at + 1 + degree - round_] - knots[at])
            points[rank] = [
                (1 - share) * a + share * b for a, b in zip(points[rank - 1], points[rank])
            ]
    *xyz, w = points[degree]
    return [c / w for c in xyz]


def rims(source, target):
    head, entities, tail = split(open(source).read())
    by_number = {number: body for number, body in entities}
    drop = set()
    for number, body in entities:
        if not body.startswith("B_SPLINE_CURVE_WITH_KNOTS"):
            continue
        poles = [int(p) for p in re.findall(r"#(\d+)", flat(body))]
        start = point_of(by_number[poles[0]])
        center, radius = [17.9, 13.3, start[2]], 4.35
        assert abs(start[0] - center[0] - radius) < 1e-12 and abs(start[1] - center[1]) < 1e-12
        corners = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1), (1, 0)]
        for pole, (x, y) in zip(poles[:9], corners):
            by_number[pole] = (
                f"CARTESIAN_POINT('',({real(center[0] + radius * x)},"
                f"{real(center[1] + radius * y)},{real(center[2])}));"
            )
        drop.update(poles[9:])
        half = math.sqrt(2.0) / 2.0
        by_number[number] = rational(
            2,
            poles[:9],
            ".UNSPECIFIED.",
            ".T.",
            [3, 2, 2, 2, 3],
            [0.0, math.pi / 2, math.pi, 3 * math.pi / 2, 2 * math.pi],
            [1.0, half] * 4 + [1.0],
        )
        rebuilt = [
            [float(v) for v in re.findall(r"\(([^()]*)\)\);$", by_number[p])[0].split(",")]
            for p in poles[:9]
        ]
        knots = [0.0] * 3 + [math.pi / 2] * 2 + [math.pi] * 2 + [3 * math.pi / 2] * 2 + [2 * math.pi] * 3
        weights = [1.0, half] * 4 + [1.0]
        worst = max(
            abs(math.dist(de_boor(knots, rebuilt, weights, 2, 2 * math.pi * k / 997)[:2], center[:2]) - radius)
            for k in range(998)
        )
        unweighted = max(
            abs(math.dist(de_boor(knots, rebuilt, [1.0] * 9, 2, 2 * math.pi * k / 997)[:2], center[:2]) - radius)
            for k in range(998)
        )
        print(f"rim #{number}: off the circle {worst:.2e}, unweighted {unweighted:.2e}")
    entities = renumbered([[n, by_number[n]] for n, _ in entities if n not in drop])
    write(target, head, entities, tail, "  ")


def numbers(text):
    return [float(value) for value in text.split(",")]


def meets(source, target):
    head, entities, tail = split(open(source).read())
    by_number = {number: body for number, body in entities}
    for number, body in entities:
        if not body.startswith("B_SPLINE_CURVE_WITH_KNOTS"):
            continue
        written = flat(body)
        match = re.match(
            r"B_SPLINE_CURVE_WITH_KNOTS\('[^']*',(\d+),\(([^)]*)\),(\.\w+\.),(\.\w\.),(\.\w\.),"
            r"\(([^)]*)\),\(([^)]*)\),(\.\w+\.)\);",
            written,
        )
        degree = int(match.group(1))
        poles = [int(p.lstrip("#")) for p in match.group(2).split(",")]
        multiplicities = [int(m) for m in match.group(6).split(",")]
        values = numbers(match.group(7))
        low, high = values[0], values[-1]
        old = [k for k, m in zip(values, multiplicities) for _ in range(m)]
        new_values = []
        for value in values:
            t = (value - low) / (high - low)
            s = t / (LEAN - (LEAN - 1.0) * t)
            new_values.append(low + (high - low) * s)
        new_values[0], new_values[-1] = low, high
        new = [k for k, m in zip(new_values, multiplicities) for _ in range(m)]
        lift = lambda knot: 1.0 + (LEAN - 1.0) * (knot - low) / (high - low)
        weights = [
            math.prod(lift(new[i + j]) for j in range(1, degree + 1)) for i in range(len(poles))
        ]
        scale = math.exp(sum(math.log(w) for w in weights) / len(weights))
        weights = [float(real(w / scale)) for w in weights]
        new_values = [float(real(k)) for k in new_values]
        new = [k for k, m in zip(new_values, multiplicities) for _ in range(m)]
        points = [point_of(by_number[p]) for p in poles]
        worst = unweighted = 0.0
        for k in range(2001):
            s = low + (high - low) * k / 2000
            ts = (s - low) / (high - low)
            t = low + (high - low) * (LEAN * ts / (1.0 + (LEAN - 1.0) * ts))
            was = de_boor(old, points, [1.0] * len(points), degree, t)
            worst = max(worst, math.dist(de_boor(new, points, weights, degree, s), was))
            unweighted = max(unweighted, math.dist(de_boor(new, points, [1.0] * len(points), degree, s), was))
        print(f"meet #{number}: off the written meet {worst:.2e}, unweighted {unweighted:.2e}")
        by_number[number] = rational(
            degree, poles, match.group(3), match.group(4), multiplicities, new_values, weights
        )
    write(target, head, [[n, by_number[n]] for n, _ in entities], tail, "    ")


def write(target, head, entities, tail, indent):
    lines = []
    for number, body in entities:
        if body.startswith("( BOUNDED_CURVE()"):
            lines.append(wrapped(number, body, indent))
        else:
            lines.append(f"#{number} = {body}")
    with open(target, "w") as out:
        out.write(head + "\n".join(lines) + "\n" + tail)


if __name__ == "__main__":
    folder = sys.argv[1] if len(sys.argv) > 1 else "."
    rims(
        f"{folder}/a_box_with_a_hole_whose_rims_are_written_as_b_splines.step",
        f"{folder}/a_box_with_a_hole_whose_rims_are_written_as_rational_b_splines.step",
    )
    meets(
        f"{folder}/a_shaft_drilled_from_the_side_exported_by_freecad.step",
        f"{folder}/a_shaft_drilled_from_the_side_whose_meets_are_written_as_rational_b_splines.step",
    )
