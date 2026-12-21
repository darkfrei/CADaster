# Identity of faces, edges, vertices: what others do (research, 2026-12-21)

Asked by the owner: "You work as if this were the first CAD in the world. Hundreds were made:
use the experience of others." Compared with: docs/spec-part-file.md section 3 and
docs/surfaces.md. Nothing here is built.

How to read the marks:
- [C] = CONFIRMED BY SOURCE: I opened the source and read it there (link given).
- [R] = RECOLLECTION: from memory, not found in a source I could open. Treat as a lead to test.
- [C-2] = confirmed, but the source is secondary (a tutorial, a forum post by staff or users,
  a mirror), not the vendor manual.

Words used (short): "tag" = a number a kernel gives to an object while the program runs;
"persistent id" = a name that is meant to survive saving and editing; "history" = the
kernel's own report "this old face became these new faces"; "seam" = the line where a
closed surface (a full cylinder) is cut open to become a flat patch; "coedge / edge use" =
an edge as seen from one face, with a direction.

What I could NOT open (so many vendor claims stay [R]): the Parasolid and ACIS reference
manuals (not public), SolidWorks help pages (empty without JavaScript), CATIA/CGM manuals,
dev.opencascade.org pages (reached only through the mirror occt3d.com or the 7.8 doc page),
HOOPS Exchange persistent-id page (host blocked), Siemens/Ansys direct-modelling internals
(not published).

---------------------------------------------------------------------------------------------

## 1. How kernels and CAD systems give identity that survives edits

### 1.1 The one idea they all share

Every system answers the same question: "after this operation, which new things came from
which old thing?" Three answers are possible and ALL of them are lists:

| Answer | OCCT word | Meaning |
|---|---|---|
| Modified | Modified(S) | the old thing lives on, changed (moved, re-parametrised, cut smaller). May be several results. |
| Generated | Generated(S) | a new thing born from a thing of lower rank (a face from an edge by sweeping). |
| Removed | IsDeleted / IsRemoved | gone. |

Source [C]: OCCT class description of BRepTools_History: relations "Generated", "Modified",
"Removed"; kept only for vertex, edge, face, solid; "a removed shape cannot also be
modified"; Merge() chains two histories (if T is generated from S and Q is generated or
modified from T, then Q is generated from S).
https://dev.opencascade.org/doc/occt-7.8.0/refman/html/classBRepTools__History.html
The operations' base class has the same three questions, "deferred methods to trace the
history of sub-shapes" [C]:
https://raw.githubusercontent.com/Open-Cascade-SAS/OCCT/master/src/ModelingAlgorithms/TKTopAlgo/BRepBuilderAPI/BRepBuilderAPI_MakeShape.hxx

The id is NOT the clever part. The clever part is that EVERY operation must report this
table. Names, tags, tokens are all built on top of it.

### 1.2 Kernel by kernel

**Parasolid** (Siemens; inside NX, SolidWorks, Solid Edge, Onshape, many more).
- Two numbers per entity. "Tag": integer, unique inside one session, does not survive
  save and load. "Identifier": obtained from the tag with PK_ENTITY_ask_identifier, survives
  the file. [C-2] https://docest.com/doc/357106/understanding-parasolid (tutorial copy).
  The function list agrees: PK_ENTITY_ask_identifier "returns the identifier of an entity
  within a part"; PK_PART_find_entity_by_ident searches a part for an entity with an
  identifier; PK_PART_rectify_identifiers "ensures that a part has no duplicate or invalid
  identifiers" [C] http://www.q-solid.com/Parasolid_Docs/pk_index_long.html (old V13 index).
  Lesson: identifiers are PER PART, kernel-given, and the kernel needs a repair call because
  duplicates and invalid ones do happen.
- Tracking data: boolean, extrude, loft calls can return "tracking information"
  (PK_TOPOL_track_r_t, PK_BODY_tracked_loft_r_t) and a rollback (PK_PMARK_goto) reports
  "entities created / modified / deleted by roll operation" [C] (names only, the slides do
  not explain the content) https://ocw.snu.ac.kr/sites/default/files/NOTE/4850.pdf .
  What the tracking record contains exactly: [R] (per new entity: which old entities it came
  from, so the host application can re-point its references; the host does the pointing).
- Attributes with behaviour: a fixed set of attribute classes, each defines what happens at
  merge, split, move, copy; since v10 callbacks can override a specific event [C-2]
  https://docest.com/doc/357106/understanding-parasolid . ACIS in contrast lets the
  application define its own attribute classes [C-2, same source].
- What survives a boolean: what the attribute class says (for example "keep on both pieces
  at split"), plus what the host does with tracking data. The kernel itself does not promise
  "face 17 stays 17" [R].
- Parasolid is also the kernel where the vendor itself admits the limit: a Onshape
  moderator, about an odd extra seam edge, says the edge "is caused by the Parasolid kernel";
  by default they remove edges between tangent surfaces "but that is a kernel parameter we
  have little control over" [C-2]
  https://forum.onshape.com/discussion/16768/bent-torus-sometimes-has-seam-depending-on-dimensions-mysterious

**ACIS** (Spatial; used by many, also CGM is a different kernel, see below).
- ENTITY is the root class; ATTRIB objects hang on entities; attributes have virtual
  methods called at split, merge, copy, lose (delete), transform; history streams record
  changes for roll back. All of this is [R]: I could not open the Spatial reference
  (doc.spatial.com gave only a navigation page). The same design in another kernel IS
  readable and is [C]: C3D Toolkit MbAttribute: per event (split, merge, copy, transform) an
  action is set: free the attribute, keep it, copy it to each split result, or ask the
  virtual method (OnSplitOwner, OnMergeOwner); merge has "KeepAll" and "KeepRep" (transfer
  with or without replacing) https://c3dlabs.com/doc/class_mb_attribute.html . The class
  doc calls attributes "geometric kernel agents for transferring data from one application
  to another".
- Practice around ACIS: "By default, attribute data is not stored with geometry" (Cubit
  manual, attributes are written to the ACIS file only if enabled) [C]
  https://www.sandia.gov/files/cubit/15.8/help_manual/WebHelp/geometry/attributes/persistent_attributes/attribute_behavior.htm
- Spatial sells "persistent naming translation" (3D InterOp): names that the original CAD
  puts on faces/edges "exist unchanged as long as the face or edge remains in the model,
  even if it gets modified"; the receiving application searches the model for those names
  and works "as long as the model hasn't changed so much that the faces have disappeared"
  [C] https://blog.spatial.com/persistent-naming-translation . Notice: names are carried
  along, never re-derived by the receiver.

**OpenCascade (OCCT).**
- TopoDS shapes have NO persistent id. A face is a handle to shared data plus a location and
  orientation; two "equal" faces compare by pointer. [R] (well known; the Modeling Data guide
  chapter I could read only partly).
- OCAF / TNaming: a NamedShape stores pairs old/new with an evolution: PRIMITIVE (new, no
  history), GENERATED, MODIFY, DELETE, SELECTED. "Topological naming keeps a reference to a
  selected sub-shape, even after the model changes"; it needs (1) the modelling algorithm's
  history, (2) registering it in the framework, (3) selection and recompute, and "the work of
  the three components should be synchronized" [C]
  https://occt3d.com/dev/doc/overview/html/occt_user_guides__ocaf.html (mirror of the OCAF
  guide). Stated limits there: history must report only faces, edges, vertices; degenerate
  entities are filtered out EXCEPT "seam edges on conical, cylindrical, or spherical
  surfaces", which must be tracked; if the naming structure is no longer valid, Solve fails
  [C, same page].
