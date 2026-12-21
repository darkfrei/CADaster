# What other kernels did, and the order CADaster should build in (2026-12-21)

Owner: "You work as if this were the first CAD in the world. Hundreds were made: use the
experience of others."

Method and honesty rules. Web pages were read through a fetch tool that returns a summary of
the page, not the raw text; I could not quote raw source. Every claim carries a link and a tag:

- [C] CONFIRMED BY SOURCE: the linked page said it (as reported by the fetch tool).
- [R] RECOLLECTION: from memory, not read today. Treat as a lead, not a fact.
- [OWN] our own reasoning from the above; not a claim about others.

No kernel source code was copied. This builds on research-boolean-occ.md (pipeline, pave
blocks, tolerances, conic formulas): none of that is repeated. Plain-word glossary: B-rep =
solid described by its skin (faces, edges, vertices). Analytic surface = given by a short
formula and a few numbers (plane, cylinder). NURBS = general spline surface/curve, a grid of
control points. Procedural curve = stored as "the intersection of these two surfaces" and
evaluated on demand.

---------------------------------------------------------------------------------------------

## 1. Which kinds do kernels hold exactly? (table)

Legend: A = own analytic kind; N = only as NURBS/spline; P = procedural (stored as a rule,
evaluated on demand); - = no such kind; ? = could not find. Tags in the "src" column.

| Kernel | plane | cyl | cone | sphere | torus | extrusion | revolution | offset | NURBS | line | circle | ellipse | parab/hyperb | general intersection curve |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OCCT Geom_ | A | A | A | A | A | A | A | A | A (Bezier + BSpline) | A | A | A | A both | no Geom kind; results are Line/Circle/Ellipse/Parab/Hyperb when analytic, else BSpline [C] |
| Parasolid | A | A | A | A | A | A (swept) | A (spun) | A | A | A | A | A | - [R] | P: intersection curve and SP curve kinds, kept implicit [C] |
| ACIS | A | A, as "cone" [C] | A | A | A | in "spline-surface" [C] | in "spline-surface" [C] | in "spline-surface" [C] | A | A (straight) | A (as ellipse) | A | - [R] | P: "intcurve" [C] |
| CGM (CATIA) | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? | ? : no public page found; only that tolerant modelling is built in [C] |
| SMLib | A | A | A | A | A | A | A | A | A | A | A | A | A both | no analytic kind; CrvOnSurf, composite, offset curves exist [C] |
| SolveSpace | A (a degree-1 patch) | N (extruded rational Bezier arc) | N | N [R] | N [R] | A-ish: "IsExtrusion" test [C] | N (revolved Bezier) [R] | - [C] | N, degree <= 3 only [C] | A (Bezier deg 1) | N (rational quadratic) | N | N | stored exact if rational Bezier deg <= 3, else piecewise-linear marched points [C] |
| BRL-CAD | N in the NURBS path (openNURBS) [C] | CSG primitives instead [R] | same | same | same | - | - | - | N | - | - | - | - | N, with bugs [C] |
| FreeCAD | = OCCT (it is a front end to OCCT) [R] | | | | | | | | | | | | | |
| opencascade-rs | = OCCT (bindings) [C] | | | | | | | | | | | | | |
| truck | ? | ? | ? | ? | ? | A (extrude builder) [C] | A (revolve builder) [C] | A in fork [C] | A (knot vectors, B-spline, NURBS) [C] | | | A (conics in fork) [C] | | ? |
| Fornjot | A [R] | N [R] (swept circle) | - | - | - | A (swept curve) [R] | - | - | - | A | A | - | - | - |
| Manifold | mesh only: triangles [C] | | | | | | | | | | | | | |
| CGAL (Nef, surface mesh) | exact planes/mesh; no curved kinds [C for kernels, R for Nef] | | | | | | | | | | | | | |

Sources and notes per row:

- OCCT surfaces: the class reference lists Geom_Plane, Geom_CylindricalSurface,
  Geom_ConicalSurface, Geom_SphericalSurface, Geom_ToroidalSurface,
  Geom_SurfaceOfLinearExtrusion, Geom_SurfaceOfRevolution, Geom_OffsetSurface, Bezier and
  BSpline surfaces, trimmed surface [C]
  https://occt3d.com/dev/doc/refman/html/class_geom___surface.html . The same page lists new
  analytic-evaluation classes (GeomEval_*: circular helicoid, ellipsoid, hyperboloid,
  paraboloid ...). A circular helicoid as its own kind is exactly our `Surface::Screw` choice [C].
- OCCT curves: Line, Circle, Ellipse, Hyperbola, Parabola, Bezier, BSpline, Offset, Trimmed
  [C] https://occt3d.com/dev/doc/refman/html/class_geom___curve.html
