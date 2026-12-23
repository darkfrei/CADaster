# The general boolean: design note (2026-12-23; src/boolean_any.rs, boolean_any_trim.rs)

Task: cut, fuse and common between two bodies whose faces lie on ANY surfaces of the kernel: planes, cylinders,
cones, spheres, tori, splines, and the walls of twisted bodies. Clean room: textbook mathematics only.

## 0. One kind less
A twisted wall (`Surface::Screw`) can only be measured, meshed and written as a WHOLE face: its form is stored
with its ends, so a wall with a hole in it cannot be held. A body with such walls is therefore first rewritten: every
screw face becomes the spline surface that the STEP writer would write for it, every helix edge the spline curve
beside it, both from the same control points (so they fit together to rounding). The largest distance from the
true wall is 1e-8 mm for each mm of radius over 1 (`Body::spline_error`; under 1e-6 mm for a 30 mm vase). Numbers
of faces, edges and vertices stay as they are.

## 1. The points first, then the curves
Usually one intersects two SURFACES and then trims the curves by both faces. Here the ends of the curves are found
first, which gives the topology without any comparing of coordinates:
- a curve in which face F of A meets face G of B can only end where an EDGE of F goes through G, or an edge of G goes
  through F. Such a point ("pierce") is a root of the signed distance to the surface along the edge. It is found once
  for an edge and a face, so the two faces beside the edge share it as one vertex by construction;
- from every such point one curve of (F, G) starts, inwards. It is followed (marching: a step along the cross product of the
  two normals, brought back by Newton steps onto both surfaces and the plane square to the step) until it
  arrives at another pierce of the same pair;
- what is left are closed curves that touch no edge. Their start points come from the triangle meshes of the two faces:
  every place where the meshes cross or come closer than their own error must be EXPLAINED: Newton steps lead from it to
  a curve already known, or to a place outside one of the faces, or to a new closed curve (which is then followed), or
  the surfaces are measured to be apart there by more than 1e-4 mm. A place that is none of these (the surfaces
  touch without crossing) refuses the whole operation.
Step control: neither the direction nor a normal turns by more than 0.12 rad in a step.

## 2. The edges that come out of it
Exact where a closed form exists and the ends lie on it: plane/plane a line; plane/cylinder a line, circle or
ellipse; plane/sphere a circle; two surfaces of revolution about one axis (a plane square to it, too) a circle.
Everything else is a spline of degree 5 through points of the true curve; its pieces are halved, each where it is needed, until all
are within 2e-7 mm of both surfaces, measured between the points (300 pieces at most). Where an end lies on an older edge that is itself only
within the uncertainty of its faces, that small offset is led out evenly along the new curve and added to the
tolerance.
Bodies with nothing but planes, cylinders and cones do not come here at all as long as the older booleans take them.

## 3. Splitting the faces
Every curve lies in F and in G and has a direction: (normal of F) x (normal of G). On F the part to its left is inside B, on
G the part to its left is outside A: so the side is known from the sign of a cross product, not from a test with
rays. The outlines of the parts are walked: at a pierce an outline turns from the old edge into the curve; where an
edge of G comes through F it goes from one curve into the next. There is never a choice, so no angles are
compared.
Which outlines belong to one part (an outline and the holes in it) is told in the flat picture (u, v) of the
surface, periodic where the surface is closed: from the highest point of a hole one looks straight up; the outline met
first belongs to the same part. This works on a cylinder without a seam, on a ring and on a ball.

## 4. Inside or outside
1. A part with a cut curve in its outline knows it (section 3). All curves of a part must say the same.
2. A part shares its old, uncut edges with parts of the neighbour faces: they are on the same side. A contradiction anywhere
   refuses.
3. Only a whole skin that no curve touches is asked with a point: rays through the triangle mesh of the other body, three
   directions, from a point farther from the skin than the mesh may be off.

## 5. Putting together
cut: A outside + B inside, turned over; common: A inside + B inside; fuse: A outside + B outside. Both faces of a curve
use the same edge and the same vertices, so the skin is closed by construction. Seams that are no longer needed are taken out.
A `Body` can hold several separate solids as far as its lists and `check` go, but `write_step`
writes every shell but that of face 0 as a HOLLOW, and the geometric check refuses it: so a result in several pieces is
refused (`Pieces`), as in the older booleans.

## 6. The proof
Every result, before it is given out:
1. `check` (every edge used twice, once each way) and the geometric check with the gaps of all edges, no looser than the two bodies were;
2. closed meshes at two chord sizes, and the volume of the mesh against the measured one;
3. an independent test along lines: the box of every tool is crossed by 48 x 48 lines in three directions; on each
   line the stretches inside the result's mesh are compared with what the operation says about the stretches inside the
   ORIGINAL meshes of A and B (no curve and no part of the algorithm above is used). The volume in which they
   differ must be explained by the errors of the meshes, and no place clear of all skins may differ;
4. the measured change of the volume against the common volume along the same lines (3 percent and the error of the meshes).
   Only faces that changed are measured, and of a spline wall only the loops that changed: the flux through it is a sum over its loops.
A result that fails is a refusal (`Touching`, with words), never a body.
The tests are sharper: V(cut) + V(common) = V(A) and V(fuse) = V(A) + V(B) - V(common) to 1e-8 of V(A); the common volume along
400 x 400 lines at two chords, extrapolated to chord 0, agrees with the faces to 1e-5 .. 1e-4. A wrong result on purpose (a hole 2 percent
too wide, or 0.1 mm too deep) is seen.

## 7. What was measured (2026-12-23)
- Ladder (12 made bodies, 40 files of the owner; 20 places each, a small rod and a small box pointing inwards: 2080 cuts): the older `combine` takes
  1638 and refuses 442 (Unsupported); `combine_any` takes 2079 and refuses 1 (a curve shorter than 1e-4 mm). Wrong 0, panics 0; the slowest cut
  1.7 s, 0.2 s in the mean.
- Larger tools (rod, box, ball, ring, cone, 3 to 12 percent of the body's size, thrown at the same 52 bodies at a slant), all three operations: 745
  taken, 27 in pieces, 2 refused (a result that could not be meshed or closed), wrong 0; 2 tries on one file (6 operations) were stopped
  after a minute (the mesher, see 8).
- 81 results written to STEP are valid single solids for a judge outside this kernel, with the same volumes.
- Time on the shared, loaded machine: one dimple in a twisted wall 0.6 s, of it two thirds the proof (most of that meshing the result twice) and a quarter
  meshing the vase. One after the other it grows with the holes already there (0.4 s the first, 1.4 s the 50th; 63 s together), because
  the whole wall is meshed and checked again each time. `cut_many`: 10 at once 1.2 s, 50 at once 3.7 s.

## 8. What is refused, and what the next round should be
Refused:
- surfaces that touch without crossing, or cross at less than 0.6 degrees (0.3 degrees between an edge and a face);
- faces of both bodies on one surface that overlap, as soon as a curved face is cut in the same operation (a flat tool end flush with a flat
  face is taken by the older `change` when only planes, cylinders and cones meet);
- a face through a corner, or an edge of one body through an edge of the other (nearer than 1e-5 mm);
- a result in pieces; nothing left; a result that the mesher cannot close.
Known weakness beside it: the general mesher (mesh_any.rs, the limit of 2 million points) can take minutes before it gives up on a cone face
that is cut close beside its tip; the older `combine` meets the same.
Next: (1) overlapping flat faces together with curved cuts (flush tools); (2) results in several pieces as a list of bodies; (3) proving a
small cut in a big wall locally, so that a chain does not grow; (4) curves through corners.