- TDF_Label tags: integer keys in a tree; "The integer value of a tag is simply a key" [C,
  same page]. This is the nearest thing to the owner's "a counter, no meaning in the number".
- In practice: a user trying TNaming reports Solve failing when only the box height changed
  because the unchanged face was not tracked; the docs are "rather sparse and spartan" [C-2]
  https://occt3d.com/dev/content/how-do-i-use-tnaming-face-moves/index.html
- Modelling algorithms: Generated / Modified / IsDeleted on every BRepBuilderAPI_MakeShape
  (above) and on the boolean (General Fuse) "History support"
  https://occt3d.com/dev/doc/overview/html/specification__boolean_operations.html [C for the
  statement that history exists; the page excerpt I could read gives no precise rule for
  coinciding faces, so the exact result for same-domain faces is [R]].
- What FreeCAD found with it: OCCT history is good enough to build names on, not good enough
  alone (1.3 below).

**CGM / CATIA (Dassault).** Topological naming exists inside CATIA and is part of its
Associative system ("Dassault Topological Naming" named next to PTC "Associative Topology
Bus" and NX "Associative Update" as vendor mechanisms that "work well within each vendor's
own ecosystem") [C] CAx-IF recommended practice, 4.x
https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_pracs_PID_v1.7.pdf . How it
works inside: [R], not public.

**SolidWorks.**
- "Tracking IDs" (temporary): given to faces, edges, vertices to follow them across
  modelling operations; "if a face is split or merged, the split pieces inherit the parent's
  ID"; lifetime "temp until rebuild", about 2 bytes [C-2]
  https://jiaqiwang969.github.io/solidworks-GPT/docs/codestack/solidworks-api/document/tracking-objects
  (a mirror of the CodeStack article; the official help page was empty for my fetch).
- "Persistent reference IDs": for any selectable object, resolved back with
  GetObjectByPersistReference3; about 250 bytes each, "not ideal" for thousands [C-2, same].
  When it fails: not stated there. Official doc names: IModelDocExtension.GetPersistReference3
  (search result listing only) [R for the semantics].

**Onshape (Parasolid inside; FeatureScript is the public face).**
- Staff: ids the API shows are "transient": "as soon as something changes, the handles might
  also change" [C-2] https://forum.onshape.com/discussion/28627/please-explain-externally-disambiguated-transient-robust-tracked-unstable-ids-etc
  and the VP of architecture (Ilya Baran): transient ids "even sometimes" change for purely
  geometric edits [C-2] https://forum.onshape.com/discussion/5104/unique-ids-for-topological-entities
- Identity there "means the same piece of topology even if it is modified by several
  features. ... a single lineage. If a face is split, its identity disappears" and you must
  call startTracking to follow the pieces [C-2]
  https://forum.onshape.com/discussion/16911/how-does-the-identity-tracking-rebustness-system-work
- Operation ids: a downstream reference to "a.*3" is meant to include topology made by
  operations "a.*1", "a.*2" but not "a.b" (the id is a path; the unstable part is
  disambiguated externally) [C-2, same thread]. makeRobustQuery pins a query to the entities
  it matched when built [C-2, community summary in the first thread]. Chaining opSplit
  results into the next opSplit "does not" work yet (staff admission) [C-2, first thread].
- Onshape's reference is a QUERY (a question answered from the current model), not an id:
  "faces created by feature X", "faces adjacent to ...". This is the same shape as the
  owner's "a QUESTION with a list as its answer".

**Autodesk Fusion / Inventor.**
- Fusion: BRepFace.entityToken "can be saved and used at a later time with
  Design.findEntityByToken to get back the same face"; the token STRING "can be different
  over time" and two strings may resolve to one entity, so compare entities not strings [C]
  https://help.autodesk.com/cloudhelp/ENU/Fusion-360-API/files/BRepFace_entityToken.htm
  Tokens exist for body, shell, lump, face, loop, edge, coedge, vertex [C, API list from the
  search result of the same site, e.g. BRepLoop_entityToken, BRepCoEdge_entityToken].
- Inventor: Face.GetReferenceKey needs a KeyContext "when working with any B-Rep entities";
  BindKeyToObject "returns a specific object when there is a unique solution" [C]
  https://help.autodesk.com/cloudhelp/2025/ENU/Inventor-API/files/Face_GetReferenceKey.htm
  https://help.autodesk.com/cloudhelp/2025/ENU/Inventor-API/files/ReferenceKeyManager.htm
  Notice "unique solution": the API itself admits a key can resolve to several or none.

**FreeCAD** (OCCT inside; the only open project that solved this at scale).
- The problem (called TNP): old FreeCAD named sub-shapes Face1, Face2... by position in the
  OCCT shape, so any edit that re-orders faces re-points every reference.
- The fix, from realthunder's branch, merged for 1.0 as a "mitigation": "a history map that
  tracks whether each face, edge, or vertex was modified, generated, or deleted" [C]
  https://freecad.github.io/Website/download/releases/1-0/ ; a maintainer on the tracking
  issue: "we expect there to be some bugs, as well as probably some edge cases" and the long
  mapped names are shown only in the Selection View; the short indexed names "will never be
  stable" (a developer's remark) [C-2] https://github.com/FreeCAD/FreeCAD/issues/8432
- How a name is built [C]: every document object has an integer id, every shape carries a
  Tag of its owner; names are strings; mapSubElement carries a parent's name to its children
  (the cube's Face2 takes the name of the source cube's Face1), compound/wire makers append
  the source tag, e.g. Edge10;:T2:6; other operations use OCCT's MakeShape history to map
  input elements to modified or new ones (wiki "Topological Naming")
  https://github.com/realthunder/FreeCAD_assembly3/wiki/Topological-Naming . Name pieces are
  markers in source: ";:M" modified, ";:G" generated, ";:MG" both, ";:H" tag, ";:U"/";:L"
  higher/lower in the hierarchy, ";:I" index of an array element, ";D" duplicate, "?" prefix
  for a MISSING element [C]
  https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/App/ElementNamingUtils.h
  When several old elements produce one new element, the code hashes all source names
  together to make the postfix, and "high level" mappings (a face that generates a solid)
  are delayed until the low level ones are used [C, code comments]
  https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/Mod/Part/App/TopoShapeExpansion.cpp
  (search "We shall first exclude those names generated from high level mapping").
- Known costs [C, wiki above]: names depend on OCCT version, hasher settings and the naming
  algorithm version ("may result in significant changes", a version mismatch forces a
  recompute); names longer than a threshold are replaced by an id plus a SHA1 hash; stored
  histories can grow longer than the names; Part primitives (box) have no element map by
  default; copy and paste makes new object ids, so existing names stop applying.
- Lesson for us: a string that encodes the whole history is the heaviest possible form. It
  is needed only because FreeCAD recomputes everything from the tree and has no stored
  counter.

**SolveSpace** (own kernel; the design nearest to ours: small, one person, parametric).
- Entities have numeric handles; every group (step of the model) keeps an EntityMap "remap":
  key = (input entity, copy number) -> id inside this group. When a group is regenerated
  "entities are copied from the old group to the new one. ... a new handle is created unless
  there is already an entity in Remap that was created the same way. This is how
  constructions are preserved across underlying changes" [C]
  https://raw.githubusercontent.com/solvespace/solvespace/master/developer_docs/IdLists_Entities_and_Remap.txt
  and https://raw.githubusercontent.com/solvespace/solvespace/master/src/sketch.h
  (struct EntityKey { hEntity input; int copyNumber; }). Special copy numbers are fixed
  constants (REMAP_TOP, REMAP_BOTTOM, REMAP_LINE_TO_FACE, ...), and "the last [copy of a
  step-and-repeat] gets an enum - it is common to constrain the last item, so it gets a large
  unique number so that constraints still refer to it if the number of copies changes" [C,
  IdLists doc].