- OCCT quadric-quadric intersection: IntAna_QuadQuadGeo has entry points for plane with
  plane/cylinder/sphere/cone/torus; cylinder with cylinder/sphere/cone/torus; sphere with
  sphere/cone/torus; cone with cone/torus; torus with torus. Results: point, line(s),
  circle, ellipse, parabola, hyperbola(s), empty, same, and "NoGeometricSolution" for the rest
  [C] https://occt3d.com/dev/doc/refman/html/class_int_ana___quad_quad_geo.html .
  IntPatch_ImpImpIntersection is "plane, cone, cylinder or sphere" patches with a status
  OK / InfiniteSectionCurve / Fail [C]
  https://occt3d.com/dev/doc/refman/html/class_int_patch___imp_imp_intersection.html
  Reading: OCCT answers with exact conics where a closed formula exists and says "no
  geometric solution" otherwise; the caller then uses a numerical walk. That is the same
  split we need, with "refuse" instead of "walk".
- Parasolid: mapping tables from a translator vendor show PK_PLANE, PK_CYLINDER, PK_CONE,
  PK_SPHERE, PK_TORUS, PK_SWEPT (linear extrusion), PK_SPUN (revolution), PK_OFFSET, PK_BSURF;
  curves PK_LINE, PK_CIRCLE, PK_ELLIPSE, PK_BCURVE, PK_SP_CURVE, PK_TRIMMED_CURVE [C]
  https://datakit.com/Doc_API_html/xmtw_dtkkernel_mapping.html . The same vendor, reading
  Parasolid, turns blend surfaces and intersection curves into NURBS [C]
  https://datakit.com/Doc_API_html/xmtr_mapping_general.html . A format overview says
  Parasolid stores intersection curves and rolling-ball surfaces as procedural definitions,
  not converted to NURBS, and that importers find converting them "notoriously technical and
  difficult" [C] https://cadexchanger.com/blog/3d-formats-overview-parasolid/ . No parabola or
  hyperbola appear in these tables; I take that as "Parasolid has none" [R].
- ACIS: plane-surface, cone-surface (the cylinder is a cone-surface in the mapping), sphere,
  torus, spline-surface (which the mapping splits into NURBS, linear extrusion, offset,
  revolution, transformed); curves straight, ellipse (circle included), intcurve [C]
  https://datakit.com/Doc_API_html/acisw_mapping.html . A survey says ACIS treats lines and
  circles analytically and other curves through B-spline approximations, and flags tangent
  or small-angle crossings as "fuzzy" with a parameter range [C]
  https://blog.csdn.net/luolei188/article/details/129063075
- SMLib (public manual): analytic SmPlane, SmCylinder, SmCone, SmSphere, SmTorus,
  SmSurfOfRevolution, SmSurfOfExtrusion, plus SmBSplineSurface, SmOffsetSurface; curves
  SmLine, SmEllipse, SmCircle, SmHyperbola, SmParabola, SmBSplineCurve, SmCrvOnSurf,
  SmCompositeCurve, SmOffsetCurve. It says analytic forms "often provide faster results with
  more precision" [C] https://docs.nvidia.com/smlib/manual/smlib/geometry/index.html
- SolveSpace: SSurface is a rational Bezier patch, degree at most 3 in each direction;
  SBezier degree 1..3 is used for exact surface/surface curves; SCurve is either exact
  (SBezier) or a list of points; the header says some intersection curves "can't be
  represented exactly in ratpoly form" [C]
  https://raw.githubusercontent.com/solvespace/solvespace/master/src/srf/surface.h . The
  rational-polynomial file has tables for degree <= 3 only, no special conic code, no offset
  [C] https://raw.githubusercontent.com/solvespace/solvespace/master/src/srf/ratpoly.cpp .
  Exact intersections exist only for: plane/plane, plane/extrusion, two extrusions on the
  same axis, and plane against exact trim curves lying in it; everything else is marched
  numerically with a chord tolerance, capped at max(300, 3*max segments) steps [C]
  https://raw.githubusercontent.com/solvespace/solvespace/master/src/srf/surfinter.cpp .
  Known limits: "some types of surface intersection are not handled", failure when the chord
  tolerance is too coarse [C] https://solvespace.readthedocs.io/en/latest/issues.html ; a
  cut with a spline profile makes a surface vanish, believed to be the case "three surfaces
  tangent at the edge of a cut", with the workaround "force NURBS surfaces to triangle mesh"
  (then no STEP export) [C] https://github.com/solvespace/solvespace/issues/1441
- BRL-CAD: the `brep` command converts operands to NURBS and evaluates the boolean (method of
  the BOOLE paper, 1995; surface intersection after Krishnamurthy 2008, on openNURBS);
  documented as "may produce incorrect output due to unhandled intersection cases", slow, and
  full of accumulating-float problems (2D vs 3D tolerance mix-ups, wrong convergence) [C]
  https://brlcad.org/docs/cad/devguides/en/bool_eval_development.html . That BRL-CAD's
  primary model is CSG of primitives with ray tracing is [R]; the wiki page was down.
