"""Each face of the swept fixtures held to the way it should face, through
OpenCascade's own surfaces rather than through the rule the fixtures were
written by: its surface built as `StepToGeom` builds it, its rule for a whole
circle about the axis included, its normal at a corner of the face taken by
OpenCascade, turned by the face's sense in the file, and set against the
outward normal of the same face in FreeCAD's analytic export.

FreeCAD's output cannot tell this: a face whose sense alone is turned over
was seen to read to the same volume all the same, whatever the file says.
OpenCascade's translator, `StepToTopoDS_TranslateFace`, does follow the
sense; some later stage, most likely FreeCAD's shape healing, which is not
confirmed, turns the face back.

Run headless with FreeCAD 26.3, from this folder:
`FIXTURES=$PWD freecadcmd check_the_swept_fixtures_with_open_cascade.py`.
Every face should print +1.000.
"""
import math, os, re
import FreeCAD, Part
from FreeCAD import Vector

def load(path):
    data = open(path).read().split("DATA;\n", 1)[1].split("ENDSEC;")[0]
    return {int(m.group(1)): re.sub(r"\s*\n\s*", "", m.group(2)).rstrip(";")
            for m in re.finditer(r"#(\d+) = (.*?);\s*(?=#\d+ = |\Z)", data, re.S)}
def refs(s): return [int(x) for x in re.findall(r"#(\d+)", s)]
def kw(e, n): return e[n].split("(")[0]
def vec(e, n): return Vector(*[float(v) for v in re.findall(r"\(([^()]*)\)\)?$", e[n])[0].split(",")])
def nums(e, n): return [float(v) for v in re.findall(r",(-?[\d.E+-]+)(?=[,)])", e[n])]
def placement(e, n):
    o, a, x = refs(e[n])[:3]; return vec(e, o), vec(e, a).normalize(), vec(e, x).normalize()
def sense(e, face): return 1.0 if e[face].endswith(".T.)") else -1.0

def curve(e, c):
    k = kw(e, c)
    if k == "LINE":
        p, v = refs(e[c]); d = vec(e, refs(e[v])[0]).normalize(); q = vec(e, p)
        return Part.Line(q, q + d)
    if k == "CIRCLE":
        o, a, x = placement(e, refs(e[c])[0]); r = nums(e, c)[-1]
        circle = Part.Circle(o, a, r); circle.XAxis = x; return circle
    if k == "TRIMMED_CURVE":
        basis = curve(e, refs(e[c])[0])
        values = []
        for trim in re.findall(r",\(([^()]*(?:\([^()]*\))?[^()]*)\)", e[c][e[c].index(","):])[:2]:
            parameter = re.search(r"PARAMETER_VALUE\(([^)]*)\)", trim)
            if parameter and ".PARAMETER." in e[c]:
                values.append(float(parameter.group(1)))
            else:
                values.append(basis.parameter(vec(e, refs(trim)[0])))
        agrees = e[c].split(",")[-2] == ".T."
        # OpenCascade: Geom_TrimmedCurve(curve, trim1, trim2, true), or
        # Geom_TrimmedCurve(curve, trim2, trim1, false) against the curve.
        if isinstance(basis, Part.Circle):
            return Part.ArcOfCircle(basis, values[0], values[1], True) if agrees else Part.ArcOfCircle(basis, values[1], values[0], False)
        # Along a line, OpenCascade runs from the first trim to the second
        # whichever the sense, as ISO 10303-42 does.
        segment = Part.LineSegment(basis, min(values), max(values))
        if values[1] < values[0]:
            segment.reverse()
        return segment
    raise ValueError(k)

def occ_surface(e, s):
    k = kw(e, s)
    if k == "SURFACE_OF_REVOLUTION":
        c, axis = refs(e[s]); C = curve(e, c)
        at, up = refs(e[axis]); A, V = vec(e, at), vec(e, up).normalize()
        if isinstance(C, Part.Circle):
            pc = C.Center
            off = (pc - A) - V * (pc - A).dot(V)
            if off.Length < 1e-7 and abs(V.dot(C.Axis)) < 1e-12:
                C = Part.Circle(pc, C.Axis, C.Radius); C.XAxis = -V
                C = Part.ArcOfCircle(C, 0.0, math.pi)
        return Part.SurfaceOfRevolution(C, A, V)
    if k == "SURFACE_OF_LINEAR_EXTRUSION":
        c, v = refs(e[s]); C = curve(e, c); D = vec(e, refs(e[v])[0]).normalize()
        return Part.SurfaceOfExtrusion(C, D)
    return None

def analytic_normal(e, s, p):
    k = kw(e, s); o, a, x = placement(e, refs(e[s])[0]); r = p - o; radial = r - a * r.dot(a)
    if k == "PLANE": return a
    if k == "CYLINDRICAL_SURFACE": return radial.normalize()
    if k == "SPHERICAL_SURFACE": return r.normalize()
    if k == "CONICAL_SURFACE": return (radial.normalize() - a * math.tan(nums(e, s)[-1])).normalize()
    if k == "TOROIDAL_SURFACE": return (r - (o + radial.normalize() * nums(e, s)[-2] - o)).normalize()
    raise ValueError(k)

def face_point(e, face):
    bound = refs(e[face])[0]; loop = refs(e[bound])[0]; first = refs(e[loop])[0]
    if kw(e, loop) == "VERTEX_LOOP": return vec(e, refs(e[first])[0])
    edge = refs(e[first])[0]; start = refs(e[edge])[0]
    return vec(e, refs(e[start])[0])

folder = os.environ.get("FIXTURES", ".")
PAIRS = [
    ("a_turned_shaft_with_a_rounded_shoulder_written_with_surfaces_of_revolution", "a_turned_shaft_with_a_rounded_shoulder_exported_by_freecad"),
    ("a_turned_shaft_with_a_cone_written_with_surfaces_of_revolution", "a_turned_shaft_with_a_cone_exported_by_freecad"),
    ("a_turned_dome_written_with_surfaces_of_revolution", "a_turned_dome_exported_by_freecad"),
    ("a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_axis_and_circle_along_its_own", "a_turned_dome_exported_by_freecad"),
    ("a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_circle_against_its_own", "a_turned_dome_exported_by_freecad"),
    ("a_turned_dome_written_with_surfaces_of_revolution_the_ball_s_axis_against_its_own", "a_turned_dome_exported_by_freecad"),
    ("a_box_with_a_hole_written_with_surfaces_of_linear_extrusion", "a_box_with_a_hole_exported_by_freecad"),
]
for made, base in [(f"{folder}/{m}.step", f"{folder}/{b}.step") for m, b in PAIRS]:
    m, b = load(made), load(base)
    mf = [n for n in sorted(m) if kw(m, n) == "ADVANCED_FACE"]
    bf = [n for n in sorted(b) if kw(b, n) == "ADVANCED_FACE"]
    out = []
    for f1, f0 in zip(mf, bf):
        s1 = refs(m[f1])[-1]
        surface = occ_surface(m, s1)
        if surface is None: continue
        p = face_point(b, f0)
        u, v = surface.parameter(p)
        gap = surface.value(u, v).distanceToPoint(p)
        n_occ = surface.normal(u, v) * sense(m, f1)
        n_ref = analytic_normal(b, refs(b[f0])[-1], p) * sense(b, f0)
        out.append("#%d %s %+.3f gap %.0e" % (f1, kw(m, s1)[11:14], n_occ.dot(n_ref), gap))
    print("OCC", os.path.basename(made), " | ".join(out))