- Solid faces: a trimmed surface (SSurface) carries `uint32_t face` (the entity handle it
  came from) and has its own handle hSSurface; curves have hSCurve; after a boolean the
  copied surfaces get a "newH" [C] https://raw.githubusercontent.com/solvespace/solvespace/master/src/srf/surface.h
  Meaning: the id of a face = a recipe (which sketch entity, which role: top, bottom, side).
  Booleans do not renumber faces; they re-trim copies and keep the `face` field [R: read
  from the struct, the boolean code itself I did not read].
- Lesson: ids by RECIPE are deterministic by construction (same input -> same id) and need
  no history table. The price: the recipe must be fixed per operation (they had to invent
  REMAP_* constants for every special case).

**truck** (Rust, ricosjp). Vertex, Edge, Face each have `id()` = the memory address of the
shared Arc of its point / curve / surface: "Except Solid, each topological element has a
unique id for each instance"; the id "does not changed even if the value of point changes"
and does not depend on the direction of the edge or face [C]
https://raw.githubusercontent.com/ricosjp/truck/master/truck-topology/src/lib.rs ,
vertex.rs, edge.rs (id = Arc::as_ptr). It is runtime only: not saved, not a persistent id,
no history from the boolean [R for "no history": I did not read truck-shapeops]. Note the
nice detail: the face id IS the id of its surface object. Our "surface id vs face id" split
is not there.

**Fornjot** (Rust). The README says the mainline "has not been developed in over a year"
and the project is "early-stage and experimental" [C]
https://raw.githubusercontent.com/hannobraun/fornjot/main/README.md . I found no persistent
id design in it. [R] (earlier versions had objects as handles to immutable stored objects,
equal by handle; I could not re-open the code.)

### 1.3 What is common practice, what is known to fail

Common practice [C unless marked]:
1. The kernel returns a history (modified / generated / deleted, one-to-many). Everyone.
2. Ids are attached to vertex, edge, face (and body). Loops, coedges are optional extras
   (Fusion gives them tokens; OCCT history excludes them).
3. An id can be saved and later "bound" back; the binding may return nothing or several
   results (Inventor "unique solution", Onshape lineage, Parasolid tracking).
4. Splits are handled by inheritance: SolidWorks pieces inherit the parent id; C3D
   attribute "copy to each split result"; OCCT Modified() is a list.
5. A face id is a kernel property, the sketch/feature layer keeps its own ids and maps.

Known to fail:
- Ids that are only positions (FreeCAD Face1, Face2; the PTC thread below).
- Ids exported to another program: Creo can "export names based on persistent IDs", but the
  exported names (for example '52', '62') change after the part is modified because a round
  feature replaces the edges with new ones; "there is no option to export persistent IDs to
  STEP" [C-2] https://community.ptc.com/t5/3D-Part-Assembly-Design/Persistent-names-of-persistent-entities-in-STEP-export/m-p/602958
- Split then reference (Onshape: identity disappears on split, opSplit chains fail).
- Ids that depend on the kernel version (FreeCAD names; Onshape "transient" ids).
- Direct edits that change the number of surface intersections: a paper on direct modelling
  says handling this is "tedious and beyond the scope" and points to the persistent naming
  literature [C-2] https://arxiv.org/pdf/1906.08455
