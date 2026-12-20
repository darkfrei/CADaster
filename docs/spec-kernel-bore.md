# cadaster-kernel, block 7: a hole with a profile (`bore`) and the walls of a hole (`walls`)

Clean room, as blocks 1 to 6: work from this text and from the crate itself (your working
copy is /home/claude/work/kernel-b7; the earlier specs are in /home/claude/cadaster/docs/
spec-kernel-*.md, which you may read; block 6, `drill`, is the base of this one: read
src/drill.rs and its part of PASSPORT.md first). Do NOT open /home/claude/ref,
/home/claude/exp, ~/.cargo/registry, the other crates of this project, or any other CAD
kernel source, and do not search the web for kernel source.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`.

The rule holds: the API only grows. Every existing public item keeps its meaning, every
existing test stays green (102 now), no dependencies, `#![forbid(unsafe_code)]`. Where you
cannot guarantee a correct body, refuse; never build a wrong one, never panic.

## Why
A countersunk screw needs a cone under its head, a socket head screw a wider flat-bottomed
step (counterbore), and the edges of holes in sheet get a small chamfer. All of these are
one thing: a round hole whose radius changes along its axis.

## New functions
```rust
impl Body {
    /// like `drill`, but the radius follows a profile along the axis. `profile` is a list
    /// of points [t, r]: t in mm along `dir` from `origin`, r the radius there. t never
    /// goes back; between two points the radius changes evenly (same r: a cylinder,
    /// different r: a cone); two points with the same t are a step (a flat ring square to
    /// the axis). The negative body is this profile turned around the axis, closed by flat
    /// discs at its first and last point. Everything of the body inside it is removed.
    /// Answers the number of walls cut (0: nothing met, body unchanged). On a refusal the
    /// body is unchanged.
    pub fn bore(&mut self, origin: Vec3, dir: Vec3, profile: &[[f64; 2]]) -> Result<usize, Refusal>;

    /// asks without cutting: where would `drill(origin, dir, radius, from, to)` go through
    /// material? One pair per wall: the distances along `dir` from `origin` where the AXIS
    /// enters and leaves the wall (for a blind end: the end of the stretch). The same
    /// refusals as `drill`; the body is never changed.
    pub fn walls(&self, origin: Vec3, dir: Vec3, radius: f64, from: f64, to: f64) -> Result<Vec<[f64; 2]>, Refusal>;
}
```
`drill(o, d, r, from, to)` must give the same body as `bore(o, d, &[[from, r], [to, r]])`.

### What is supported
Everything `drill` supports, with these rules for the profile:
- where the negative body goes into or comes out of the material through a flat face that
  is SQUARE to the axis, any part of the profile may cross it (the cut curve is a circle).
  The crossing may lie exactly on a point of the profile (a countersink starts exactly on
  the face): positions within the kernel tolerance of a profile point snap to it, and no
  face of zero height is made.
- through a flat face that is TILTED to the axis only a cylinder part of the profile may
  cross (an ellipse, as in block 6); a cone or a step there: Unsupported.
- inside a wall the profile makes its faces: cylinder, cone (use the existing cone
  surface), flat ring for a step. A part of the profile with r growing along the axis
  inside material (an undercut seen from the entry) is allowed when both ends are open
  (a chamfer on the exit side of a through hole); otherwise as it comes.
- the first or last point may lie inside material: a flat round floor there (blind).
- several walls in one call, each as above.
- clear of everything else, as in block 6, measured with the largest radius of the
  profile over the stretch concerned (or finer if you can do it safely).

### Refusals
NotFinite; NotPositive (a radius <= 0, `dir` of length 0, fewer than 2 points, the whole
profile of length 0); new `Refusal::BadProfile`: t goes back, or three points with the same
t; the others as in block 6.

### Everything else
As in block 6: `check`, exact `volume` (frustums and cylinders between planes square to the
axis; a tilted crossing only on cylinder parts, as before), `area`, `mesh` (watertight),
`step` (judge: valid), `face_at`. Later `bore`/`drill` calls clear of earlier ones work.

## Tests to add (tests/bore.rs), each Ok case with the judge
The box B is `prism` of (0,0) (60,0) (60,40) (0,40), height 10: 24000 mm3. pi = 3.14159265.
1. drill equals bore with two points (volume, area, face count) for tests 1 to 4 of block 6.
2. countersink from the top: origin (30,20,10) dir (0,0,-1), profile [0,8] [4,4] [10,4]
   (a 90 degree cone from r 8 to r 4, then the hole): removed = frustum
   pi 4 (64 + 32 + 16)/3 = 469.1445 plus cylinder pi 16 x 6 = 301.5929: volume 23229.2626.
3. the same with the profile starting above the face: [-2,8] [0,8] [4,4] [12,4]: same body.
4. counterbore: origin (30,20,10) dir (0,0,-1), profile [0,7] [5,7] [5,4] [10,4]:
   removed pi 49 x 5 + pi 16 x 5 = 1021.0176: volume 22978.9824.
5. chamfers on both faces of a through hole: profile [0,5] [1,4] [9,4] [10,5] from the top:
   removed = 2 x pi 1 (25 + 20 + 16)/3 + pi 16 x 8 = 529.8820: volume 23470.1180.
6. blind countersunk: profile [0,6] [3,3] [7,3] from the top: frustum pi 3 (36+18+9)/3 =
   197.9203 + pi 9 x 4 = 113.0973: volume 23688.9823; the floor is a disc of r 3.
7. sideways through the U profile of block 6 with a counterbore on the outside of the
   first flange (choose numbers; volume by formula).
8. a tilted cylinder with a cone crossing the face: Unsupported; a tilted plain cylinder
   given as bore: equal to drill.
9. `walls`: B, origin (30,20,-5) dir z r 4 from 0 to 30: [[5, 15]]; the U profile sideways:
   two pairs; a miss: empty; an edge case of drill: the same refusal; body unchanged.
10. refusals: BadProfile (t goes back; three equal t), radius 0, one point, NaN.
11. random: 300 random profiles (2 to 5 points) along z and x on B and on the U profile:
   never a panic; every Ok has check() ok and the volume of a formula computed
   independently in the test.
12. after a bore: a second bore clear of the first; boss and pocket on an untouched face.

## Hand in
All in /home/claude/work/kernel-b7: sources, tests, PASSPORT.md extended. STEP files of
tests 2 to 7 in /tmp/b7/*.step with the judge line of each. Report honestly what does not
work or what you doubt.
