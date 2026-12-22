# Add-on `kinematics`: motion, forces, springs and motors without simulation
Design of 2026-12-22, for the owner to decide on. Not built. Numbers marked (sN) were calculated by `s1`..`s8` in /home/claude/work/kin (each case by the
general solver and by a hand formula where one exists); "not checked" is said where it applies. Sources [n] are at the end.

In short: rigid parts, exact joints, no simulation in time. Forces come out of the joint equations themselves. Two modes: the motion is given and the motor's
effort is found, or the forces are given and the place of rest is found (the owner's kinetostatics). A clearance only pushes, and only when closed. What
statics cannot know is shown as a range, not as a made-up number.

## 1. The model, and its honest border
Bodies do not bend. Joints are exact. Motion is so slow that inertia does not count. Then there is ONE rule:

> A mechanism rests where its energy is lowest among all places that the joints and clearances allow.
> Energy = weight x height + energy in the springs - (force x way) - (motor torque x turn).

Everything in the add-on is one of three kinds:

| line | what it is | its force |
|---|---|---|
| equation | an exact joint; a motor whose motion is given | any size, both ways |
| gap >= 0 | clearance, end stop, slot end, resting on a face | only pushes; 0 while the gap is open |
| energy | weight, force, spring, gas strut, motor with given torque | known from the place |
- The force in a joint is the "price" of its equation: how much energy one mm less of it would save (textbooks: Lagrange multiplier). So one calculation gives
  places AND forces; no second theory is needed.
- **Two modes (owner). One switch at the top of the panel: `mode` = `motion` (default) | `balance`.**

| | `motion` (inverse task) | `balance` (direct task) |
|---|---|---|
| given | the motor's motion: from, to, steps, optional speed | the motor's torque or force: a number or a curve; or no motor |
| looked for at each step | effort of the motor, reactions | the place where all forces and moments cancel |
| answer | table and curve over the motor value | place(s) of rest, stable or not, reactions there |
| good for | door closer, lift, press, crank | latch, lid with gas strut, balanced arm |
- A motor keeps both sets of values; `mode` says which is used. In `balance` a motor may also be told to `hold` (a brake). Creo has the same pair under the
  names Force Balance (forces that hold a given configuration) [3] and Static (the configuration found from given forces) [4].
- **On the word.** In textbooks kinetostatics takes the known motion, adds the inertia forces that follow from it as outer forces, and then does statics [5];
  other authors use the word with springs and forces only [6]. Ours is the second. Because the motion is given in mode `motion`, inertia could be added later
  by formula, still without simulation; it needs one more number set from the kernel (inertia tensor).
- **What it answers:** place of every part for given motor values; range of motion; force and moment in every joint; motor effort; spring length and force;
  ratio of forces; which side of a clearance touches; where it comes to rest and whether it stays there. With a speed: time axis and power (torque x speed).

**What it refuses, with a reason, never a guess:**

| asked | answer of the program |
|---|---|
| how fast does the lid fall, does it swing | "needs time and mass inertia; this add-on has neither" |
| impact, noise, vibration | the same |
| motor speed too high for a static answer | a WARNING with a number: largest acceleration of a centre of mass from the sweep x speed^2, as % of gravity. Crank 50, rod 150: 0.75 % at 10 turns a minute, 27 % at 60 (s7). Limit = parameter, 5 % |
| bending of a shaft, stress | "bodies are rigid here" |
| friction | "calculated without friction"; a simple allowance comes later (section 10) |
- One limit is easy to forget: a rigid answer is useless where bending is as large as the clearance (long thin shaft in three bearings). The program cannot
  see this; the help text must say it.

## 2. Joints
The basic joints are nearly the same everywhere; we take the majority names (`revolute` shows as "Hinge (revolute)" in the panel).

| ours | takes away (of 6) | leaves | Creo [1] | Fusion [7] | Inventor [8] | Onshape [9] | FreeCAD [10] |
|---|---|---|---|---|---|---|---|
| `fixed` | 6 | - | Weld, Rigid | Rigid | Rigid | Fastened | Fixed |
| `revolute` | 5 | turn | Pin | Revolute | Rotational | Revolute | Revolute |
| `slider` | 5 | slide | Slider | Slider | Slider | Slider | Slider |
| `cylindrical` | 4 | turn, slide | Cylinder | Cylindrical | Cylindrical | Cylindrical | Cylindrical |
| `ball` | 3 | 3 turns | Ball | Ball | Ball | Ball | Ball |
| `planar` | 3 | 2 slides, turn | Planar | Planar | Planar | Planar | (Distance) |
| `pin_slot` | 4 | slide, turn across it | - | Pin-Slot | - | Pin slot | - |
| `point_line` | 2 | slide, 3 turns | Bearing | - | - | - | - |
| `point_plane` | 1 | all but one slide | (General) | - | - | - | (Distance) |
- SolidWorks has no joint list but mates (Concentric, Coincident ...) plus mechanical mates Hinge, Slot, Cam, Gear, Rack Pinion, Screw, Universal Joint [11].
  (FreeCAD and SolidWorks: from a source file and a dealer page; their official pages gave our reader no text.)
- Couplings tie the VALUES of two joints and take 1 freedom each: `gear` (ratio, sign), `rack` (mm per turn), `screw` (pitch, turn and slide of one
  `cylindrical`), `belt`, `linear`. Onshape does the same and calls them relations [12]. Later: `cam` and curved slot (a point on an edge chain).

**How a joint is defined.** Two picks, one on each part. The kernel already knows the exact shape:

| pick | gives | picks on both sides -> proposed joint |
|---|---|---|
| cylinder or cone face, torus | axis, radius | cylinder + cylinder -> `cylindrical`; + a pair of touching faces -> `revolute` |
| circle edge | centre, axis, radius | circle + circle -> `revolute` |
| sphere face | centre, radius | sphere + sphere -> `ball` |
| plane face | plane | plane + plane -> `planar`; + parallel edge -> `slider` |
| straight edge, vertex, zero point | line, point | vertex + plane -> `point_plane` |

The proposal is only a default; the kind stays a parameter (Inventor's "Automatic" does this too [8]).
- One end of the joint is kept as: row or instance + id of the ELEMENT (hole, boss) when there is one, else of the face or edge. Never a copied axis. After
  each change of a part the axis is read anew from the kernel, in true coordinates. A hole of two half faces is one cylinder (owner's rule for tori).
- Element gone: the joint is shown broken, keeps its last value, and is left out; the program says so. It does not take a neighbour by itself.
- Zero of a joint value: the place of the two parts when the joint was made. `limits from .. to ..`: end stops, each a gap >= 0 with its own force.
- The part that stands still: `kinematics.ground`; default the first part of the assembly.

**Today's `fix` and `join` (read in project.rs, `hold_ties`).** Both only PLACE rows, after every rebuild:
- `fix`: the row (a bolt) goes with its origin onto a mark, Z along the normal, and follows. In effect a rigid tie. For the add-on: always `fixed` to its
  host, nothing to enter again.
- `join`: the part is SHIFTED so that its mark lies on the axis through a mark of the other part; never turned; along the axis it stays; a second pair is only
  checked. One way, no loops, 4 rounds, names not ids.
- So neither is a joint: a `join` cannot turn a part and would pull a moving part back. Rule: the place of a row has ONE owner. If a kinematic joint exists
  between two parts, their `join` is only checked, not applied. Without one, `join` counts as `fixed` (question 8). No third way to place parts is added.

## 3. Counting freedom
Count by formula (Gruebler, Kutzbach): 6 x moving bodies - rows of all joints. True number: write the equations of all joints as a matrix J (one row per
blocked direction, 6 columns per body: how fast the miss grows when the body moves) and take its rank. free = 6n - rank; redundant = rows - rank. (s1, s6)

| example | rows | count | rank | really free | redundant |
|---|---|---|---|---|---|
| four-bar, 4 revolutes | 20 | -2 | 17 | 1 | 3 |
| slider-crank, 3 revolute + slider | 20 | -2 | 17 | 1 | 3 |
| the same, crank pin `ball`, guide `cylindrical` | 17 | 1 | 17 | 1 | 0 |
| the same, PISTON pin `ball`, guide `cylindrical` | 17 | 1 | 16 | 2 | 1 |
| scissor lift, 7 joints, 5 bodies | 35 | -5 | 29 | 1 | 6 |
| door on two revolutes | 10 | -4 | 5 | 1 | 5 |
| door: `ball` below, `point_line` above | 5 | 1 | 5 | 1 | 0 |
| table on four `point_plane` legs | 4 | 2 | 3 | 3 | 1 |
- Row four is why the formula is never shown alone: it says 1, and is wrong twice.
- **Algorithm.** (1) Melt parts tied by `fixed`/`fix` into one body. (2) Split into islands and closed loops; a joint in no loop is never redundant. (3) Per
  loop block: rows of J, turning columns divided by the size L of the block so that mm and angle compare. (4) SVD (or QR with pivoting); a direction counts
  when its singular value is over 1e-9 of the largest. In the examples of s1 the kept ones were over 4e-2, the dropped ones under 1e-15: a clear cut. Values
  between 1e-9 and 1e-4 are reported as "nearly". (5) Left-over columns = free motions, left-over rows = redundant directions.

**What the user reads.** Not a number but sentences:
- Per joint, tested by leaving it out: "upper hinge: all 5 directions are already held by the lower one". With two ways out: "say that neither hinge carries
  tilting" (`tilt free`), "or give them clearance".
- Per free motion, as a turn about a line or a slide: "Door can still turn about the line through (0,0,0) along Y". Button "Show": the part swings a few
  degrees to and fro along it, the line is drawn.
- With several freedoms the program names joint values ("free: hinge 3, slide 5"), not mixtures.

**Two traps, both checked (s1).**
- Free to first order, yet stuck: two bars in one straight line between walls have rank 11 of 12, "1 free", but cannot move. Test: make a small step and bring
  the parts back onto the joints; at most 0.1 % of the step is left there, over 99.9 % in a real four-bar. Known limit of the rank method [13].
- Dead place: a flat parallelogram has 2 freedoms, at 0.3 rad only 1. The program says "special place: two ways to go on".
- **Drawn a little wrong.** Two revolute hinges whose axes miss each other by 0.01 mm do not close; the best fit leaves 0.0025 mm in each and 3.6e-6 rad (s7).
  To be expected in read STEP files (not checked). Parameter `misfit allowed`, default 0.01 mm: closed by best fit, the miss is SHOWN per joint; above it refused, with the joint
  named.

## 4. Forces in the joints
For every body: applied forces + joint forces = 0, and the same for moments. In matrix form J^T x reactions = -loads: the same J as in section 3. Mode
`motion` adds one row per motor; its multiplier is the effort. Slider-crank 50/150, 1000 N on the piston (s2): 60 degrees -> 50 839 N mm on the crank, 1044.5
N in the rod, 301.5 N sideways on the guide; at 0 and 180 degrees exactly 0. The hand formulas (F dx/d(angle), F/cos b, F tan b) give the same digits.

**A load is defined by:**

| load | needs | parameters (default first) |
|---|---|---|
| force on a face | N | point: centre of the area, centre of the hole, picked; direction: against the normal, an axis, x y z; when the part turns: keeps its direction in space, turns with the part |
| pressure on a face | N/mm2 | always turns with the part; total = pressure x sum of the normals, exact also for curved faces |
| moment on a part | N mm | axis of a face or x y z |
| weight | - | on; 9.81 m/s2 along -Y; mass from volume x density, or typed in |
- A part without a material, or whose volume the kernel refuses: "mass of Cover unknown", nothing is assumed 0. Loads that turn with the part have in general
  no energy; then the balance of forces is solved directly, and "stable" means only "it pushes back when moved a little".
- **More supports than statics can separate.** With redundant rows the reactions have many correct answers. A single reaction is certain exactly when its row
  is zero in every redundant pattern (other tests on the same matrix: [14][18]). Two revolutes on a door: NO single reaction is certain. With `tilt free` in
  both: the sideways forces are certain (300 N door, centre 400 out, hinges 1400 apart: +-85.71 N); only the sum of the weight is (300 N), not its share.
- What others do: SolidWorks Motion, Ansys and Altair drop surplus rows [15][16][17]; a door then shows its force in one hinge only [17]. Creo says the motion
  is right and the reactions are not [2]. Specialists call such picks pure mathematics without physics [18]. Options:

| `undetermined` | what the user sees | judgement |
|---|---|---|
| **`range`** (default) | certain reactions as numbers; the rest as a group: its sum, and for pushing supports the smallest and largest possible share | says all that is known, invents nothing |
| `equal stiffness` | one number each; note "if all supports give equally" | good estimate; an assumption |
| `stiffness` | N/mm (and N mm/rad) per joint | best, if the user knows them |
| `refuse` | only the certain ones, and the list of the rest | strict |
- **"Smallest numbers that fit" (minimum norm) must not be offered as such.** It adds N and N mm, so it depends on the unit. The same door, two revolutes:
  85.71 N with moments in N mm, 84.00 N in units of 100 mm, 28.19 N in metres (s2).
- **The range is not academic.** Table with legs at +-500, +-300 and 100 N at (200, 100): even springs give 43.3, 23.3, 6.7, 26.7; possible are 36.7..66.7,
  0..30, 0..30, 3.3..33.3. One leg 0.1 mm short, and the table stands on three: 36.7, 30, 0, 33.3. Hambly's known stool (600 N, four legs) gives 0..300 N per
  leg, and 300 N, not 150, is the known figure to design for [19]: our upper bound. Each bound is what some tiny size error really does. Joints that also pull
  have no bounds (two hinges may press against each other with any force): then only the sum is given. A load outside the legs: "tips; legs 1 and 4 stay, 2
  and 3 lift" (s2).

## 5. "A clearance does not transmit forces"
Meaning: a joint with clearance is a gap. Three lines hold at once: gap >= 0, force >= 0, gap x force = 0. Inside the clearance it carries nothing; touching,
it pushes and never pulls. Together with section 1 this needs nothing new: lowest energy WITH gaps (in contact mechanics: a complementarity problem [20]).

| joint with clearance | gap | remark |
|---|---|---|
| pin in a round hole | c - (shift of the axis), c = R - r | one gap, not a list of sides: the pin moves by c exactly along its force |
| slot, end stop | way to each end | 2 sides |
| resting on a face | distance | 1 side |
| bearing with length b | pin in hole at both ends of b | carries a tilting moment only when tilted by 2c/b |
- **By formulas? Yes, for small clearances in three steps:** (1) the clearance hardly changes the lever arms, so take the forces from balance; (2) shift each
  loaded joint by its clearance along its force (literature: clearance as a massless link along the force [21]); (3) check that the open gaps are open; repeat
  with the new arms. Trying all touching states is exact but grows as 3^n: 81 for 4 joints, 59 049 for 10, 3.5 billion for 20. So: try all up to 6 gaps (as a
  test of the solver), beyond that an active-set method (start with some touching, drop one that pulls, add one that would overlap, repeat). For small motions
  under fixed loads the problem is convex: any lowest place found is THE lowest.
- **Example 1, lever on a pin** (s3; hole 0.1 larger in radius, 100 N down 200 to the right, a stop above the lever 100 to the left). Pin 300 N, touching on
  top, lever 0.1 lower; stop 200 N; turned by -0.001 rad; the load point sinks 0.3 mm. The large-motion equations give 299.98 N, 199.98 N, 0.29999 mm. Load
  UPWARD: "held by nothing: it turns about the pin" (the stop only pushes down).

**Example 2, shaft in two bearings** 200 apart, clearance 0.02 in radius, 1000 N (s3):

| load at | bearing 1 (x 0) | bearing 2 (x 200) | shaft |
|---|---|---|---|
| x = 50 | 750 N, lower side | 250 N, lower side | 0.02 down, level |
| x = 300 (overhung) | 500 N, UPPER side | 1500 N, lower side | -0.0002 rad; 0.04 down at the load |
| x = 300, bearings 20 long | 409.1 N, upper side at x -10 | 1409.1 N, lower side at x 210 | 0.0364 down |
- **Clearance makes forces certain again.** Door with 0.1 clearance: 85.71 N in each hinge, all 300 N on the lower one because it touches first (0.2 to spare
  in the upper), free edge 0.114 mm down. Three bearings with 0.02, 0.03, 0.02: the middle one is free, 875 and 125 N; with 0.02, 0.01, 0.02: 750 and 250 N,
  the last one free. Exactly equal clearances bring the range back: 750..875, 0..250, 0..125 N. Physics knows this from rigid grains without friction: once it
  is known what touches, the forces are certain ("isostatic" [22]); that it holds for machine parts of unequal size is my reasoning, checked on these examples
  only. When a range hangs on a few hundredths, the program says so: "decided by a size difference of 0.01 mm".
- **No solution = something falls.** Either pushing forces that balance the load exist, or there is a motion that no contact stops and the load drives
  (theorem of Farkas; textbook, no web source kept). The program finds one or the other and SHOWS the motion: "Cover is held by nothing: it slides along -Y".
  **More than one place:** a part the load does not press anywhere (its place inside the clearance is open): "free, carries nothing", drawn in the middle.
- **What the user sees, per joint:** "touches at the lower side, carries 750 N" (a small arrow on the touching side) or "free, 0.03 mm, carries nothing". In
  mode `motion` also, for example, "changes side at 43 degrees": the place where a machine knocks. Clearances
  are drawn enlarged on request, never silently. Clearance comes from the radii of the two faces; hole = pin means an exact joint.

## 6. Springs, struts, motors
| | between | force |
|---|---|---|
| spring | two points, or along a joint value (also torsion) | rate x (length - free length) + preload, or a table of value and force; options `pulls only`, `pushes only` |
| gas strut | two points | F1 x (1 + (K - 1) s/S): F1 at full length, K = F2/F1, s = how far pushed in, S = stroke; both ends are stops |
| motor | a joint value | `motion`: from, to, steps, speed. `balance`: torque number or curve, or `hold` |
- **Gas strut = a nearly constant force.** The gas law gives F1 / (1 - (1 - 1/K) s/S); with K = 1.2 it differs from the straight line by less than 1 % (s6),
  so the straight line is enough. One maker lists a rise of 12 to 67 % over the stroke, 3.4 % more force per 10 degrees, rubbing 10 to 50 N by size [23];
  another says 3.3 % [24]. So K, temperature and rubbing are parameters.

**Mode `balance`: search.** Free motions left after joints and motors:
- 0: nothing can move; only forces are calculated.
- 1: walk through the whole range of the joint value and note every place where the sum of moments changes sign. Finds all places wider apart than the step.
- 2 or more: go downhill in energy from the place on the screen, staying on joints and gaps. The answer is "where it goes from here". `look for others N`
  starts from N further places; the program says "3 found", not "3 exist".
- **Stable?** With one freedom: moments that push back on both sides. In general: all eigenvalues of the curvature of the energy along the free motions are
  positive. One negative: "a balance on a knife edge; it leaves it at the slightest push". All zero: "rests anywhere" (a balanced arm: spring of free length 0
  with rate x a x b = weight x arm, s4). Up to six places, one or two of them stable, are normal even in a small mechanism [6]. Creo's help does not say what
  it does with several [4].
- **No place of rest:** the sum never changes sign: "the motor is stronger than the load everywhere; it turns on" or "runs to the stop at 73 degrees".

**Worked cases** (s4, s6; forces of door closer, latch and pantograph by the general solver and by hand; the lid by the solver only):

*Door closer, mode `motion`.* Spring 0.5 N/mm, free 200 long, from a frame point 100 from the hinge to a door point 300 out:

| door angle | 0 | 30 | 60 | 75 | 90 |
|---|---|---|---|---|---|
| torque to hold, N mm | 656 | 3171 | 5513 | 5963 | 5785 |
| hand at 800, N | 0.82 | 3.96 | 6.89 | 7.45 | 7.23 |
| hinge, N | 9.6 | 32.3 | 58.1 | 70.0 | 80.3 |
- Largest 5979 at 78 degrees. Check: the area under the curve, 6352.55 N mm, is the energy put into the spring. Mode `balance`: no motor, the sum never changes
  sign, so the door runs onto its stop and presses it with 0.82 N at 800.
- *Pantograph (one scissor stage), mode `motion`.* Bars 400, 500 N on top, screw at the foot: 5715 N at a bar angle of 5 degrees, 2836 at 10, 866 at 30, 500
  at 45, 289 at 60 = W / tan(angle) [25]; the middle pin carries the same. The curve shows at once why it cannot start flat. With a 20 N/mm spring instead of
  the screw, mode `balance`: rests at 44.5 degrees (stable) and 10.6 (not stable: below it the platform drops).
- *Latch, mode `balance`.* Lever 30, spring 2 N/mm, free 40, to a point 50 from the pivot, stop at 40 degrees. Closed: pressed on the stop with 395 N mm (13.2
  N); opens above 684 N mm, springs over at 0, rests open at -53.1. Without the stop: 4 places of rest, 2 stable; with a motor of 700 N mm one stable place is
  left, with 2000 none.
- *Gas strut on a lid, mode `balance`.* Lid 100 N, centre at 400; strut 160 N, K 1.2, 250 to 440 long. Shut it stays shut (2 N at the handle lift it); balance
  at 65.8 degrees, not stable: below it falls shut, above it opens to the end of the strut at 73.1. **But 10 N of rubbing in the strut (both ways) let the lid
  stay anywhere from 0 to 68.9 degrees.** Without rubbing the answer is right as a formula and wrong for the hand on the lid. So the strut gets `rub <N>` from
  the start, and the answer is a zone, not a point.

## 7. What is needed, what exists
| need | state (looked up in the code) |
|---|---|
| exact plane, cylinder, cone, sphere, torus of a face | exists (`Surface` in the kernel) |
| volume, exact or refused; density of materials | exists (`volume_checked`; `density` in the material list) |
| centre of mass | MISSING: same surface integrals as the volume, one power higher. No inertia tensor needed |
| centre of area and sum of normals of a face | MISSING as public functions |
| ids of elements and faces that survive changes | decided; I did not check how far built. The first condition for this add-on |
| part as instance / assembly as instance | exists / decided, not built |
| solver | the sketch solver works by the same plan (islands, smallest step, small parts when the jump is too big); same method, new code for space, no shared code |
| add-on that sets places after a rebuild | MISSING: one general hook after `hold_ties`. The core must not know the word kinematics |
| moving picture | exists for sheets: the card keeps the mesh and gets one frame per rigid piece (`Moving`, at most 255). A moving part is the simplest case: a bone without a bend |
- **Sub-assemblies.** SolidWorks makes them rigid unless told otherwise [26], Inventor lets each instance be Flexible with its own position [27], in Onshape
  they always move (users in its forum [28]). Recommendation: parameter `inside` = `rigid` (default) | `moves`, per instance. Joints belong to the definition
  of the assembly and are shared; an instance with `moves` stores only its own joint values. Two cylinders of one kind, one out, one in, stay ONE item in the
  parts table. Hence the hash of an assembly must be taken at its home place (all joint values 0), or a moved instance would no longer be an exact copy.
- **Coordinates.** Joint ends and places in true coordinates; typed directions and points, and all shown forces, in the working coordinates of the assembly.
  Conversion in the one place where all commands do it; `orient` later changes no joint.
- **How a place is stored.** As joint values, never as matrices: `kinematics.pose joint 1 at 50 seen 2:27.0 3:99.0`. `at` = given values, `seen` = the other
  joints, rounded. `seen` is needed: the same crank angle fits two ways of assembly. Checked (s8): from values rounded to 0.1 degree the replay returns to the
  same way and the same place to 1e-15 rad. Dragging gives ONE line, at release.
- **Add-on off:** panels, arrows, tables and buttons are gone, but a project replays its lines, so the parts stand where they stood.
- **Motion** is picture only: poses calculated once along the sweep, then played (`kinematics.play_seconds`, default 3); no log lines, no change of the model.

## 8. Commands and panels
An `<id>` is row and element as the id work will write them (here `7:12`). Left-out values are filled in and named in the answer, as always.

    kinematics.ground  row <row>
    kinematics.joint   kind revolute a <id> b <id> [limits <from> <to>] [clearance faces|none|<mm>] [tilt held|free]
    kinematics.couple  kind gear a <joint> b <joint> ratio <n>
    kinematics.force   on <id> size <N> [direction <..>] [point <..>] [turns_with space|part]
    kinematics.pressure on <id> size <N/mm2>        kinematics.moment on <row> size <N mm> axis <..>
    kinematics.weight  on|off [direction 0 -1 0]    kinematics.mass row <row> kg <n>
    kinematics.spring  a <id> b <id> rate <N/mm> free <mm> [preload <N>]    or: joint <joint> rate .. free ..
    kinematics.strut   a <id> b <id> force <N> rise <K> stroke <mm> length <mm> [rub <N>]
    kinematics.motor   joint <joint> [from .. to .. steps .. speed ..] [torque <N mm>|curve <table>|hold]
    kinematics.pose    joint <joint> at <value>     (also what dragging writes)
    kinematics.solve   [mode motion|balance] [undetermined range|equal|stiffness|refuse]
    kinematics.freedom                              the sentences of section 3
    kinematics.play    kinematics.table [export <file>]

Joints, loads, springs and motors are rows in the tree of their assembly, with ids, `hide` and `delete` like all rows.

| panel | parameters (default first); * = hidden at first |
|---|---|
| joint | kind (proposed), ends, zero*, limits (none), clearance (from the faces), tilt (held; `free` is offered when a second hinge has the same axis), stiffness* |
| solve | mode (motion), undetermined (range), clearance counts (yes, no: all exact), loose motions (settle to rest, refuse), misfit allowed 0.01 mm*, warn above 5 % of gravity*, look for others 0* |
| view | arrows (forces, moments, off), arrow length (largest = 1/5 of the picture, by value), clearance drawn x 1, 10, 100 |
- **Result:** one table: joint | side | force x y z, size | moment x y z, size | certain / range / group; spring: length, force; motor: effort, power. In mode
  `motion` one line per step, the largest value of each column marked, and a curve of any column over the motor value; a click on the curve puts the model
  there. Arrows stand on the touching side; a group with a range gets one hollow arrow with the sum.
- **Stored:** joints, loads, springs, motors, the pose, the chosen parameters. **Never stored:** forces, tables, curves. They are recalculated; after any
  change the old ones turn grey ("before the last change") until then. `export` writes a CSV for keeping.

## 9. Numbers
- Units mm, N, N mm, degrees outside. Inside, turns are multiplied by the block size L and moments divided by it.
- Place: done when no point misses by more than 1e-9 mm; largest single step 0.3 L; if a jump is too large it is cut into parts. At a dead place the accuracy
  falls to about its square root (1e-4 mm seen at 1e-10, s1); the program then says "less exact here".
- Range of motion: step along, halve the step when the loop cannot close. Four-bar 80/60/50/100: stops at 74.4101 degrees, formula 74.4101 (s1).
- **Special (dead) place:** the rank falls, or a motor cannot move the rest from there. Driving the piston: 25 000 N mm on the crank need 500 N at 90 degrees,
  2167 at 10, 21 488 at 1, without limit at 0 (s2). Answer: "dead place: no force on the piston can turn the crank here", never a huge number.
- Cost, measured in Python (s5; Rust not measured), bodies in many loops: full SVD 1.7 ms for 10 bodies, 141 ms for 100, 3.8 s for 300; one step with a sparse
  matrix 1.5 ms for 100, 15 ms for 1000. So: rank only per loop block, steps sparse. A sweep of 100 steps with 1000 separately moving bodies would take some
  seconds (estimate, not measured), over the owner's limit of one second; a real assembly of 1000 parts melts into a few dozen moving bodies.

## 10. Build order
| stage | built | the user sees |
|---|---|---|
| 0 | ids of faces and elements, centre of mass, hook for places | nothing |
| 1 | ground, seven basic joints, limits, freedom sentences, dragging, pose, play | the door swings, the crank turns; "what can still move" |
| 2 | mode `motion`: loads, weight, springs, struts, sweep, table, curve, arrows, `range` | torque curve of door closer and scissor lift |
| 3 | mode `balance`: places of rest, stability, stops that push, `rub` of struts | latch, lid with gas strut |
| 4 | clearance from the faces, touching sides, "held by nothing", knock places | example 1 and 2 on real parts |
| 5 | gear, rack, screw, belt; sub-assemblies with own motion | a gearbox, two cylinders at different stroke |
| 6 | stiffness of supports, friction as a zone between two efforts, cam and curved slot, stop at a clash | |
- Stage 1 is useful alone. In stages 2 and 3 a joint whose faces have clearance is taken as exact, and the answer says so. Stages 3 and 4 use the same solver
  for "only pushes", so they can change places.
- **Left out for good:** simulation in time, impact, vibration, bending bodies and stress, stick-slip, contacts found by the program between any two parts.
  Whoever needs these exports STEP to a simulation program.

## 11. Questions to the owner (recommended answer first)
1. Supports that statics cannot separate: show the possible **range** and the sum? Or one number under the assumption "all give equally"?
2. Clearance: **always taken from the two faces** once stage 4 is there? Or only when switched on per joint?
3. Two hinges on one axis: **the program offers `tilt free`, the user clicks**? Or it does so by itself and says it?
4. Rubbing: **only as one number in gas struts at first**, all else "without friction"? Or in every joint from the start?
5. Sub-assembly: **rigid, `moves` per instance**? Or always moving, as in Onshape?
6. Motor with a speed: **only a warning when inertia matters**? Or add the inertia forces later (still formulas, more work in the kernel)?
7. Name: **commands `kinematics.*`, tab "Kinematics", the word kinetostatics only in the help**? Or `kinetostatics.*`?
8. An old `join` without a kinematic joint: **the parts move together**? Or it does not hold and the program asks for a joint?

## Sources
[1] Creo sets: support.ptc.com/help/creo/creo_plus/usascii/assembly/asm/About_Predefined_Constraint_Sets.html | [2] Creo redundancies: .../creo_plus/usascii/simulate/mech_des/dof_redundancies.html
[3] Creo Force Balance: .../creo_plus/usascii/simulate/mech_des/force_bal_anal_top.html | [4] Creo Static: .../creo_pma/r7.0/usascii/simulate/mech_des/analysis/static_anal_top.html
[5] METU, Mechanisms ch. 6 (inertia included): ocw.metu.edu.tr/pluginfile.php/6466/mod_resource/content/6/ch6/6-5.htm | [6] Tensegrity mechanism, kinetostatics with springs only, up to 6 solutions: arxiv.org/pdf/1705.08135
[7] Fusion: help.autodesk.com/cloudhelp/ENU/Fusion-Assemble/files/GUID-8818AE31-958A-4A59-989B-9875A174C67A.htm | [8] Inventor: help.autodesk.com/cloudhelp/2025/ENU/Inventor-Help/files/GUID-6AA68E8F-7C97-4806-8483-3941DE915E70.htm
[9] Onshape: cad.onshape.com/help/Content/mate.htm | [10] FreeCAD: CommandCreateJoint.py (copy: huggingface.co/AbdulElahGwaith/FreeCAD) | [11] goengineer.com/en-us/blog/introduction-to-solidworks-mates | [12] cad.onshape.com/help/Content/relations.htm
[13] Mobility and its limits: academicweb.nd.edu/~cwample1/Preprints/NewMobilityFormula.pdf | [14] Wojtyra 2005, Multibody Syst. Dyn. 14: link.springer.com/article/10.1007/s11044-005-5967-0 (abstract; QR test in [18])
[15] SolidWorks Motion (dealer page): javelin-tech.com/blog/?p=64909 | [16] Ansys: ansyshelp.ansys.com/public/views/secured/corp/v252/en/motion_pre/ch05s01s10.html | [17] Altair: help.altair.com/inspire/en_us/topics/inspire/motion/redundant_constraints_r.htm
[18] Wojtyra, Fraczek 2013: link.springer.com/article/10.1007/s11044-013-9352-0 | [19] Hambly's paradox: mub.eps.manchester.ac.uk/structural-concepts/wp-content/uploads/sites/86/2021/10/Design-Calculations-Real-Behaviour-Hamblys-Paradox.pdf
[20] Baraff 1994 (contact forces with accelerations, same form): cs277.stanford.edu/resources/papers/Baraff1994.pdf | [21] Venanzi, thesis Bologna (planar; space needs more): amsdottorato.unibo.it/id/eprint/5152/1/venanzi_stefano_tesi.pdf
[22] Roux 2000 (abstract; grains, not machines): arxiv.org/abs/cond-mat/0001246 | [23] ACE gas springs: cdn.shopify.com/s/files/1/1148/4670/files/Ace_-_Gas_Spring.pdf (rubbing listed there for pushing in only) | [24] Bansbach: globalspec.com/BansbachEasylift/ref/GasSpring_ForceDiagram.pdf
[25] Scissor lift, screw jack case: arxiv.org/pdf/1611.10182 | [26] UPenn course page: medesign.seas.upenn.edu/index.php/Software/SolidWorksAssembliesSub | [27] Inventor: help.autodesk.com/cloudhelp/2023/ENU/Inventor-Help/files/GUID-12FB3D4E-C321-42C3-9CB0-71853B0798AB.htm
[28] forum.onshape.com/discussion/22027/dealing-with-subassemblies-in-an-assembly. Pages were read through a summarising reader, not word by word. No source found: what Creo does with several places of rest; how SolidWorks words this in its own help (pages came back empty).