- One-to-many that nobody planned: the CAx-IF text itself lists "a hole modeled as one
  cylinder versus two half-cylinders" as a cross-system challenge [C] (PID RP v1.7, above).

---------------------------------------------------------------------------------------------

## 2. Direct (history-free) modellers

Honest status: I found NO public description of how SpaceClaim, Creo Elements/Direct, NX
Synchronous or Solid Edge Synchronous keep identity. The following is what I could read.

- **Solid Edge Synchronous.** The vendor paper says: coplanar faces, concentric cylinders
  and symmetry are "detected automatically during an edit and kept"; imported files are
  edited like native ones; "design intent is recognized and kept on the fly" (paraphrase of
  the PDF) [C] https://www.plm.automation.siemens.com/media/global/en/Siemens-PLM-Synchronous-technology-going-beyond-mi-63435_tcm27-28553.pdf
  Meaning: relations are RE-DERIVED from geometry at each edit ("live rules"), not stored.
  The paper says nothing about drawings or PMI.
- **Solid Edge import.** Since 2022 MP4 imported STEP faces are split "regardless of import
  settings" (before that split surfaces were merged into one stitched face); the setting
  "Import Optimize" in STEP.INI turns merging on or off [C]
  https://support.sw.siemens.com/en-US/okba/PL8643516/Imported-STEP-faces-split-options/index.html
  and the best-practice page says "if you ... receive updated versions, re-run the Optimize
  command" [C] https://support.sw.siemens.com/en-US/okba/PL8790163/Best-Practices-for-Working-with-Imported-CAD-Data/index.html
  Reading between the lines [inference]: no identity continues from one import of a file to
  the next; the user re-does the work.
- **SpaceClaim.** A forum answer (Ansys): named selections on 2D faces vanish when the user
  enters sketch mode (the faces are rebuilt from edges and are NOT restored); but with
  Split or Project in 3D, "the named selection carries over to the resulting pieces" [C-2]
  https://innovationspace.ansys.com/knowledge/forums/topic/how-to-avoid-2d-face-named-selection-to-disappear-when-modifying-the-geometry
  Meaning: the direct modeller attaches the label to the face object and copies it to
  pieces on split (the C3D "copy to each" rule), and loses it when the object is rebuilt.
  Everything else about SpaceClaim: [R].
- **Creo Flexible Modeling** (direct edit on top of a feature model; the closest documented
  case). After a flexible-modelling edit: driven dimensions, notes, GTOLs, surface finishes
  "move their attachment points to match the new geometry"; driving dimensions "are not
  updated"; annotations touched by Offset, Substitute, Pattern Recognition are flagged
  purple = "out of date" and must be fixed by hand; some datum dimensions are NOT flagged and
  "can go unnoticed" [C] https://support.ptc.com/help/creo/creo_pma/usascii/detail/About_Effect_of_Flexible_Modeling_Changes_to_Annotations.html
  Meaning: references follow when the face is the same face moved; they break and are
  SHOWN (purple) when the operation replaces faces; and the system has a hole (silent
  loss), which is the worst case.
- **Creo Elements/Direct (CoCreate) drawings.** The documentation I could read says only
  that a 3D view stored with the model and a 2D view stored in the drawing are "associated";
  if the association is lost the views show red and updating gives errors [C]
  https://support.ptc.com/help/creo/ced_modeling/r20.9.0.0/en/ced_modeling/OSDM_Annotation/am_drawp2.html
  No mechanism is published. [R]: it is re-detection by geometry plus kernel tracking.
- **NX.** PMI and 3D notes: a Siemens KB says notes made with the old method vanish after
  View Dependent Edit and recommends the PMI command; no identity info [C] (low value).
- **What they do on import of a foreign STEP:** the faces get new internal identities; the
  STEP face names are mostly ignored. Evidence: Flow360 (a meshing service) says
  "face attributes from third-party CAD software will not be passed" and that they are
  "developing a feature to extract ADVANCED_FACE names" [C-2]
  https://docs.flexcompute.com/projects/flow360/en/latest/knowledgeBase/PreProcessing/StepCadFormat/StepCadFormat.html
  Rhino: faces of a polysurface cannot be named; face names would only work if you write
  the STEP yourself, and "what application would read it" is open [C-2]
  https://discourse.mcneel.com/t/how-can-i-record-face-name-in-step/44799

Common pattern in direct systems (my synthesis, partly [R]):
1. Identity is a property of the face object, kept through ordinary moves and offsets
   (the face is Modified).
2. Splitting copies labels to the pieces; merging keeps one.
3. Anything that REBUILDS faces (sketch mode in SpaceClaim, Substitute and Offset in Creo)
   loses references, and good systems show it (purple).
4. Relations between faces (coplanar, concentric, tangent) are found again by geometry
   when needed.
5. Drawings and PMI are re-associated by "same face moved", plus repair by the user.

---------------------------------------------------------------------------------------------

## 3. STEP: what exists for identity and user data

Entity facts [C] from the STEP schema pages at steptools.com:
- representation_item has exactly one attribute: `name : label` (a string). No uniqueness
  rule is stated anywhere I could read: https://steptools.com/docs/cislib/html/t_representation_item.html
  (so every face, edge_curve, surface, vertex_point, solid carries a name field).
- edge_curve: several edges may refer to the same curve (carrier shared); same_sense says
  whether edge and curve run the same way. vertex_loop: "a loop of zero genus consisting of
  a single vertex". face: for a vertex_loop bound "the underlying surface shall be closed
  (such as a spherical surface)". seam_edge exists as an oriented_edge subtype that also
  names a pcurve (ISO 10303-42, clause 5.5.7)
  https://downloads.steptools.com/stds/smrl/data/resource_docs/geometric_and_topological_representation/sys/5_schema.htm
  degenerate_toroidal_surface: attribute select_outer : BOOLEAN; rule major_radius <
  minor_radius https://steptools.com/docs/cislib/html/t_degenerate_toroidal_surface.html
- STEP's own `#123` instance ids: not persistent. A secondary guide says so too [C-2]
  https://takuto-na.github.io/step-standards-explained/docs/persistent-ids