- truck: crates truck-geometry (knot vectors, B-splines, NURBS), truck-shapeops (booleans)
  [C] https://github.com/ricosjp/truck . Its fork monstertruck lists conics, offset curves
  and surfaces, analytic shapes such as Sphere, a rolling-ball fillet "run as a pass after
  CSG operations", and a `healing` module for imported solids [C]
  https://docs.rs/monstertruck/latest/monstertruck/ . truck-stepio imports elementary
  surfaces (plane, sphere, cylinder, torus, cone), linear extrusion, revolution, B-spline
  and NURBS, and curves incl. ellipse/hyperbola/parabola/pcurve [C]
  https://docs.rs/truck-stepio/latest/src/truck_stepio/in/alias.rs.html
- Fornjot: README says the project is shut down, goals not reached, usable only for "simple
  very models" [C] https://raw.githubusercontent.com/hannobraun/fornjot/main/README.md . Its
  surface kinds (swept curve, plane) are [R].
- Manifold: "guaranteed manifold output", triangle meshes [C] https://github.com/elalish/manifold
  CGAL: predefined kernels all with exact predicates; constructions exact or not by choice
  [C] https://doc.cgal.org/latest/Kernel_23/index.html

Pattern: the three big commercial/semi-open kernels with public data (OCCT, Parasolid, ACIS)
and SMLib all keep plane, cylinder, cone, sphere, torus as their own kinds [C]. Only the small
"NURBS first" kernels (SolveSpace, truck core, BRL-CAD brep path) lack them, and those are
the ones whose booleans have the longest list of known failures [C, see sections 2 and 3].
No kernel except Parasolid/ACIS keeps a rule-based ("procedural") intersection curve; the
others store an approximation [C/R as marked].

---------------------------------------------------------------------------------------------

## 2. Order of growth, regrets, smallest useful set

### What the small kernels did and said

- Fornjot (Rust, b-rep). Started with signed distance functions, switched to b-rep because
  chamfering edges and cutting a hole from a sketch on a face did not work out with CSG/SDF,
  and meshing of SDFs was "either inaccurate or very complicated"; the author admitted "I
  don't fully understand b-rep yet" [C]
  https://fornjot.pages.dev/blog/why-fornjot-is-using-boundary-representation . Later: sponsorship
  fell, scope cut to "kernel only" [C] https://fornjot.pages.dev/blog/a-new-direction . Final
  post (June 2026): after nearly six years nothing useful delivered; after switching to
  b-rep he "ran into a cliff" and linear progress never came; his regrets: not prototyping
  ("I should have been prototyping. All the time."), selling a dream via sponsorship too
  early, half-measures instead of full commitment; "b-rep kernels are notoriously difficult"
  [C, via a mirror of the post] https://ai-news-9hr.pages.dev/news/2026-06-20/e015999ccce1
  Lesson for us [OWN]: the cliff is the b-rep + boolean + blend step. Our advantage is that
  the boolean already exists for flat and partly round bodies; protect it with tests before
  adding kinds.
- SolveSpace (C++, NURBS kernel inside a constraint-solver CAD). Design visible in code:
  everything is a rational Bezier patch of degree <= 3; exact answers only where the curve
  is again such a Bezier (planes, extrusions); otherwise marching with a chord tolerance
  [C, links in section 1]. Results: boolean failures at triple-tangent edges, no STEP out
  after the mesh fallback [C]. The docs' own advice is to make fewer boolean operations,
  e.g. extrude "plate outline plus hole" once instead of extruding then cutting [C]
  https://solvespace.readthedocs.io/en/latest/issues.html . Jonathan Westhues' own notes or
  talks on regrets: NOT FOUND. The source has one useful trick: when an exact intersection
  curve equals one already in the shell (forward or reversed), the existing curve's points
  are reused so both bodies agree [C]
  https://raw.githubusercontent.com/solvespace/solvespace/master/src/srf/surfinter.cpp
- BRL-CAD: NURBS boolean added late on top of openNURBS, labelled incorrect-output-prone
  [C, link in section 1]. Its main model history is [R] and I could not read it.
- truck: NURBS-first with a boolean crate; fillets arrived in the fork, as a separate pass
  after CSG [C]. No roadmap text found; the README has none [C]
  https://github.com/ricosjp/truck
- breprs (Rust port of the OCCT layout) lists the order Foundation, Geometry (incl.
  Bezier/NURBS), Topology, Modeling algorithms (primitives, booleans, fillet, offset), Data
  exchange (STL, STEP, IGES), Mesh, Visualization [C]
  https://docs.rs/crate/breprs/latest/source/roadmap.md . Not a regret, just the classic
  bottom-up order.

### "Analytic first" vs "NURBS everything" [OWN reading of the above]

