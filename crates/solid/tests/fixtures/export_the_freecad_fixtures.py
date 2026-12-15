"""The parts the STEP reader's tests open as FreeCAD exports them.

Run headless with FreeCAD 26.3's own command line, `freecadcmd`, from its
official AppImage. Each part is built here, then written through FreeCAD's own
STEP export, `Import.export` ("Open CASCADE STEP processor 8.0", AP214), to
`a_<part>_exported_by_freecad.step` in the folder `FIXTURES` names, or in
`~/.cache/freecad/exports` when it names none. Copy the files beside this
script to replace the ones the tests read.

`facts.json`, written beside them, holds FreeCAD's own volume, area and face
count for each part. It is not committed: OpenCascade approximates its
intersection curves and its integration, so the tests hold each part to a
closed form or to the same part built by the kernel, never to FreeCAD's
figures.
"""

import json
import math
import os

import FreeCAD
import Part
from FreeCAD import Vector

OUT = os.environ.get("FIXTURES", os.path.expanduser("~/.cache/freecad/exports"))
os.makedirs(OUT, exist_ok=True)


def solid(shape):
    if shape.ShapeType == "Solid":
        return shape
    if shape.Solids:
        return shape.Solids[0]
    return Part.Solid(Part.Shell(shape.Faces))


def revolved(points_and_arcs):
    edges = []
    for item in points_and_arcs:
        if len(item) == 2:
            edges.append(Part.LineSegment(Vector(*item[0]), Vector(*item[1])).toShape())
        else:
            edges.append(Part.Arc(Vector(*item[0]), Vector(*item[1]), Vector(*item[2])).toShape())
    face = Part.Face(Part.Wire(edges))
    return solid(face.revolve(Vector(0, 0, 0), Vector(0, 0, 1), 360))


def circles_at(shape, z):
    return [
        e
        for e in shape.Edges
        if isinstance(e.Curve, Part.Circle) and abs(e.Curve.Center.z - z) < 1e-9
    ]


def upright_edges(shape):
    return [
        e
        for e in shape.Edges
        if isinstance(e.Curve, Part.Line)
        and abs(e.Vertexes[0].Point.z - e.Vertexes[-1].Point.z) > 1e-9
    ]


parts = {}

box = Part.makeBox(40, 30, 20)
parts["box_with_a_hole"] = box.cut(Part.makeCylinder(6, 20, Vector(20, 15, 0)))

c45 = math.cos(math.pi / 4)
parts["turned_shaft_with_a_cone"] = revolved(
    [((0, 0, 0), (20, 0, 0)), ((20, 0, 0), (20, 0, 10)), ((20, 0, 10), (12, 0, 18)),
     ((12, 0, 18), (12, 0, 40)), ((12, 0, 40), (0, 0, 40)), ((0, 0, 40), (0, 0, 0))]
)
parts["turned_shaft_with_a_rounded_shoulder"] = revolved(
    [((0, 0, 0), (20, 0, 0)), ((20, 0, 0), (20, 0, 10)),
     ((20, 0, 10), (14 + 6 * c45, 0, 10 + 6 * c45), (14, 0, 16)),
     ((14, 0, 16), (14, 0, 40)), ((14, 0, 40), (0, 0, 40)), ((0, 0, 40), (0, 0, 0))]
)
parts["turned_dome"] = revolved(
    [((0, 0, 0), (15, 0, 0)), ((15, 0, 0), (15, 0, 20)),
     ((15, 0, 20), (15 * c45, 0, 20 + 15 * c45), (0, 0, 35)), ((0, 0, 35), (0, 0, 0))]
)

box = Part.makeBox(40, 30, 20)
parts["box_with_rounded_upright_edges"] = box.makeFillet(4, upright_edges(box))
box = Part.makeBox(40, 30, 20)
parts["box_with_every_edge_rounded"] = box.makeFillet(4, box.Edges)

shaft = Part.makeCylinder(10, 30)
parts["chamfered_shaft"] = shaft.makeChamfer(2, circles_at(shaft, 30))

parts["ball"] = Part.makeSphere(15)
parts["ring"] = Part.makeTorus(20, 5)
parts["cone_to_a_point"] = Part.makeCone(10, 0, 25)

half_space = Part.makeBox(100, 100, 100, Vector(-50, -50, 0))
half_space.rotate(Vector(0, 0, 0), Vector(1, 0, 0), 30)
half_space.translate(Vector(0, 0, 25))
parts["shaft_cut_at_a_slant"] = Part.makeCylinder(10, 40).cut(half_space)

parts["shaft_drilled_from_the_side"] = Part.makeCylinder(10, 40).cut(
    Part.makeCylinder(4, 40, Vector(-20, 0, 20), Vector(1, 0, 0))
)
parts["shaft_drilled_beside_its_axis"] = Part.makeCylinder(10, 40).cut(
    Part.makeCylinder(4, 40, Vector(-20, 3, 20), Vector(1, 0, 0))
)
parts["ball_drilled_beside_its_centre"] = Part.makeSphere(15).cut(
    Part.makeCylinder(5, 40, Vector(4, 0, -20))
)

plate = Part.makeBox(40, 40, 10)
countersink = Part.makeCone(4, 9, 5, Vector(20, 20, 5)).fuse(
    Part.makeCylinder(4, 10, Vector(20, 20, 0))
)
parts["plate_with_a_countersunk_hole"] = plate.cut(countersink)

parts["box_with_a_spherical_void"] = Part.makeBox(40, 40, 40).cut(
    Part.makeSphere(10, Vector(20, 20, 20))
)
parts["box_with_a_cubic_void"] = Part.makeBox(40, 40, 40).cut(
    Part.makeBox(10, 10, 10, Vector(10, 12, 14))
)
parts["thin_plate_with_a_hole"] = Part.makeBox(40, 20, 0.5).cut(
    Part.makeCylinder(3, 0.5, Vector(20, 10, 0))
)

doc = FreeCAD.newDocument("fixtures")
facts = {"freecad": ".".join(FreeCAD.Version()[:3]), "parts": {}}
for name, shape in parts.items():
    shape = solid(shape) if shape.ShapeType != "Solid" and len(shape.Solids) == 1 else shape
    obj = doc.addObject("Part::Feature", name)
    obj.Shape = shape
    doc.recompute()
    path = os.path.join(OUT, "a_" + name + "_exported_by_freecad.step")
    try:
        import Import

        Import.export([obj], path)
        how = "Import.export"
    except Exception as error:
        shape.exportStep(path)
        how = "Shape.exportStep after Import.export failed: " + str(error)
    facts["parts"][name] = {
        "volume": shape.Volume,
        "area": shape.Area,
        "faces": len(shape.Faces),
        "shells": len(shape.Shells),
        "solids": len(shape.Solids),
        "valid": shape.isValid(),
        "surfaces": sorted({type(f.Surface).__name__ for f in shape.Faces}),
        "bounds": [shape.BoundBox.XMin, shape.BoundBox.YMin, shape.BoundBox.ZMin,
                   shape.BoundBox.XMax, shape.BoundBox.YMax, shape.BoundBox.ZMax],
        "how": how,
    }

with open(os.path.join(OUT, "facts.json"), "w") as out:
    json.dump(facts, out, indent=1)
print("EXPORTED", len(parts), "parts with FreeCAD", facts["freecad"], "to", OUT)