### 3.1 Mechanisms

| Mechanism | What it is | Status |
|---|---|---|
| name of a representation item | free string on face, edge, ... | exists in every file; most readers ignore it for sub-shapes (below) |
| id / description attributes | on product and other administrative entities, NOT on geometry | [C] CAx-IF RP says it "deprecates id_attribute and aggregate_id_attribute" for assigning UUIDs |
| PROPERTY_DEFINITION + DESCRIPTIVE_REPRESENTATION_ITEM (user defined attributes, UDA) | key-value pairs: GENERAL_PROPERTY is the key, PROPERTY_DEFINITION the value, chain PROPERTY_DEFINITION -> PROPERTY_DEFINITION_REPRESENTATION -> REPRESENTATION -> item; attached to geometry through SHAPE_ASPECT (for surfaces: ADVANCED_FACE as item) | [C] CAx-IF UDA recommended practice v1.7 sections 5.1, 6.3, 7 https://www.mbx-if.org/documents/rec_prac_user_def_attributes_v17.pdf ; the document defines NO naming rule for the geometric items themselves |
| AP242 persistent ids (UUID) | v5 (name-based, preferred) or v4 (random) UUID as STRING(36); entities v5_uuid_attribute / v4_uuid_attribute with `identifier` and `identified_item`; can point at advanced_face, edge_curve, closed_shell, product, shape_aspect...; `uuid_relationship` with roles SUPERSEDES, MERGE, SPLIT, DERIVE_FROM, SAME_AS, SIMILAR_TO; needs AP242 edition 4 (2025) | [C] CAx-IF "Recommended Practices for Persistent IDs" v1.7 https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_pracs_PID_v1.7.pdf |
| Part 21 edition 3 Anchor Section | stable names of instances in a separate section of the file | [C] described in the same RP; it says either data section or anchor section is valid for first publication, but then "shall not be used" for iterative exchange (the document contradicts itself, I noted this) |
| geometric validation properties | volume, area, centroid, count of faces... to CHECK a translation | [R] exists (CAx-IF RP "Geometric Validation Properties"); not read; same idea as our check in spec section 4 |

Important rules in the PID practice [C]: UUIDs are for external identification only, never
for references inside the file; v5 preferred so the same UUID can be regenerated; name
string for v5 = part number, serial, entity type or path, persistent entity id; vertices
excluded from the required targets; faces, edges and supplemental geometry used by PMI are
required targets; a postprocessor keeps a mapping table, "checks ownership by recomputing
the UUID", and records SPLIT or MERGE with uuid_relationship on re-export; "round trip is
handled by postprocessors". NIST report: neither the product data standards nor commercial
software "adequately support" UUIDs; id and name "can't serve as a general solution because
APs reserve them for predefined values"; a hole face split in two keeps a link to the single
original face's UUID (Example 2) [C]
https://nvlpubs.nist.gov/nistpubs/ams/NIST.AMS.300-12.pdf (read the first half only).

### 3.2 What real systems keep on round trip

- Evidence of support is thin. The persistent-id RP names no vendor as compliant [C, I read
  it for that]. The CAx-IF test results for UDA / PID I could not find online [not found].
- Face names: OCCT 2011 forum: names set on cube faces with XCAF were not written to STEP
  ("The name given to the cube ... is written, but the names for the Face ... does not")
  [C-2] https://occt3d.com/dev/content/named-face-ocaf/index.html (old; OCCT may have changed,
  test with current version [R]). Creo writes names derived from its persistent ids (see 1.3).
  Flow360 and Rhino above: not read / nobody reads.
- The `name` of the product / solid survives in all readers [R] (everyday experience).

### 3.3 "ids in the name of an ADVANCED_FACE": is it a known practice, what breaks it

- Known: yes as a habit (Creo writes numbers there; Rhino can write face data), but NOT
  as a standard practice: the CAx-IF practices for persistent ids do not use `name`; they add
  separate uuid entities, and NIST says name is "reserved for predefined values".
- What breaks it [C unless marked]: (a) another system re-writes the file and drops or
  replaces the names (Creo numbers change after edits; most readers ignore sub-shape names
  [R]); (b) merging faces on import (Solid Edge Optimize) or splitting them (NX, Solid Edge)
  leaves one name for two faces or none; (c) a reader that gives names to ALL faces
  ("Face 12", from index) and then your id collides with the foreign convention [R]; (d) some
  tools show the name in the tree, long strings are ugly [R].
- For a CADaster-to-CADaster round trip the name field works as long as nobody else saves
  the file in between, and the check of spec section 4 (volume + box) will catch a third
  program's edit but NOT the loss of names. See section 5.

---------------------------------------------------------------------------------------------

## 4. Closed faces: split or one periodic face with a seam

Kernel and system behaviour:

| System | What it does | Status |
|---|---|---|
| OpenCascade | ONE lateral face for a full cylinder/cone/sphere/torus with a seam edge: the lateral wire contains the meridian (seam) edge twice with opposite orientation; the cone apex and the sphere poles are DEGENERATE edges (MakeDegeneratedEdge when the meridian touches the axis); the closed top/bottom circles are one closed edge each | [C] code: https://raw.githubusercontent.com/Open-Cascade-SAS/OCCT/master/src/ModelingAlgorithms/TKPrim/BRepPrim/BRepPrim_OneAxis.cxx and the header comments (meridian, MeridianOnAxis, MeridianClosed) |
| Parasolid (1991 STEP converter report, old) | A sphere or torus face may have NO loops at all ("Parasolid does not require any loops on such surfaces"); the tip of a cone is "a vertex_loop on the face of the cone"; a closed edge may have no vertex ("ring"), one vertex, or two uses of one vertex; STEP needs a start and end vertex so the converter invents one; for a sphere the converter adds a point at the north pole and a vertex_loop, for a torus a loop around the large equator | [C] NISTIR 4577 sections 2.4.1, 2.4.2, 7.5 https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir4577.pdf . It is 1991; today's Parasolid and SolidWorks/NX STEP writers are [R] |
| Revit kernel | prohibits closed edges and faces: a cylinder is two half faces + two caps ("The choice to prohibit closed edges and faces ... was made long ago"); Inventor and AutoCAD "usually use one full cylinder face" | [C-2] https://raw.githubusercontent.com/jeremytammik/tbc/gh-pages/a/1345_kernel_cylinder_faces.htm |
| Creo | STEP export (2.0 to 8.0) gives cylindrical surfaces as two half-cylinders; PTC has no workaround | [C] https://www.ptc.com/en/support/article/CS274017 |
| NX (importing STEP) | "cylindrical faces come in as two faces each"; fix: Join Face, option "On Same Surface" | [C] https://support.sw.siemens.com/en-US/okba/PL8010682/Imported-STEP-splits-cylindrical-faces-in-two/index.html (symptom only; the cause is not stated) |
| Solid Edge (importing STEP) | faces split on import since 2022 MP4 unless "Import Optimize" merges them | [C] link in section 2 |
| ACIS, CATIA/CGM, SolidWorks writers, Onshape | [R]: ACIS keeps one face with a seam edge in the common case; CATIA also writes full periodic faces; SolidWorks (Parasolid) shows one face with a hidden seam. NOT confirmed by a source. Needs a test with real files (see section 6, test 1). |
| FreeCAD | uses OCCT shapes: one face + seam; OCCT's history tracks seams specially (TNaming text above) | [C] |
| STEP standard | allows both: a closed surface face with a seam (an edge used twice), or a vertex_loop bound on a closed surface (sphere); the degenerate torus has its own surface entity with select_outer | [C] links in section 3 |

