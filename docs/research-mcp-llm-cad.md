# Research: MCP and LLM-driven CAD (input for CADaster)

Tags: [fetched] = I opened the page and saw it; [snippet] = only search result; [memory] = my own knowledge, NOT verified. Some "fetched" pages were answered by a summarizing tool, so exact wording is not guaranteed. Date: 2026-12-20.

## 1. Existing CAD/3D MCP servers

| Server | Tools / granularity | State returned | Source |
|---|---|---|---|
| Blender MCP (ahujasid) | 13 tools, incl. `execute_blender_code`, `look`, `get_scene_info`, asset search/import, generation tools | `look` = viewport/camera/multi-angle images; `get_scene_info` = compact text, one line per object, fields selectable, drill-down by `root`/`query` | https://github.com/ahujasid/blender-mcp [fetched] |
| FreeCAD MCP (neka-nat) | ~10: `create_document`, `create_object`, `edit_object`, `execute_code`, `get_view`, `get_objects`, `get_object`, `get_parts_list`, ... | screenshots from `get_view`; per-object info; a flag for text-only feedback to save tokens | https://snyk.io/de/articles/9-mcp-servers-for-computer-aided-drafting-cad-with-ai/ [fetched] |
| FreeCAD robust MCP (spkane) | about 85 tools in 6 groups (execution, documents, objects, PartDesign sketch/pad/pocket/fillet, export, view, macros); `execute_python` plus typed ops; optional restricted mode without Python | base64 PNG or image block; `execute_python` returns whatever is assigned to `_result_`; after a timeout the code may still finish, so check state before retrying | https://spkane.github.io/freecad-addon-robust-mcp-server/latest/MCP_TOOLS_REFERENCE [fetched] |
| FreeCAD (bonninr) | 2 tools: `send_command`, `run_script` | document context returned by `send_command` | Snyk page above [fetched] |
| Fusion 360 (ArchimedesCrypto) | 11 typed tools (CreateSketch, Extrude, Fillet, Shell, ...) that fill Python templates | not described | Snyk page [fetched] |
| Onshape (BLamy) | 18 tools incl. `add_feature`, `update_feature`, `get_part_bounding_box`, `get_sketch_tessellation` | via REST; early stage (3 stars at that time) | Snyk page [fetched] |
| AutoCAD servers | 12 to 35+ tools; one has `execute_custom_autolisp` | one stores scene in SQLite and offers `execute_query` | Snyk page [fetched] |
| build123d-mcp | `execute` (persistent session), `show`, `inspect_features`, `select_faces`, `diff_step`, `validate`, snapshots | PNG/SVG/DXF preview; volume, area, bbox, topology, centre of mass; feature inventory (holes, bosses, fillets); `last_error` field | https://pypi.org/project/build123d-mcp/ [fetched] |
| KiCad MCP (mixelpixx) | 264 tools in 21 categories, with `search_tools`; toolboxes chosen via env var | 23 MCP resources (e.g. components JSON, nets, board preview PNG) | https://cdn.jsdelivr.net/gh/mixelpixx/KiCAD-MCP-Server@main/README.md [fetched] |
| OpenSCAD MCP, CadQuery MCP | not found (not examined) | | |

Observed pattern: two camps. (a) One "run code" tool plus a screenshot tool (Blender, FreeCAD, bonninr). (b) Dozens to hundreds of typed tools (FreeCAD robust, KiCad). Only build123d-mcp has structured geometry queries (feature inventory, face descriptors, diff between steps).