NURBS-everything buys one code path for all surfaces, and costs: exact conics are
only available as rational Beziers of degree 2 with careful weights; any intersection of two
such patches is in general an approximation (the quartic curve of two cylinders is not
rational, see the earlier note); and coincidence tests ("is this the same cylinder?") become
numerical guesses. The kernels that last (Parasolid, ACIS, OCCT, SMLib) kept analytic kinds
precisely for the common surfaces and used NURBS as the catch-all [C for the list of kinds].
For us "exact, or refuse" is only possible with analytic kinds, so NURBS-everything is out.

### Smallest set useful for mechanical parts [OWN, with data]

Data on what real models contain: in the Fusion 360 Gallery segmentation set, faces come from
extrude sides 50.6 %, extrude ends 15.7 %, cut sides 12.8 %, fillets 10.2 %, revolve sides
5.3 %, chamfers 2.9 %, cut ends 2.4 % [C]
https://arxiv.org/pdf/2104.00706 (note: that is design-history labelling, not surface kind;
the 5.3 % of revolve sides are cylinders/cones/spheres/tori). Across several B-rep datasets
about 50 % of faces are planes (72 % in the reconstruction set), and the ABC set (Onshape,
i.e. Parasolid) has only "a small number of offset, revolution and extrusion surfaces" [C]
https://arxiv.org/html/2506.05417v1 . The ABC paper lists surface types plane, cone,
cylinder, sphere, torus, revolution, extrusion, NURBS and curve types line, circle, ellipse,
parabola, hyperbola, NURBS; the shares are only in a figure I could not read [C]
https://arxiv.org/pdf/1812.06216

Smallest set: plane, cylinder, cone, sphere, torus; line, circle, ellipse as edge curves;
a way to hold "something else" opaque (B-spline surface/curve, written back unchanged);
fillet and chamfer on edges between those. That is about 85-90 % of faces by the data above
(plane + analytic + the fillets they produce) [OWN estimate from the cited shares; not a
published number].

---------------------------------------------------------------------------------------------

## 3. The walls

### (a) Plane cutting cylinder or cone at an angle: conics

Maths is in research-boolean-occ.md section 3.2/3.3. What others do:

- OCCT, SMLib: five conic kinds (line, circle, ellipse, parabola, hyperbola) as curves [C,
  section 1]. Parasolid/ACIS: only line, circle, ellipse as kinds [C by mapping tables]; a
  parabola or hyperbola there has to be a B-curve/intcurve. Practical reading [OWN]: on a cylinder
  only line, circle, ellipse occur; parabola/hyperbola come only from planes cutting cones
  (and from cone/cone). A kernel for turned and sheet parts can start with ellipse and
  refuse cone sections that are not circles or ellipses.
- STEP has all of them as entities (curves list: line, conic, circle, ellipse, hyperbola,
  parabola, trimmed_curve, pcurve, surface_curve, intersection_curve, seam_curve ...) [C]
  https://downloads.steptools.com/stds/smrl/data/resource_docs/geometric_and_topological_representation/sys/contents.htm

### (b) Cylinder against cylinder

- OCCT: analytic only when both axes are parallel, coaxial, or the special plane-conic case;
  otherwise "NoGeometricSolution" and a numerical walk that produces a B-spline [C for
  IntAna_QuadQuadGeo result list; the walk-into-B-spline is [R]].
- SolveSpace: not exact, piecewise-linear marched points [C].
- Parasolid: kept as a procedural intersection curve; exported to NURBS by translators [C].
- STEP: SURFACE_CURVE has `curve_3d`, a list of 1..2 `associated_geometry` (pcurves or
  surfaces) and `master_representation` (which of the three is the master) [C]
  https://steptools.com/docs/cislib/html/t_surface_curve.html . INTERSECTION_CURVE is a
  subtype with the rules: exactly two associated geometry items, and they must lie on
  different surfaces [C] https://steptools.com/stds/stp_aim/html/t_intersection_curve.html .
  So the legal STEP form is: the 3D curve is any curve (in practice a B-spline), tied to its
  two surfaces by pcurves. What fraction of real files use plain EDGE_CURVE with a B-spline
  vs SURFACE_CURVE/INTERSECTION_CURVE: NOT FOUND as a published number.
- Our situation [OWN]: the curve is exactly evaluable (one square root, earlier note), so we
  can keep it as a rule "intersection of surface A and surface B, branch k", exact for
  volume, meshing and classification, and write a B-spline with a stated error into STEP.
  This is what Parasolid does internally [C]. Boundary: the figure-eight and touching cases
  are singular; refuse them.

### (c) Fillets and chamfers