How systems that split show it as one face: I found NO system that hides the split from
the user. What exists instead:
1. The kernel merges back the pieces that lie on the SAME SURFACE after each operation:
   Onshape/Parasolid "by default, we try to remove any edges between tangent surfaces" [C-2,
   above]; NX "Join Face ... On Same Surface" as a user command; Solid Edge "Optimize" as
   a command. So the model is kept merged as the normal state; splitting is the exceptional
   state that the user may need to repair.
2. Revit shows the halves as two faces (the user lives with it).
So "show, pick and do everything with a face of several patches" (spec section 3) has no
precedent as a stored two-level structure that I could find. Closest: merge-on-same-surface
done by the kernel.

Degenerate torus and cone apex:
- STEP: degenerate_toroidal_surface (select_outer picks outer or inner shell: apple or
  lemon [R for the apple/lemon wording, the entity is [C]]); sphere and cone tip as a
  vertex_loop bound [C: 5_schema text and NISTIR]; OCCT: degenerate edge at the pole [C].
- Therefore three ways exist to present a tip: (a) a vertex without edges (STEP vertex_loop,
  Parasolid 1991), (b) a zero-length degenerate edge (OCCT), (c) not at all, the face
  simply has a point of zero width (no one does that in B-rep).

---------------------------------------------------------------------------------------------

## 5a. What CADaster should take over (ordered by value)

1. A HISTORY RECORD from every kernel operation, in OCCT's three words, one-to-many:
   `modified: id -> [ids]`, `generated: id -> [ids]`, `removed: [ids]`, plus `merge(h1, h2)`
   to chain two operations. Ids are NOT passed on by hand in each operation; they are derived
   from this record in one place. Everything else (undo, broken-reference marks, the list
   "what did change 7 make", the STEP names, the UUID relations SPLIT/MERGE of CAx-IF) is a
   view of this table. Evidence: every system in section 1 has it; draft step A says only
   "operations pass ids on and number new things in a fixed order", which is the weaker half.
   [C] BRepTools_History, FreeCAD 1.0 release text, Parasolid tracking names, Onshape lineage.
2. A LINEAGE TABLE for split and merge, in place of string sub-numbers `17.1`, `17.2`:
   new flat ids for the pieces plus a row `17 -> split into [41, 42]` (or `merged into`).
   A saved reference to 17 resolves to a SET {41, 42} (same as OCCT Modified(), Inventor
   "unique solution", Onshape "followed pieces"), and the caller chooses. CAx-IF already
   defined the vocabulary: SPLIT, MERGE, SUPERSEDES [C].
3. RULES per event for every thing that carries data (colour, label, meta): split ->
   copy to each piece; merge -> the surviving id keeps its data, the other's data kept only
   if equal, else conflict listed; copy -> new id, data copied; move -> unchanged. One table
   in the kernel, not code per operation. Evidence: Parasolid attribute classes and C3D
   MbAttribute actions (free / keep / copy to each / ask) [C-2, C].
4. A visible state "broken reference" in the user interface, in the Creo manner (purple =
   out of date), plus one explicit user command "find candidates" that proposes new targets
   by geometry; never silent. Evidence: Creo [C] shows the failure when a silent one
   exists ("can go unnoticed"), FreeCAD "?" prefix for a missing element [C].
5. The canonical state "merged on the same surface": after every operation the kernel merges
   neighbouring faces that lie on the same surface (and are connected through a smooth
   or seam edge) and records the merge in the lineage table. Evidence: Parasolid default,
   NX Join Face, Solid Edge Optimize [C-2, C, C]. This is the rule that makes
   "one torus, one face" automatic without a stored patch tree.
6. Relations found on demand, not stored: "faces on the same surface", "edges on the same
   curve", coplanar, concentric: computed at the moment of a direct edit from the geometry
   (Solid Edge: "live rules") [C paraphrase]. Store a surface/curve id only where STEP needs
   a shared entity (see 5b item 3).
7. Seams and tips are real objects inside the kernel history even if the user never sees
   them. OCCT's own naming guide says seam edges "must be tracked" [C]. Keep them in the
   history record; hide them in the user layer.
8. Deterministic ids by construction: ids for new things come from a fixed order inside the
   operation (as the draft says) AND the operation's version is stored in the file; when the
   id algorithm changes, the ids stored in the file win and replay is used only for undo.
   Evidence: FreeCAD names break across OCCT / algorithm versions [C]; SolveSpace gets
   determinism from fixed recipes [C].
9. Sketch-to-face link by RECIPE (SolveSpace): a face made by an extrusion remembers
   (sketch line id, role: top, bottom, side). It costs almost nothing and gives "the face
   that came from sketch line 5" without any search [C: SolveSpace EntityKey / REMAP_* /
   `face` field].