Reported problems:
- Blender MCP: arbitrary Python without sandbox, no auth on the socket; complex requests time out and must be split; one instance only. Source: https://github.com/ahujasid/blender-mcp [fetched].
- A third-party review (it says its authors did not test the tool) lists: no auto-reconnect, imprecise placement (objects slightly inside or floating), degradation as scenes grow, slow and context-hungry screenshot loop. https://chatforest.com/reviews/blender-mcp-server/ [fetched] (secondary source, treat with care).
- Local models in Unreal via MCP (forum thread, one user's report): 30-35B local models become slow or indecisive with large tool catalogs and prompts; they act before inspecting, loop on retries, claim success when a verifier disagrees. Cutting to 9 tools reduced looping but did not make broad tasks reliable. Suggested: show 2-4 relevant tool groups per request, validate calls before marking done, learn a schema from the validation error. https://forums.unrealengine.com/t/how-are-people-making-local-llms-reliably-control-unreal-engine-5-8-through-mcp/2746458 [fetched] (anecdotal).

## 2. Text-to-CAD: representations and failures

- Text2CAD: DeepCAD sketch-and-extrude sequences, quantized to 8 bits, about 150K training models, annotated by VLM/LLM. Limits: no standard benchmark, data biased to boxes and cylinders, noisy annotations. https://arxiv.org/pdf/2409.17106 [fetched]
- CAD-Recode: chose CadQuery Python code instead of a custom syntax because LLMs already know Python. 1M generated sketch-extrude programs. Chamfer 0.30 vs 3.43 for previous best on DeepCAD; invalid outputs below 1%. Limit: extrusion only, no revolve or fillet. https://arxiv.org/pdf/2412.14042 [fetched] (point cloud to code, not text to code).
- CADCodeVerify: VLM writes 2-5 yes/no questions, answers them on four rendered views, feeds failures back as feedback; two rounds. GPT-4 compile rate 96.5% vs 91.0% baseline (few-shot); the VLM's own answer accuracy is only about 65-68%. Failure modes: structural errors about 48% of cases, logical errors about 18%; distance metrics miss gaps between parts. https://arxiv.org/pdf/2410.05340 [fetched]
- Text2CAD-Bench (CadQuery): invalidity rises from about 15% to 70-90% as complexity grows; sweep, loft and shell cause the failures; the paper does not analyse face/edge references. https://arxiv.org/html/2605.18430v1 [fetched]
- CADSmith (CadQuery, multi-agent): zero-shot 95% execution, mean Chamfer 28.37; with loops 100% and 0.74. Removing the vision check hurt hardest parts most. Validator saw exact kernel measurements (bbox, volume, face/edge/vertex counts, validity) plus three renders. Missed small gaps between parts. https://arxiv.org/html/2603.26512v1 [fetched]
- Query2CAD: search found no page I opened; not verified.
- Zoo/KCL: authors argue text is readable, diff-able, and LLM-friendly. https://zoo.dev/research/introducing-kcl [fetched]. No statement there on topological naming or tags. Faces are addressed via side faces tied to the sketch segment that made them, `START`/`END` of an extrusion, or named tags; the docs say tags are being phased out in favour of variables, and "top/bottom" is ambiguous. https://zoo.dev/docs/kcl-book/sketch_on_face.html [fetched]
- Zoo's own text-to-CAD numbers: not found.

Takeaway: most evidence favours code (CadQuery/Python) as the LLM-facing form because models already know it [fetched, CAD-Recode's argument, not an independent comparison]. Evidence for command sequences is weaker and mostly from fine-tuned models, not general LLMs. No source I found compares code vs command sequences head to head for general LLMs.

## 3. Tool-design guidance

- Anthropic, writing tools for agents: build few tools for real workflows rather than wrapping every endpoint; overlapping tools distract; consistent prefix naming; return high-signal fields, not low-level ids; offer a concise/detailed switch (concise used about a third of tokens in their example); paginate/truncate with hints how to narrow; errors should say the fix or show a correct example; unambiguous parameter names. https://www.anthropic.com/engineering/writing-tools-for-agents [fetched]
- Anthropic, code execution with MCP: up-front tool definitions can cost huge context; progressive disclosure (a `search_tools`) cut one example from 150,000 to 2,000 tokens; intermediate results should stay out of the model's context. https://www.anthropic.com/engineering/code-execution-with-mcp [fetched]
- MCP spec (2025-06-18), tools: optional `outputSchema` and `structuredContent` (serialized JSON should also be in a text block); content may be text, image, resource link; execution failures are returned with `isError: true` (so the model can read them), protocol errors are separate; `listChanged` notification lets the tool list change. https://modelcontextprotocol.io/specification/2025-06-18/server/tools [fetched]
- Elicitation: server asks the user via the client; flat schema of primitives and enums only; accept/decline/cancel; must not ask for sensitive data. https://modelcontextprotocol.io/specification/2025-06-18/client/elicitation [fetched]
- Resources (read-only data by URI), prompts (user-selected templates), sampling (server asks the client's LLM): [memory] from my knowledge of MCP; I did not open those spec pages. KiCad's server does use resources for state (see table).
- No published guidance found specifically for small local models beyond the forum thread above.

## 4. Referring to faces and edges

- FreeCAD: faces named by index (`Face1`); indices get reordered when features change, so references can silently point at the wrong element (the topological naming problem). A fork added persistent element names and links that remap. https://github.com/realthunder/FreeCAD_assembly3/wiki/Topological-Naming [fetched]. Whether FreeCAD 1.0 fixed it: not verified here.
- build123d-mcp: descriptors with ids like `holes:12@<digest>` from `inspect_features`; each must match exactly one face, otherwise rejected; alternative keyword filter (`kind="cylinder", radius=4`) returning all matches. https://pypi.org/project/build123d-mcp/ [fetched]
- KCL: provenance-based (face from sketch line) plus optional tags (see section 2) [fetched].
- CadQuery-style selectors ("top face", "all vertical edges") are what text prompts use [fetched, Text2CAD-Bench]; no paper I opened measures how often models get these wrong. Evidence on "best practice" is therefore indirect.

## 5. Verification loops

- Renders to a VLM help (CADSmith ablation, CADCodeVerify) [fetched], but VLM judgement is imperfect (about 65% question accuracy) and fixed views miss small gaps.
- Exact kernel numbers (bbox, volume, counts, validity) combined with renders worked best in CADSmith [fetched]. build123d-mcp ships the same kind of measurements [fetched].
- Execution/compile errors fed back as text fix most failures cheaply (CADCodeVerify, CADSmith inner loop) [fetched].
- Using a stronger or different model as the judge was chosen in CADSmith to avoid self-confirmation [fetched]; no ablation of that choice seen.
- Local-model anecdote: models claim success against a verifier's verdict; the harness should not trust the model's "done" [fetched, forum, anecdotal].

## What CADaster should do

Support level: STRONG = several independent sources; MEDIUM = one or two sources or indirect; WEAK = my inference.

**Tool list (8 tools)**
1. `cad_command(text)` - run one CADaster text command; the same command language as mouse and scripts. Also accept a list of commands, all-or-nothing. (MEDIUM: matches "few tools" advice and the need for small steps; Blender timeouts show big batches fail.)
2. `cad_help(topic?)` - list command groups, or the syntax and one example of one command. Progressive disclosure instead of a huge schema. (STRONG: Anthropic progressive disclosure; KiCad `search_tools`; Unreal thread.)
3. `cad_state(detail?, root?)` - compact text outline of the model tree: objects, ids, names, bbox, volume. (STRONG: Blender `get_scene_info`, build123d inspect.)
4. `cad_query(what)` - find faces/edges/objects by criteria; returns ids and short descriptors. (MEDIUM: build123d-mcp is the only example.)
5. `cad_measure(a, b?)` - volume, area, bbox, distance, validity, clash check. (STRONG: CADSmith and build123d use kernel numbers.)
6. `cad_view(view?, show?)` - render image, optional multi-view sheet and highlighted ids. (STRONG that renders help; WEAK on the exact view set.)
7. `cad_undo(n?)` / `cad_history()` - step back, list commands run. Native file is the command list, so this is cheap. (MEDIUM; FreeCAD robust exposes undo/redo [fetched].)
8. `drawing_check(sheet)` - report missing dimensions, unlabelled views, overlaps for a drawing. (WEAK: no source found on LLM drawing checking.)
Also expose the command reference and project state as MCP resources, and a few prompts. (WEAK: only KiCad uses resources.) No "execute arbitrary code" tool in the default profile. (MEDIUM: security issues in Blender; the model can still send scripts as ordinary commands. If a script tool is wanted, make it opt-in.)

**Referring to geometry**
- Give every object and feature a short stable name chosen by the model or auto-numbered, never a kernel index. (MEDIUM: FreeCAD's index problem [fetched].)
- Faces and edges are addressed as `feature.role`, for example `base.top`, `hole1.wall`, taken from the feature that created them (as KCL does with sketch lines and START/END), stored in the command file so replays are deterministic. (MEDIUM: KCL provenance; the exact scheme is my design.)
- Fallback: query by property (`face of base, normal +Z, highest`); it must return exactly one match or fail with the candidate list. (MEDIUM: build123d "must match exactly one".)
- Avoid "top/bottom" without a defined frame (KCL docs note ambiguity) [fetched].

**Every tool result should contain**
- ok/error flag via `isError` (STRONG, spec [fetched]).
- One-line summary of what changed ("created extrude 'base', +1 solid, volume 12.4 cm3").
- Ids/names of created or changed items, so the next command can use them (STRONG: Anthropic says ids are needed for follow-ups).
- Compact new-state summary: object count, total bbox, validity (MEDIUM).
- Hints: the next sensible step, or on failure the fix and a correct example (STRONG: Anthropic guidance; build123d `last_error`).
- Size cap with a "narrow your query" note (STRONG).
- Optional `structuredContent` copy in addition to text (MEDIUM, spec).

**Avoid**
- Hundreds of tools or long schemas for small models (STRONG-ish; evidence is mixed: the Unreal thread says fewer tools alone did not make local models reliable, so also keep each result short and give examples).
- Screenshots on every step; they cost context and are slow (MEDIUM: the review and the FreeCAD text-only flag).
- Index-based face names (MEDIUM).
- Trusting a model's "done": run `cad_measure` against stated targets (MEDIUM, anecdotal plus CADSmith).
- Silent defaults: a command with all-default arguments that does nothing (WEAK, one forum comment).
- Non-idempotent surprises: repeating a command should either be rejected with a message or be provably the same. (WEAK for evidence; reasonable from the FreeCAD note that after a timeout the code may still have run [fetched].)

**Not found / not verified**: head-to-head comparison of code vs command sequences for general LLMs; Query2CAD; Zoo text-to-CAD results; OpenSCAD and CadQuery MCP servers; MCP sampling/prompts pages; what FreeCAD 1.0 changed about naming; any benchmark of small local models on CAD tool use.

## Supervisor check (2026-12-20)

Re-checked by opening the sources again:
- Blender MCP README: 13 tools, `look` and `get_scene_info` among them, the warnings about arbitrary code and the open socket: as reported.
- arXiv 2603.26512 (CADSmith): title, authors and the numbers (95 % to 100 % execution, Chamfer 28.37 to 0.74; the judge gets kernel measurements and three renders): as reported.

What matters for CADaster:
- HIGH, and a weakness of ours. References by index are the known failure. Our commands name rows by their number (`pick 4`, `delete 2`, `place ... 6 8`) and faces by coordinates (`sketch add` with twelve numbers). That replays exactly, but one inserted row shifts every later number. Before MCP: commands must take names (of parts, sketches, faces made by a sketch), numbers only as a short form for the mouse.
- HIGH. Few tools: `cad_command`, `cad_help`, `cad_state`, `cad_measure`, `cad_view`. The single text command door exists already; every answer already carries volume and face count.
- MEDIUM. Screenshots only on request (we have `shot`), kernel numbers always.
- NO EVIDENCE EITHER WAY. Whether a small local model works better with our commands or with code: nobody has measured it. The "code is best" result is for CadQuery with large models. This needs our own test with a real local model; reading more will not answer it.
- `drawing_check` has no source at all; it is ours to invent.
