# A mirror image that is the body mirrored (work "kern1")

Point 1 of the work (row 109). The points on the loft (113, 114) are not in this file until they are in the tree.

## Changes
### Mended
- **A part with an applied cut, fuse or common that is mirrored afterwards is its real mirror image** (`mirror plane xz row A`, with `copy` too,
  in a code, for members of an assembly). Before, the tool stood on the wrong side in the image: a wrong, closed body without a word.
- **The same for faces that were moved before the mirror**: a box 10 high, its top moved up by 5 and then mirrored in XY, was 5 high (3000
  instead of 9000 mm3). It is 15 high.
- `mirror off` gives back the part as it was before the mirror, also when it was cut or its faces were moved while it was mirrored.
### Added
- **The mirror is measured.** After every mirror the program measures the image itself (volume, area, number of faces, box, what its triangles
  enclose) and compares it with the body before. When they differ the mirror is refused with the two numbers and nothing is changed.

## Guide
Mirror a part before or after you cut it: both give the same body. If the program ever says "is not mirrored: the volume of the image is ..",
that is a fault of the program, not of your drawing; the part is untouched.

## Commands
No new word. `mirror plane xy|xz|yz [row <row>] [copy]` and `mirror off` as before.
Example: `part name Box; sketch xy; rect from 0 0 to 30 20; extrude height 10; move face near 15 10 10 by 0 0 5; mirror plane xy row Box; measure volume` -> 9000.000 mm3 (0.0.120: 3000.000).

## Why the fault was there
The steps make a body, and the mirror turns the finished body over. A step with a kept body, or one that moves faces, keeps places as the part is
SEEN. When the part is seen in a mirror, those places must be turned back before the step is laid. The program turned them back with the mirror the part
has NOW, also for steps that were given before there was a mirror: those were turned over twice, so in the image they stood where they had stood
in the original. The mirror of the kernel itself was right. Where the part is alike on both sides of the plane but for the cut, the volume
stays the same and only the box tells: a check of the volume alone does not find this.

## Choices made
- Every such step remembers the mirror in which it was given (`Step::seen`), so it does not matter what mirror comes later. Turning the places over at
  every mirror would have changed what the log says.
- The inner form of the full files gets one field at the end of `Step`; FORM stays 1. **A full file of an older version does not say it.** Its steps are read as that
  version read them, so a wrong image that was saved in one stays as it was saved. Opening the project from its .cdf, or its code, makes it anew and right.
- The guard asks the body before the mirror to be mirrored by the kernel, and compares with that. `mirror .. copy` also looks whether every body of the
  original has its image where it must stand.
- Cost: about 70 ms for a free-form body of 3 faces, 3 ms for a plate with holes, once for each mirror command, not for later changes of the part.
- **What old files give**: a .cdf or a code that mirrors after an applied step, or after moved faces, gives another (the right) body now.

## Where else a number is said or a body handed on without a check (looked for, by reading)
- Repaired: moved faces (above).
- `Body::mirrored` compares volume and area but not the box; the box is compared where the part is mirrored. Tools that are mirrored for a gear go without it.
- `Body::placed` (move, turn) checks its axes, not the body it gives. Every number goes through the same rigid motion; no wrong case is known.
- `mesh_noted` (mesh_any.rs): a mesh whose volume is more than 0.2 % off is made finer ONCE and handed on whatever comes out; one that is more than
  10 % off is handed on at once, without a word. A STL can so be wrong while the volume that is said (from the faces) is right. Not repaired.
- A pull through a mirrored part, and a sketch on its face, have rules of their own (through.rs refuses most); not looked into further.

## Proven / open
- App: `mirror_image_tests.rs`, five tests: eight kinds of steps in three planes (copy, in place, taken off, twice, moved and turned, opened again from the
  text); steps given after the mirror; cut first against mirrored first; assembly, instance, array member, code; the guard with the old fault put back.
- All 1192 app tests; the 59 examples equal.
- Kernel: `tests/mirror_image.rs`. The sources of the kernel are not changed by this work.
- Pictures: pictures/mirror-before.png, pictures/mirror-after.png.