10. For STEP: write the id in `name` (cheap, same-program round trip) AND, when we go
    further, a v5 UUID attribute per face/edge as CAx-IF asks (needs AP242 ed4) or a UDA via
    SHAPE_ASPECT; plus the part-level validation properties for the check [C for the
    mechanisms, R for what readers keep].

Things NOT to take over:
- FreeCAD-style history strings as names (needs the whole history in each name, hashing,
  version fragility) [C].
- A key per face that must be re-derived by a search on every load (SolidWorks 250 bytes,
  Fusion token strings that change over time) [C-2, C]. We have a file we control: store the
  integer.
- OCAF/TNaming as a library: sparse docs, fragile Solve [C-2]; its idea (history ->
  stored pairs) is already item 1.

## 5b. Where our draft differs from common practice, and whether it is a risk

Section 3 of spec-part-file.md, point by point.

1. "ONE counter per part, a number given once and never used again."
   - Common practice: kernel-given per-part identifiers (Parasolid; and they need
     PK_PART_rectify_identifiers [C]); recipes (SolveSpace); operation path + disambiguation
     (Onshape); tag-tree (OCAF TDF_Label tags, "simply a key" [C]).
   - Verdict: GOOD for a direct modeller whose file is the history; simpler than all
     alternatives. Three holes: (a) the HIGH-WATER MARK must be saved even after the top ids
     are deleted, or an id is reused after reload; (b) two files made by copying one part
     have the same ids with different meaning: any reference ACROSS parts (assembly, mate,
     drawing) must be (part instance, id), and merging a body from part A into part B needs
     a renumbering map (FreeCAD's copy-and-paste problem [C]); (c) there is no namespace for
     foreign ids: add `part uuid` to the part meta now (cheap).
2. "A thing cut in two keeps its id and gets sub-numbers (17.1, 17.2)."
   - Common practice: pieces inherit (SolidWorks), copy to each (C3D, SpaceClaim), list
     result (OCCT), lineage lost unless tracked (Onshape).
   - Verdict: RISK, medium. (a) Sub-numbers grow without bound (17.1.2.1) and must be parsed;
     FreeCAD needed a hasher for exactly this [C]. (b) The draft says nothing about MERGE
     (two faces become one by a boolean or by a delete of an edge between coplanar faces):
     which id survives? The draft's "a thing that disappears takes its id with it" would
     delete the data of a face merely absorbed. (c) "keeps its id" AND "gets sub-numbers":
     the parent id 17 now means what? Define: it resolves to the set. Use the lineage table
     (5a item 2). Blunt: sub-numbers are a string form of a tree that the kernel needs as a
     table anyway.
3. "Surface and curve have ids of their own, shared by faces/edges" ("move surface 12").
   - Common practice: STEP and OCCT share the geometry object between faces; truck's face id
     IS the surface object; SolveSpace gives each trimmed surface its own handle (hSSurface)
     and each boolean makes copies [C]; direct modellers RE-DERIVE "same surface" from
     geometry at edit time (Solid Edge) [C paraphrase]. I found nobody who stores a sharing
     id as the unit the user edits.
   - Verdict: RISK, high maintenance, low value as stored fact. After every boolean the
     kernel must decide whether the pieces keep surface 12 or get new ones, and a move of
     one piece must decide whether it detaches. Derived sets avoid that. Keep the id only as
     the instance identity of the shared geometry object (what STEP writes as one
     CYLINDRICAL_SURFACE referenced by many faces) and compute "all faces on this
     surface within tolerance" as a query. What is NOT a risk: sharing in the STEP file.
4. "Edge use" with an id (seam edge used twice by the same face).
   - Common practice: coedge / fin / oriented_edge exist in every kernel (Parasolid fin,
     ACIS COEDGE [R], STEP oriented_edge [C], Fusion BRepCoEdge token, Inventor
     EdgeUse.GetReferenceKey [C: names in the API lists]). OCCT history does not track them.
   - Verdict: the object is standard, the COUNTER for it is not needed: address it as
     (face id, loop position, edge id, direction). The seam's two uses are the two
     directions of one edge. A counter for them is stored state that nothing refers to. Low
     risk, low value: drop the counter, keep the object. The draft's own point stays right:
     the two uses differ (OCCT lateral wire has the seam edge twice, opposite sense [C]).
5. "Patches": a face owns patches; closed face = 2 or more patches; patch ids `17.a`.
   - Common practice: no system I found has patches. They have (A) one periodic face + seam
     (OCCT, FreeCAD, probably Inventor [C-2]) or (B) split faces that are merged back on the
     same surface by the kernel (Parasolid default) or by command (NX, Solid Edge) or never
     (Revit, Creo STEP) [C]. Split-and-hide has no precedent in what I read.
   - Verdict: RISK, the biggest in the draft. (a) Every operation that cuts a closed face
     must update a two-level tree (face -> patches), then re-decide which patches belong to
     which result face (a hole through a cylinder wall: still one face? a cut that separates
     the wall into two bands: two faces). That decision IS the "merge on the same surface"
     rule of 5a item 5, so you need it anyway, and then the stored patch ownership adds
     nothing but a second place where truth is kept. (b) The draft says splitting "may differ
     between two builds of the same shape": that breaks reproducible ids (point 7). Fix the
     rule instead: splitting is a function of the geometry. (c) STEP export: a body held as
     patches must be written either as ONE face with a seam (needs re-merging at export:
     the OCCT/Inventor way) or as several faces (the Creo way, readers split anyway). Decide
     now; this affects reading back.
   - Suggested form if the kernel needs to split for robustness: the kernel pieces are
     internal faces; each carries the user-face id of the face it belongs to (many pieces,
     one id: the "copy to each piece" rule of 5a item 3); there is no patch id; the user
     layer groups pieces by that id; seam edges between pieces of the same user-face id are
     "inner" by definition (not drawn, not picked, not chamfer targets, as the draft wants).
     This achieves the owner's wish ("do everything as one surface") with no new stored
     level.
6. "Side of a surface" with an id.
   - Common practice: the face's orientation flag (STEP advanced_face same_sense, OCCT
     orientation); "material side" derived from orientation; negative body gets its own
     body, not its own side ids [C for STEP/OCCT orientation meaning: OCCT "interior is the
     default region / complement" in the Modeling Data guide].
   - Verdict: LOW risk but needless: a side is (face id, orientation). Do not count it.
7. "Reproducible ids: same changes on same base give same ids; undo by replay works."
   - Common practice: Onshape designs for it (operation ids + external disambiguation) but
     says transient ids are not stable; FreeCAD names break when OCCT or the algorithm
     version changes [C]; Parasolid rolls back with partition marks, not replay (PK_PMARK
     [C names]).
   - Verdict: GOOD goal, achievable only because we own the kernel. Risks: (a) the check of
     spec section 4 compares volume and bounding box, not ids: after replay the ids of the
     visible body could differ from the ids stored in the STEP file and nobody notices (all
     references silently point at other faces). Compare ids too (or compare per-face area
     and centroid keyed by id: also the CAx-IF "validation properties" idea). (b) replay for
     undo is O(history) per step; add snapshots (rollback marks) of the body+counter. (c)
     Any change of kernel code that changes numbering order breaks old files: put an
     `id algorithm version` in the part meta.
8. "Ids stored in the STEP name fields."
   - See 3.3. Works for our own round trip, no precedent as a standard route, three
     documented mechanisms are the sanctioned ones (UUID attribute with a SHAPE_ASPECT
     identified item, UDA, anchor section) and none is proven to survive another system's
     save either.
   - Verdict: RISK, medium; cheap to reduce: (a) write ids in `name` now, (b) on reading,
     if names are missing or not ours on faces the geometry check says should be ours, treat
     as foreign (new ids, stale warning like spec section 4 does for volume), (c) test which
     systems keep sub-shape names (section 6). Also note name is a plain label with no
     uniqueness rule in the schema, so two split pieces can carry the same name (that is
     what the "one user-face id for many pieces" scheme of point 5 needs).
9. "Nothing is addressed through neighbours; asking is a QUESTION with a list as answer."
   - Common practice: the same as Onshape queries and FreeCAD/OCCT history names (a name
     from several sources hashes them together [C]); Inventor "unique solution".
   - Verdict: CORRECT, and it matches the better systems. Keep. One addition: let a question
     be saved with the reference as a fallback (id, plus the question that found it), the
     Onshape "robust query" idea [C-2]; used only when the id is broken.
10. "Later changes that point at lost ids are marked broken and shown, never re-pointed."
    - Common practice: Creo marks out-of-date purple but sometimes silently misses [C];
      FreeCAD marks missing with "?" [C]; Spatial's re-attachment only if the name still
      exists [C]; Inventor refuses unless unique [C].
    - Verdict: CORRECT and in line with the best practice. Add the explicit repair command
      (5a item 4), and treat the loss of an id through a SPLIT as NOT broken (resolves to a
      set, point 2).
11. Not in the draft but found everywhere: ids for the GENERATING side (the recipe: SolveSpace)
    and a tombstone for removed ids (so "deleted" differs from "never existed"; needed by
    the lineage table). Add both.

Short blunt summary: the draft's best parts are the counter, the questions-with-lists, the
broken-not-repointed rule. Its worst parts are patches (a new stored level nobody uses),
stored surface/curve sharing as the edit unit, string sub-numbers, and the silence about
merge. Step A of the plan should be rewritten around the history record, not around "pass
ids on".

---------------------------------------------------------------------------------------------

## 6. Tests worth doing before building (cheap, decide by test)

1. Write one body with a full cylinder, sphere, cone, torus, lemon/apple. Open the files
   from SolidWorks, NX, Fusion, FreeCAD, Onshape export if available, and look: one face
   with seam, or two? Settles section 4 [R] entries.
2. Write a face with `name='cadaster:f17'`, read and save again in FreeCAD, OCCT (XCAF
   reader), Fusion, SolidWorks: which keep it? Settles 3.3.
3. Same with a Part 21 edition 3 file with an ANCHOR section: does OCCT / FreeCAD even open
   it? [R unknown]
4. Same with a UDA property on a SHAPE_ASPECT and with a v5 uuid_attribute (AP242 ed4).

---------------------------------------------------------------------------------------------

## 7. The 10 sources most worth reading in full

1. CAx-IF Recommended Practices for Persistent IDs v1.7 (the standard's own answer; includes
   split/merge relations and the cross-system problem list)
   https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_pracs_PID_v1.7.pdf
2. OCCT BRepTools_History class doc (the cleanest statement of modified / generated /
   removed / merge) https://dev.opencascade.org/doc/occt-7.8.0/refman/html/classBRepTools__History.html
3. OCAF guide, chapter "Topological Naming" (mirror)
   https://occt3d.com/dev/doc/overview/html/occt_user_guides__ocaf.html
4. realthunder's "Topological Naming" wiki (how FreeCAD's names are built, and the failures)
   https://github.com/realthunder/FreeCAD_assembly3/wiki/Topological-Naming
