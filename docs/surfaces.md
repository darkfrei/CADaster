# Surfaces: the full list and what the kernel has (2026-12-21, version 0.0.39)

Asked by the owner: "make the full list of surfaces and mark what is ready."

A SURFACE here is the unbounded carrier of faces (docs/spec-part-file.md, section 3): the
plane a face lies in, the cylinder a hole wall lies on. The columns say what the kernel can
do with it TODAY:

- made: some operation of the program produces faces on it
- cut/joined: bodies with such faces can be combined (cut, fuse, common) with others
- STEP out: written to a STEP file as itself (not as an approximation)
- STEP in: read from a file (the program reads no STEP at all yet)

Legend: yes / part (only some positions or operations, see the note) / no.

## 1. Elementary surfaces (the five STEP knows by name)

| Surface | STEP name | made | cut/joined | STEP out | STEP in | Notes |
|---|---|---|---|---|---|---|
| Plane | PLANE | yes | yes | yes | no | everything flat: prisms, sheets, caps |
| Cylinder (circular) | CYLINDRICAL_SURFACE | yes | part | yes | no | made by extruding circles and arcs, holes, bends of sheets, bolts. Combining: flat face against a cylinder square to its axis or parallel to it, and the positions listed in PASSPORT-boolean.md block 11; two cylinders crossing at an angle: refused |
| Cone (circular) | CONICAL_SURFACE | yes | part | yes | no | made by draft angle on a circle, countersinks, the round chamfer, bolt heads. Combining: only square to the axis (block 11) |
| Sphere | SPHERICAL_SURFACE | no | no | no | no | not in the kernel. Needs: revolving an arc that ends on the axis |
| Torus | TOROIDAL_SURFACE | no | no | no | no | not in the kernel. Needs: revolving a circle or an arc beside the axis. Fillets of round edges are tori |
| Lemon and apple (torus that meets its own axis) | DEGENERATE_TOROIDAL_SURFACE | no | no | no | no | the owner's test case: one face, two tips, kept as two patches |

## 2. Swept surfaces

| Surface | STEP name | made | cut/joined | STEP out | STEP in | Notes |
|---|---|---|---|---|---|---|
| Straight sweep of a line | (a plane) | yes | yes | yes | no | prism walls |
| Straight sweep of a circle arc | (a cylinder) | yes | part | yes | no | outlines of lines AND arcs are extruded exactly (kernel block "arcs", `Outline::Bent`) |
| Straight sweep of any other curve (ellipse, spline) | SURFACE_OF_LINEAR_EXTRUSION | no | no | no | no | needs sketch curves that do not exist yet |
| Turn of a line about an axis | (plane, cylinder or cone) | yes | part | yes | no | `revolve` takes outlines of straight lines only, full turn only |
| Turn of an arc about an axis | (sphere or torus) | no | no | no | no | see sphere and torus |
| Turn of any other curve | SURFACE_OF_REVOLUTION | no | no | no | no | |
| Screw sweep of a line or arc (helicoid, thread flank, twisted prism wall) | none: written as a spline surface | yes | no | part | no | `helix`, `thread`, `extrude twist`. In the kernel it is exact (`Surface::Screw`); in STEP it goes out as a rational B-spline surface. Bodies with it can be moved only about and along Z, not combined |
| Sweep of an outline along a path (pipe, rail) | none (splines; planes, cylinders, cones, tori along lines and arcs) | yes | part | yes | yes | `sweep` (kernel sweep.rs) |
| Loft between outlines | none (splines; planes, cylinders and cones where the wall is one) | yes | part | yes | yes | `loft` (kernel loft.rs), sections with any numbers of sides |

## 3. Blends

| Surface | What it is | made | Notes |
|---|---|---|---|
| Chamfer of a straight edge | a plane | no | only the special cases exist: the cone chamfer of bolt heads, chamfers of hole rims |
| Chamfer of a round edge | a cone | part | hole rims, the round chamfer tool |
| Fillet of a straight edge between flat faces | a cylinder | part | exists only as the BEND of a sheet (inside and outside radius), not as an edge tool |
| Fillet of a round edge | a torus | no | needs the torus |
| Fillet where three edges meet | a sphere patch | no | needs the sphere |
| Fillet with changing radius, fillet between curved faces | spline or cyclide | no | far |

## 4. Free-form

| Surface | STEP name | made | cut/joined | STEP out | STEP in | Notes |
|---|---|---|---|---|---|---|
| Bezier / B-spline / NURBS surface | B_SPLINE_SURFACE (WITH_KNOTS, RATIONAL) | no | no | part | no | written only as the dress of the screw surface; the kernel cannot hold one as its own kind |
| Offset of a surface | OFFSET_SURFACE | no | no | no | no | planes, cylinders, cones, spheres and tori offset into their own kind: no new kind needed for those |
| Ruled surface between two curves | none (splines) | part | no | part | no | only as a screw sweep of a straight line |
| Other quadrics: ellipsoid, paraboloid, hyperboloid, elliptic cylinder and cone | none in STEP: SURFACE_OF_REVOLUTION / splines | no | no | no | no | rare in sheet metal and weldments |
| Mesh of triangles (scan, STL) | TESSELLATED_... (AP242) | no | no | no | no | STL is only written; a mesh body cannot be read or cut |

## 5. Not surfaces, but they decide what a face can be

| Thing | State |
|---|---|
| Boundary curves: line, circle arc, helix | yes |
| Boundary curves: ellipse (a plane cutting a cylinder or cone at an angle) | no: this is why cylinders crossing planes at an angle are refused |
| Boundary curves: the curve where two cylinders, or a plane and a torus, meet | no |
| A face with a seam (full cylinder, cone) | yes, as special forms; to become "a face of patches" (spec-part-file.md) |
| A tip (apex of a cone, tips of a lemon) | part: cone apexes in a few built forms only |

> STATE (2026-12-21, evening): the order below was proposed WITHOUT looking at how other
> kernels grew. docs/research-kernel-roadmap.md argues for a different order, and the lead
> agrees with its three main points: (1) the ELLIPSE as an edge curve (a plane cutting a
> cylinder or cone at an angle) comes BEFORE sphere and torus: it is the wall met most
> often; parabola and hyperbola are refused at first; (2) fillets and chamfers only in the
> few cases that are analytic (plane-plane: a cylinder; a plane with a cylinder or cone
> square to it: a torus; the corner: a sphere), built as a cut or a fuse with a tool body,
> nothing through a numerical walk; (3) cylinder against cylinder: the curve is kept as a
> RULE ("where surface A meets surface B") and written to STEP as a tolerant spline with a
> stated error. It also argues for reading STEP early, because real files are the only
> honest test corpus. The list below is kept for the record; a new order is to be agreed
> with the owner.

## 6. Order proposed

1. Ids and "a face owns patches" in the kernel (spec-part-file.md): every later surface is
   born with them.
2. Sphere and torus as kinds, made by `revolve` of outlines with arcs; lemon and apple and
   their halves along the axis as tests.
3. Chamfer and fillet of straight edges (plane and cylinder: no new kind).
4. Ellipse as a boundary curve: a plane cutting a cylinder or cone at any angle; then
   fillets of round edges (torus) and cylinders crossing cylinders.
5. STEP in for the five elementary kinds and splines kept as opaque faces.
6. Spline surfaces as a kind of their own: only when a real part needs them.