- Rolling-ball: a ball of radius r touches both faces; its centre path and touch lines give
  the blend. Which cases are analytic: OCCT's ChFiKPart package computes the "particular
  cases" directly: fillet between two planes (cylinder), plane with an orthogonal cylinder
  (torus or sphere), plane with an orthogonal cone (torus or sphere), a corner "rotule"
  (torus/sphere); the same pairs exist for symmetric and asymmetric chamfers [C]
  https://occt3d.com/dev/doc/refman/html/package_chfikpart.html and
  https://occt3d.com/dev/doc/refman/html/class_ch_fi_k_part___compute_data.html . All other
  pairs go through the general walking algorithm and become spline surfaces.
- Failure modes OCCT documents: "no initial analysis of errors", failure "if the radius is
  incompatible with the geometry"; unhandled: contour end where 4 or more edges meet; fillet
  intersection with a limiting face not fully inside that face; error codes StartsolFailure
  (maybe radius too big), TwistedSurface, WalkingFailure, Error; HasResult/BadShape give a
  partial result [C]
  https://occt3d.com/dev/doc/refman/html/class_b_rep_fillet_a_p_i___make_fillet.html
- SMLib: rails (touch curves) first, then fillet surface, trim, update topology; sphere or
  torus for some corners; limits: radius smaller than the curvature radii, tangent filleted
  edges with different radii cannot be filleted, "multiple answers can exist" [C]
  https://docs.nvidia.com/smlib/manual/smlib/fillets
- STEP side: constant-radius fillets along straight edges are cylinders, corner/round-edge
  fillets toroidal or spherical, variable radius and complex blends B-spline [C]
  https://takuto-na.github.io/step-standards-explained/format/geometry-and-topology
- Small kernels: monstertruck runs rolling-ball fillets as a separate pass after CSG [C].
  "Blend as a boolean with a tool body" as a published strategy: NOT FOUND [R: it is a known
  CSG trick].
- Why it matters: fillets+chamfers are about 13 % of faces in a design-history dataset [C
  above].
- Proposal [OWN]: copy the ChFiKPart list, not the walking algorithm. A fillet of a straight
  edge between two planes = subtract a tool (prism of "square minus quarter-disc" profile)
  = existing prism and cylinder booleans. A fillet of the rim of a hole or boss (plane with
  orthogonal cylinder) = subtract/add a revolved tool = a torus patch (needs the torus).
  A chamfer = plane or cone, already there. Everything else: refuse, naming the pair of
  surface kinds.

### (d) Sphere, torus, degenerate tori

- OCCT sphere: u in [0, 2pi], v in [-pi/2, pi/2]; closed and periodic in u; at v = +-pi/2 the
  point no longer depends on u (the poles) [C]
  https://occt3d.com/dev/doc/refman/html/class_geom___spherical_surface.html
- OCCT torus: u and v both in [0, 2pi], periodic in both; constructor rejects only negative
  radii, so radius pairs with major < minor are allowed to exist; setters demand major >
  minor [C] https://occt3d.com/dev/doc/refman/html/class_geom___toroidal_surface.html
- STEP: TOROIDAL_SURFACE has no radius rule on its page [C]
  https://steptools.com/stds/stp_aim/html/t_toroidal_surface.html . DEGENERATE_TOROIDAL_SURFACE
  adds a boolean `select_outer` and the rule major_radius < minor_radius [C]
  https://steptools.com/stds/stp_aim/html/t_degenerate_toroidal_surface.html . Reading
  [OWN, standard geometry]: with major < minor the torus crosses its own axis; select_outer
  picks the outer part (apple) or the inner part (lemon). A reader must therefore accept
  spindle tori, which another summary also warns about [C]
  https://takuto-na.github.io/step-standards-explained/format/geometry-and-topology
- Our decision (kept two patches per lemon/apple) matches the structure: the face touches
  its own axis at two tips, where the parametrisation degenerates. Cut each face into
  patches that touch a pole only along an edge of zero 3D length (OCCT calls this a
  degenerate edge, handled in 2D, see earlier note step 12).

### (e) Robustness policy

- OCCT: per-shape tolerance, growing during operations; read default precision 0.0001 mm,
  edge tolerances recomputed, ShapeFix runs by default on STEP import; missing pcurves are
  computed by projection [C]
  https://occt3d.com/dev/doc/overview/html/occt_user_guides__step.html . Validity check is
  necessary, not sufficient (earlier note).
- Parasolid: fixed modelling resolution plus "tolerant" edges/vertices when needed: [R]. I
  could not open the Parasolid manuals (behind login or scribd). The number 1e-8 in a
  1000-unit box is [R] and unverified.
- SMLib: edge tolerances adjusted to the distance between 3D curve and its 2D image [C]
  https://docs.nvidia.com/smlib/manual/smlib/geometry/index.html
- CGAL: exact predicates (decisions) with possibly inexact constructions (new points); the
  stated reason: predicates steer the algorithm, so they must be right [C]
  https://doc.cgal.org/latest/Kernel_23/index.html