5. FreeCAD source, TopoShapeExpansion.cpp, function makeShapeWithElementMap (history ->
   names, with comments) https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/src/Mod/Part/App/TopoShapeExpansion.cpp
6. SolveSpace developer note IdLists_Entities_and_Remap.txt + sketch.h (ids by recipe in a
   small CAD) https://raw.githubusercontent.com/solvespace/solvespace/master/developer_docs/IdLists_Entities_and_Remap.txt
7. C3D Toolkit MbAttribute (what an attribute does at split, merge, copy, transform)
   https://c3dlabs.com/doc/class_mb_attribute.html
8. NISTIR 4577, Parasolid-to-STEP (how a 1991 kernel's closed faces, ring edges, cone tips
   map to STEP) https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir4577.pdf
9. NIST AMS 300-12, UUIDs in product data standards (why id/name are not enough, split
   example) https://nvlpubs.nist.gov/nistpubs/ams/NIST.AMS.300-12.pdf
10. Onshape forum: "how does the identity tracking robustness system work" and "please
    explain externally disambiguated / transient / robust / tracked ids" (staff explain the
    most developed commercial scheme) https://forum.onshape.com/discussion/16911/how-does-the-identity-tracking-rebustness-system-work
    (second thread: https://forum.onshape.com/discussion/28627/please-explain-externally-disambiguated-transient-robust-tracked-unstable-ids-etc )
