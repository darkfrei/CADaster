# cadaster-kernel, block 9: cut, common and fuse of bodies with flat faces (stage A)

Clean room, as the earlier blocks: work from this text, from the crate itself (your working
copy is /home/claude/work/kernel-b9) and from /home/claude/cadaster/docs/
research-boolean-occ.md, which describes in our own words how the General Fuse of
OpenCascade works and gives a staged plan; this block is its stage A. Do NOT open
/home/claude/ref, /home/claude/exp, ~/.cargo/registry, the other crates of this project, or
the source of any CAD kernel or mesh boolean library, and do not search the web for source
code. Textbooks and papers on the method are fine.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`.

Other writers change the existing files of the crate at the same time. So: put your code
into NEW files (src/boolean.rs and helpers src/boolean_*.rs), your tests into the new file
tests/boolean.rs, your passport text into the new file PASSPORT-boolean.md; in src/lib.rs
add only `mod` lines and one `pub use` line. If you truly need a change in an existing file
(for example a constructor for `Body`), keep it to added items, and list every such change
in your report. No dependencies, `#![forbid(unsafe_code)]`, all 102 existing tests stay
green, never panic. Where you cannot guarantee a correct body, refuse.

## New public items
```rust
pub enum Combine { Cut, Common, Fuse }

/// a.cut(b): a without b; common: what both hold; fuse: both together. Both bodies are in
/// the same coordinates. The result must be ONE connected solid (it may have hollows).
pub fn combine(a: &Body, b: &Body, how: Combine) -> Result<Body, Refusal>;

impl Body {
    /// the same body at another place: a point p goes to origin + p.x * x + p.y * y + p.z * z;
    /// x, y, z must be unit, square to each other and right-handed (else NotFinite /
    /// Unsupported). Every kind of body can be moved.
    pub fn placed(&self, origin: Vec3, x: Vec3, y: Vec3, z: Vec3) -> Result<Body, Refusal>;
}
```
New refusals: `Refusal::Empty` (nothing is left: a cut that removes all, a common of bodies
that do not meet), `Refusal::Pieces` (the result falls into more than one solid),
`Refusal::Touching` (the bodies meet in a way this stage cannot decide safely).

## What is supported in this stage
Both bodies have only flat faces (any direction; faces may have holes, bodies may be
non-convex: prisms of any outline with holes, bosses and pockets). Any other face in either
body: Unsupported. (`placed` works for all bodies.)
Follow the pipeline of the research text: one pool of vertices with one fixed snap length
(the tolerance of the kernel), contacts from low to high dimension (vertex/vertex,
vertex/edge, edge/edge, vertex/face, edge/face, face/face), splitting of edges, section
edges from face/face lines, splitting of faces by tracing closed loops in the plane of the
face, merging of coinciding pieces, classifying each piece IN / OUT / ON the other body,
selecting pieces per operation, assembling the shell, merging coplanar neighbouring pieces
of the result back into one face where they came from one plane (so a cut that only drills
a pocket does not leave a face in fragments).
Must be handled, not refused: coplanar faces that overlap (a block standing ON a plate and
fused; a tool flush with a face of the object), edges lying in faces, shared edges, shared
vertices, a tool that sticks out on several sides, a tool wholly inside (cut: a hollow;
allowed), bodies that do not meet (fuse: Pieces; cut: a clone of a; common: Empty).
You may refuse with Touching what you cannot decide safely (contacts closer than a few
snap lengths but not within one). Never return a wrong body.

Volume and area of the result: exact from the flat faces (divergence theorem); `check`,
`mesh`, `step`, `face_at` must work; `boss`, `pocket`, `through_hole`, `drill` on the result
should work where their own rules allow (the result is an ordinary body with flat faces).

## Tests (tests/boolean.rs); every Ok result: check() ok and judge valid
Bodies: box(x0,y0,z0,x1,y1,z1) = prism placed; use `placed` to turn bodies.
1. box(0,0,0,10,10,10) and box(5,5,5,15,15,15): common 125, cut 875, fuse 1875.
2. the identities for 200 random pairs of boxes turned by random angles (general position):
   vol(a cut b) + vol(common) = vol(a); vol(fuse) = vol(a) + vol(b) - vol(common), to 1e-9
   relative; pairs that give Pieces, Empty or Touching are counted and must stay below 30 %.
3. coplanar: plate box(0,0,0,40,30,5), block box(10,10,5,20,20,15): fuse 6000 + 1000,
   one solid, the face z = 5 is one face with the footprint removed (count faces: 11).
4. flush tool: plate cut box(-1,-1,2,10,10,6): a corner step; volume by formula.
5. through slot: plate cut box(15,-5,-5,25,35,10): Pieces. The same slot not reaching one
   end, box(15,5,-5,25,35,10): one solid, volume by formula.
6. tool inside: box(0,0,0,20,20,20) cut box(5,5,5,15,15,15): volume 7000, a hollow, judge valid.
7. L profile prism fused with a gusset (a triangular prism in the corner); a prism with a
   hole cut by a box through the hole; a boss/pocket body cut by a turned box: volumes
   checked against the judge's own boolean of the two STEP files if you can call it, else
   by the identities.
8. tetrahedron-like wedges (prisms of triangles turned in space) against boxes: identities.
9. not flat: a cylinder (`prism` of a circle) as either body: Unsupported.
10. equal bodies: common = the body, cut = Empty, fuse = the body.
11. result is usable: after test 3, `pocket` on the top of the block and `drill` through the
   plate away from the block work and give their formula volumes.
12. 2000 random pairs: never a panic.
Write the STEP files of tests 1, 3, 4, 5b, 6 to /tmp/b9/*.step and report the judge lines.

## Hand in
The new files, the lines in lib.rs, PASSPORT-boolean.md (data structures, the snap rule,
how loops are traced, how IN/OUT is decided, what is refused, what you doubt), the list of
changes to existing files. Report honestly what does not work.