- "Refuse rather than be wrong": no kernel states it as a policy [OWN reading]. What exists:
  OCCT IsDone/HasResult/BadShape/error statuses [C]; SMLib status flags returned by almost
  every method [C]
  https://docs.nvidia.com/smlib/manual/smlib/general-usage/index.html ; SolveSpace
  `booleanFailed` flag on the shell and "force NURBS to mesh" fallback [C, surface.h and
  issue 1441]; Manifold promises manifold output "without caveats" [C]; BRL-CAD admits
  possibly incorrect output [C]. So "refuse" exists as an error code, but the usual kernels
  still return something that may be wrong when a decision falls inside tolerance. Our policy
  (exact decisions or a typed Refusal) is closest to CGAL's predicates, applied to analytic
  geometry. That is a real difference, not a copy.

---------------------------------------------------------------------------------------------

## 4. Reading STEP

What a minimal reader must handle to open files from the big systems:

- Part 21 text: forward references, so two passes (collect entities, then resolve) [C]
  https://takuto-na.github.io/step-standards-explained/implementation/common-pitfalls ; units
  (mm vs m), uncertainty value that differs between sender and receiver, orientation flags
  on FACE_BOUND / ORIENTED_EDGE that can make a solid look open, \X2\ unicode escapes [C, same
  page].
- Topology: MANIFOLD_SOLID_BREP, CLOSED_SHELL, ADVANCED_FACE, FACE_BOUND/FACE_OUTER_BOUND,
  EDGE_LOOP, ORIENTED_EDGE, EDGE_CURVE, VERTEX_POINT; solids with voids via
  ORIENTED_CLOSED_SHELL; every EDGE_CURVE shared by exactly two faces as a check [C]
  https://takuto-na.github.io/step-standards-explained/format/geometry-and-topology . OCCT
  list: vertex_point, oriented_edge, face_bound, advanced_face, closed_shell,
  manifold_solid_brep, brep_with_voids, faceted_brep, shell_based_surface_model [C]
  https://occt3d.com/dev/doc/overview/html/occt_user_guides__step.html
- Geometry: PLANE, CYLINDRICAL_SURFACE, CONICAL_SURFACE, SPHERICAL_SURFACE,
  TOROIDAL_SURFACE (+ degenerate), SURFACE_OF_LINEAR_EXTRUSION, SURFACE_OF_REVOLUTION,
  OFFSET_SURFACE, B_SPLINE_SURFACE_WITH_KNOTS (also as complex entity for rational) ; curves
  LINE, CIRCLE, ELLIPSE, PARABOLA, HYPERBOLA, B_SPLINE_CURVE_WITH_KNOTS, TRIMMED_CURVE,
  COMPOSITE_CURVE, PCURVE, SURFACE_CURVE [C for the OCCT list; the complex-entity form for
  rational splines is [R]]. Degree-1 B-splines are used by CAD systems as polylines [C,
  takuto page].
- Edges can come with a 3D curve, a 2D pcurve in a face's (u,v), or both; OCCT recomputes
  missing pcurves by projection and lets the user prefer 3D (read.surfacecurve.mode) [C,
  OCCT STEP guide].
- Healing is not optional in practice: OCCT runs ShapeFix by default; truck has a `healing`
  module for imported solids; techsoft3d's reader has a healing step that is "not enabled by
  default" for speed [C]
  https://docs.techsoft3d.com/exchange/2024/start/format/step_reader.html
- Checks that need no kernel: VALUATION_PROPERTY area/volume if present, compare after import
  [C, takuto page].

Frequency in real files: the only published numbers I found are about faces of datasets
(about 50 % planes; 72 % in one set) [C, Better STEP, link above], and a type list for ABC
with the shares in a figure only [C]. No published entity-count statistics for STEP files and
no CAx-IF recommended-practice text on how often curves are B-spline or trimmed were found.
How often a cylinder arrives as two half faces vs one face with a seam edge: NOT FOUND. [R]
Parasolid-based exporters give one face with a seam; some systems split at 180 degrees: do
not rely on this; the reader must accept both, because STEP allows both. A cheap way to get
real numbers [OWN]: take 20-50 STEP files of known origin (e.g. from the ABC set) and count
entity names with a ten-line script. I did not download any file (needs your permission).

How existing small readers are built:

- ruststep (truck's): EXPRESS compiler `espr` generates Rust types from the schema; the
  `ruststep` crate reads Part 21; README says "experimental, DO NOT USE FOR PRODUCT", writing
  is TODO [C] https://github.com/ricosjp/ruststep . truck-stepio sits on it and converts to
  truck shapes; entity coverage listed in section 1 [C].
- step-io (Rust, new): reads all mainstream APs, writes AP242 only, entity set "curated to
  what real files use", anything dropped is reported with a reason [C]
  https://github.com/elgar328/step-io . Idea worth copying: a reported drop list.
- OCCT STEPControl: reader + ShapeFix + tolerance policy above [C].
- stepcode (EXPRESS toolkit, C++) and FreeCAD's import (which is OCCT's reader plus
  FreeCAD's own healing options): [R], not read.
- One more datum: a 2025 paper says STEP "requires a proprietary CAD kernel to read and
  process it" and that converting the ABC set took about one CPU-year; OCCT meshing failed
  on 1.56 % of ABC patches [C] https://arxiv.org/html/2506.05417v1

---------------------------------------------------------------------------------------------

## 5. Is our own kernel defensible?

What we give up against binding OCCT (opencascade-rs) [OWN unless tagged]:

- Years of fixes in booleans, fillets (ChFi3d), STEP read incl. healing, offsets, shell,
  sweep, loft. Fillets and chamfers, STEP import/export are listed as "major goals", not
  done, even in the Rust bindings; the bindings are "a major work in progress", spare time
  work [C] https://github.com/bschwind/opencascade-rs
- Free robustness on ugly input: OCCT reads files from any big system and heals them.
- Build weight: OCCT builds from source by default via CMake and a C++ compiler; linking an
  installed OCCT cuts build time [C, same link]. License LGPL-2.1 [C]. A "small program" is
  hard to keep small with it; its size in MB: NOT FOUND.

What we gain:

- Size, readability, clean-room provenance, one language (Rust), no C++ build.
- The refusal policy. OCCT's documented behaviour is to continue and raise tolerances, and
  "validity check is necessary but not sufficient" (earlier note). A wrapper cannot turn that
  into "exact or refuse". [OWN]
- Face and edge identity under our rules (ids, patches), needed for sheet-metal features.

Against truck as a base: NURBS-first, so cylinder-cylinder, ellipse edges and coincidence
tests are approximations by construction [C for kinds; OWN for consequence]; its booleans are
"and"/"or" on NURBS shells [C]. It cannot give "exact or refuse" either.

Honest verdict [OWN]: defensible only because of scope. A general-purpose kernel is where
Fornjot lost six years [C]. A kernel for prisms, holes, cones, turned parts, folded sheet
metal and the fillet cases of the ChFiKPart list is a small, closed problem; the earlier
blocks already show that. The decision should be reviewed at one gate: when sphere, torus and
ellipse edges are done and a set of real STEP files can be read. If at that point booleans on
real parts refuse more than half of the cases, use OCCT as a second opinion (checker) rather
than as a base.

---------------------------------------------------------------------------------------------

## 6. The order CADaster should build in

Section 6 of surfaces.md proposes: 1 ids and patches; 2 sphere and torus; 3 chamfer/fillet
of straight edges; 4 ellipse, then torus fillets and cylinder/cylinder; 5 STEP in for the five
kinds, splines opaque; 6 spline surfaces.

Where I agree:
- 1 first (a face owns patches): SolveSpace's reuse of identical curves and OCCT's
  "decide each question once" say the same [C/earlier note].
- Sphere and torus before cylinder/cylinder; splines last; no new kind for offsets of
  elementary surfaces (offset of a plane is a plane, etc. [OWN]; OCCT/Parasolid/SMLib do hold
  an offset kind for general surfaces [C], so only the general case needs one later).

Where I disagree, and why:

1. Ellipse before sphere/torus, as step 2. A plane cutting a cylinder or cone at an angle
   (mitres, angled holes, gussets, pipe ends) is far more common than spheres, and the
   conic work (ellipse edge, plane/cylinder and plane/cone intersection, point-on-ellipse
   classification) is needed by the torus step anyway (plane/torus sections, cone sections).
   Evidence of what matters: planes about 50 %+ of faces and extrudes/cuts dominate [C].
   Keep parabola/hyperbola as refusals (not on cylinders; only cone sections).
2. STEP in earlier: right after step 1, for planes, cylinders, cones and B-splines as
   opaque. Reason: (i) real files are the only honest test corpus (others needed years to
   learn this: OCCT healing, truck healing, step-io drop reports [C]); (ii) reading forces
   the seam / closed face / pcurve decisions that "a face owns patches" must already
   settle; (iii) refusal on read ("this file has a degenerate torus") is the same mechanism
   as refusal in the boolean. It costs one block, and it shows early which kinds files really
   use. Counter-argument [OWN]: the checker (`tools/check_step.py`) already exists for
   output; if input is too costly, a counting script (section 4) is the cheap half-step.
3. Fillets: do them as boolean with tool bodies and stop at the ChFiKPart list (plane-plane,
   plane-cylinder, plane-cone, orthogonal; corner sphere). Surfaces.md puts "fillet of
   straight edges" before the torus, which is right for plane-plane (cylinder) only. The
   plane-cylinder case (hole rim, boss foot) is a torus, so it follows the torus step, not
   the ellipse step.
4. Cylinder/cylinder (quartic) does not need the general "spline" step: hold it as a rule
   ("intersection of A and B, branch k") evaluated exactly, written as spline with error
   to STEP (Parasolid's way [C]). Add after torus; refuse singular positions.
5. Screw surface: keep as is. OCCT 8 added a circular helicoid as its own kind [C] which
   supports the choice; STEP has no name for it, so the B-spline dress is correct.

Proposed order [OWN]:

1. Ids, patches, seam handling (as surfaces.md step 1).
2. Ellipse as edge curve: plane vs cylinder/cone at any angle; refuse parabola/hyperbola.
3. STEP in: elementary kinds, extrusion/revolution, B-spline opaque, pcurves optional,
   drop/refusal report; counting script on real files first.
4. Sphere and torus, revolve with arcs, lemon/apple as two patches; accept
   DEGENERATE_TOROIDAL_SURFACE on read.
5. Fillets and chamfers of the ChFiKPart list, through tool bodies.
6. Cylinder/cylinder and plane/torus curves as rules; refuse singular positions.
7. Variable radius, general blends, offsets of general surfaces, splines as a kind: only on
   demand from a real part.

## 7. Shortcuts others use that we should take

- Blends as booleans with a revolved or extruded tool body, limited to the analytic list
  [C for the list; OWN for the method].
- Intersection curves kept as rules, STEP gets a tolerant B-spline plus the two surfaces
  (INTERSECTION_CURVE or SURFACE_CURVE with pcurves) [C for Parasolid keeping them
  procedural and for the STEP form].
- Reuse an existing exact curve when a new one equals it (forward or reversed) [C,
  SolveSpace].
- Fewer booleans: build sketch with holes and extrude once (SolveSpace's own advice) [C];
  for us: sheet metal flange and cutout in one sketch.
- Split closed faces (cylinder, sphere, torus) into patches at seams and poles; accept both
  forms on read [OWN; consistent with OCCT degenerate-edge handling in the earlier note].
- Typed refusal naming the pair of surface kinds (OCCT's NoGeometricSolution style [C],
  SMLib status codes [C], step-io reported drops [C]).
- Check with an outside kernel: OCCT as a second opinion on volume and validity (not as the
  base). [OWN]
- Coincidence by exact type-specific tests, not by intersecting (earlier note); tangent and
  three-tangent positions refused, because that is where SolveSpace fails [C].

---------------------------------------------------------------------------------------------

## 8. Ten sources most worth reading in full

1. OCCT quadric-quadric intersection class (what is closed-form, what is not):
   https://occt3d.com/dev/doc/refman/html/class_int_ana___quad_quad_geo.html
2. OCCT ChFiKPart_ComputeData (the analytic fillet cases) and package index:
   https://occt3d.com/dev/doc/refman/html/class_ch_fi_k_part___compute_data.html
3. OCCT BRepFilletAPI_MakeFillet (failure statuses, limits):
   https://occt3d.com/dev/doc/refman/html/class_b_rep_fillet_a_p_i___make_fillet.html
4. SolveSpace src/srf/surfinter.cpp (a small kernel's exact-vs-marched decisions):
   https://raw.githubusercontent.com/solvespace/solvespace/master/src/srf/surfinter.cpp
5. SolveSpace issue 1441 and linked 1291 (triple-tangent boolean failure):
   https://github.com/solvespace/solvespace/issues/1441
6. SMLib manual, fillets chapter:
   https://docs.nvidia.com/smlib/manual/smlib/fillets
7. OCCT STEP user guide (what a reader must do: tolerance, pcurves, ShapeFix):
   https://occt3d.com/dev/doc/overview/html/occt_user_guides__step.html
8. STEP resource part 42 entity pages: surface_curve, intersection_curve,
   degenerate_toroidal_surface:
   https://steptools.com/docs/cislib/html/t_surface_curve.html
9. Fornjot's last post and its "why b-rep" post (what a solo b-rep project lived through):
   https://ai-news-9hr.pages.dev/news/2026-06-20/e015999ccce1
   https://fornjot.pages.dev/blog/why-fornjot-is-using-boundary-representation
10. BRL-CAD NURBS boolean development guide (list of what goes wrong in numeric booleans):
    https://brlcad.org/docs/cad/devguides/en/bool_eval_development.html

Also useful: Better STEP paper (dataset statistics and STEP pain):
https://arxiv.org/html/2506.05417v1 ; CGAL robustness text:
https://doc.cgal.org/latest/Kernel_23/index.html

## 9. Not found

- Jonathan Westhues' own regrets/notes for SolveSpace; truck's roadmap text; BRL-CAD history
  page (wiki offline); CGM geometry kinds; Parasolid and ACIS manuals (login/scribd);
  Parasolid tolerance numbers; any published statistics of STEP entities; how often
  cylinders arrive as two halves; the shares in the ABC figure; Fornjot's list of surface
  kinds; stepcode and FreeCAD import internals; any source that states "refuse rather than
  be wrong" as a kernel policy.
