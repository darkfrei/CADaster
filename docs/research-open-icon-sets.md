# Open icon sets for a 24 x 24 stroke-based CAD icon style

Researched 2026-12-21. Goal: reuse existing open icon sets for an MIT OR Apache-2.0 CAD program whose icons are single-colour strokes (polylines) in a 24 x 24 box, no fills.

## Method and limits

- The GitHub API was blocked for this session, so licence files were read from raw.githubusercontent.com (exact URL given for each set). Where a licence file could not be opened, it is marked "not verified".
- Icon names, icon counts and stroke/fill checks come from each set's npm tarball (registry.npmjs.org), unpacked and read, not run.
- "Covered" in section 2 means an icon with a matching name exists in that set. It is a name match only; the icons were not checked visually.
- Icon counts are SVG files in the package folder. They can include variants (fill, weight, aliases) and are not de-duplicated.
- Blocked or unreachable: sources.debian.org (403), GitHub directory listings (403), wiki.freecad.org (bot-protection page), and the repo LICENSE files of Eva and Remix at the paths tried.

## 1. Icon sets: licence, grid, stroke style, size

| Set | Licence (as written) | Licence source | Grid and stroke | Icons (SVG files) | Strokes or fills | Repository |
|---|---|---|---|---|---|---|
| Lucide | ISC License | https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE | 24 x 24, stroke-width 2, round caps and joins | 2,524 in lucide-static icons folder | Strokes (all 2,524 have stroke attributes, fill none) | https://github.com/lucide-icons/lucide |
| Feather | The MIT License (MIT) | https://raw.githubusercontent.com/feathericons/feather/main/LICENSE | 24 x 24, stroke-width 2 | 287 | Strokes (287 of 287) | https://github.com/feathericons/feather |
| Tabler Icons | MIT License | https://raw.githubusercontent.com/tabler/tabler-icons/main/LICENSE | 24 x 24, stroke-width 2 | 5,719 outline (1,376 filled) | Strokes in the outline set | https://github.com/tabler/tabler-icons |
| Heroicons (outline) | MIT License | https://raw.githubusercontent.com/tailwindlabs/heroicons/master/LICENSE | 24 x 24, stroke-width 1.5 | 324 outline | Strokes | https://github.com/tailwindlabs/heroicons |
| Phosphor (regular, thin) | MIT License | https://raw.githubusercontent.com/phosphor-icons/core/main/LICENSE | viewBox 0 0 256 256 (not 24 x 24) | 1,512 per weight | Filled outline shapes, no stroke attribute | https://github.com/phosphor-icons/core |
| Iconoir (regular) | MIT License | https://raw.githubusercontent.com/iconoir-icons/iconoir/main/LICENSE | 24 x 24, stroke-width 1.5 | 1,383 | Mostly strokes (1,380 of 1,383 have stroke); some small filled dots | https://github.com/iconoir-icons/iconoir |
| Remix Icon (line) | Remix Icon License v1.0 (npm metadata says Apache-2.0; the packaged file says v1.0) | Packaged file in https://registry.npmjs.org/remixicon/-/remixicon-4.9.1.tgz (LICENSE not opened in the repo) | 24 x 24 viewBox | 1,539 "-line" files | Filled shapes | https://github.com/Remix-Design/RemixIcon |
| Material Symbols (outlined) | Apache License 2.0 | https://raw.githubusercontent.com/google/material-design-icons/master/LICENSE | viewBox 0 -960 960 960 (24 dp scaled to 960 units) | 7,898 in outlined folder (includes -fill variants) | Filled shapes | https://github.com/google/material-design-icons |
| Bootstrap Icons | The MIT License (MIT) | https://raw.githubusercontent.com/twbs/icons/main/LICENSE | 16 x 16 | 2,078 | Filled shapes | https://github.com/twbs/icons |
| Carbon (32 px) | Apache License 2.0 | https://raw.githubusercontent.com/carbon-design-system/carbon/main/LICENSE | 32 x 32 (the 24 folder has only 8 files) | 2,779 at 32 | Filled shapes | https://github.com/carbon-design-system/carbon |
| Fluent UI System Icons (regular, 24) | MIT License | https://raw.githubusercontent.com/microsoft/fluentui-system-icons/main/LICENSE | 24 x 24 regular | 2,520 regular 24 | Filled shapes (1 file has a stroke attribute) | https://github.com/microsoft/fluentui-system-icons |
| Eva Icons (outline) | MIT (npm package.json "license": "MIT"); repo LICENSE not verified (404 at master and main) | https://registry.npmjs.org/eva-icons/-/eva-icons-1.1.3.tgz (package.json) | 24 x 24 | 244 outline | Filled shapes | https://github.com/akveo/eva-icons |
| Akar Icons | MIT License (Copyright (c) 2020 Arturo Wibawa) | https://raw.githubusercontent.com/artcoholic/akar-icons/master/LICENSE | 24 x 24, strokeWidth 2 in the React code | 433 (npm package ships React components, no SVG files) | Strokes (by code; not checked on every icon) | https://github.com/artcoholic/akar-icons |
| Majesticons (line) | MIT License (Copyright (c) 2021 Gerrit Halfmann) | https://raw.githubusercontent.com/halfmage/majesticons/main/LICENSE | 24 x 24, stroke-width 2 | 380 line | Strokes | https://github.com/halfmage/majesticons |

### Licence terms that matter for an MIT OR Apache-2.0 program

- Lucide (ISC). The LICENSE says: "Permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted, provided that the above copyright notice and this permission notice appear in all copies." The same file adds: "The following Lucide icons are derived from the Feather project:" followed by a list of icon names (for example move, square, circle, download, upload, lock, link, minus) and an MIT notice "Copyright (c) 2013-present Cole Bemis" for that list. So the Feather-derived icons need that MIT notice kept too.
- MIT sets (Feather, Tabler, Heroicons, Phosphor, Iconoir, Bootstrap, Fluent, Eva, Akar, Majesticons). Tabler's LICENSE says: "The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software." Reuse needs the copyright and permission notice kept, nothing more.
- Apache-2.0 sets (Material Symbols, Carbon). Apache-2.0 section 4(a) requires: "You must give any other recipients of the Work or Derivative Works a copy of this License" (quoted from the Carbon package LICENSE). Modified files must carry notices, and a NOTICE file is needed if one exists.
- Remix Icon License v1.0 (packaged License file). It is not an OSI licence and adds restrictions: section 2.4 says "Attribution to Remix Icon is appreciated but not required." Section 3.2 forbids using the icons "to create, distribute, or sell a competing icon library or icon set", and section 9 says the licence "may be incompatible with licenses that require unrestricted redistribution of assets as standalone products". It also lists brand icon and logo restrictions in sections 3.3 and 4. Verdict: do not use it in an MIT OR Apache-2.0 program without a legal check.

## 2. CAD concepts: icon names per set

Names are the real file names (or component names for Heroicons and Akar). "-" means no name matched the concept. Where a set has several matches for one concept, the shortest name is shown.

| CAD concept | Lucide | Feather | Tabler | Heroicons | Phosphor | Iconoir | Remix | Material Symbols | Bootstrap | Carbon | Fluent | Eva | Akar | Majesticons |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Cube / box | box | box | box | CubeIcon | cube | box | - | box | box | box | box_24_regular | cube-outline | Box | - |
| 3D rotate | move-3d | - | 3d-rotate | - | - | - | - | - | - | - | - | - | - | - |
| Layers | layers | layers | - | - | - | - | - | layers | layers | layers | - | layers-outline | - | - |
| Ruler / measure | ruler | - | ruler | - | ruler | ruler | ruler-line | - | - | ruler | ruler_24_regular | - | - | - |
| Pen / bezier | pen | pen-tool | vector-bezier | - | pen | - | - | - | pen | pen | pen_24_regular | - | - | - |
| Line | minus | minus | line | MinusIcon | minus | minus | line-line | - | line | - | line_24_regular | - | Minus | - |
| Circle | circle | circle | circle | - | circle | circle | circle-line | circle | circle | - | circle_24_regular | - | Circle | - |
| Square | square | square | square | - | square | square | square-line | square | square | - | square_24_regular | square-outline | Square | - |
| Hexagon | hexagon | hexagon | hexagon | - | hexagon | hexagon | hexagon-line | hexagon | hexagon | - | hexagon_24_regular | - | Hexagon | - |
| Polygon | pentagon | - | polygon | - | polygon | pentagon | pentagon-line | pentagon | pentagon | - | - | - | Pentagon | - |
| Crop | crop | crop | crop | - | crop | crop | crop-line | crop | crop | crop | crop_24_regular | crop-outline | - | - |
| Scissors / cut | scissors | scissors | cut | ScissorsIcon | scissors | cut | scissors-line | content_cut | scissors | cut | cut_24_regular | scissors-outline | Cut | - |
| Union | - | - | layers-union | - | union | union | - | - | union | - | - | - | - | - |
| Subtract | - | - | layers-subtract | - | subtract | - | subtract-line | - | subtract | subtract | subtract_24_regular | - | - | - |
| Intersect | - | - | layers-intersect | - | intersect | intersect | - | - | intersect | intersect | - | - | - | - |
| Exclude | - | - | - | - | exclude | exclude | - | - | exclude | - | - | - | - | - |
| Flip / mirror | flip-vertical | - | flip-vertical | - | flip-vertical | flip | flip-horizontal-line | flip | - | - | flip_vertical_24_regular | flip-outline | - | - |
| Copy | copy | copy | copy | - | copy | copy | file-copy-line | content_copy | copy | copy | copy_24_regular | copy-outline | Copy | - |
| Move | move | move | arrows-move | - | - | - | drag-move-line | move | arrows-move | move | arrow_move_24_regular | move-outline | - | - |
| Rotate | rotate-cw | rotate-cw | rotate | - | arrow-clockwise | refresh | refresh-line | refresh | arrow-clockwise | rotate | rotate_right_24_regular | - | ArrowClockwise | - |
| Eye / eye-off | eye | eye | eye | EyeIcon | eye | eye | eye-line | - | eye | - | eye_24_regular | eye-outline | - | eye-line |
| Lock | lock | lock | lock | - | lock | lock | lock-line | lock | lock | - | lock_closed_24_regular | lock-outline | - | lock-line |
| Folder | folder | folder | folder | FolderIcon | folder | folder | folder-line | folder | folder | folder | folder_24_regular | folder-outline | Folder | folder-line |
| Import / export | import | upload | upload | - | export | import | upload-line | upload | upload | export | - | - | Download | - |
| Save | save | save | device-floppy | - | floppy-disk | floppy-disk | save-line | save | save | save | save_24_regular | save-outline | Save | save-line |
| Undo / redo | redo | - | arrow-back-up | - | arrow-u-up-left | redo | arrow-go-back-line | redo | - | redo | arrow_undo_24_regular | undo-outline | - | redo-line |
| Settings | cog | settings | settings | CogIcon | gear | settings | settings-line | settings | gear | settings | settings_24_regular | settings-outline | Gear | - |
| Palette | palette | - | palette | - | palette | palette | palette-line | palette | palette | color-palette | - | color-palette-outline | - | - |
| Grid | grid | grid | grid-3x3 | - | grid-four | - | grid-line | grid_3x3 | grid | grid | grid_24_regular | grid-outline | Grid | - |
| Magnet / snap | magnet | - | magnet | - | magnet | magnet | - | - | magnet | - | - | - | - | - |
| Wrench / nut / screw | nut | - | nut | WrenchIcon | nut | wrench | wrench-line | - | nut | - | wrench_24_regular | - | - | - |
| Drill | drill | - | hammer-drill | - | - | - | - | tools_power_drill | - | - | - | - | - | - |
| Sheet / fold | fold-vertical | - | fold | - | - | - | - | - | file-spreadsheet | - | - | - | - | - |
| Angle | angle | - | angle | - | angle | - | - | - | - | angle | - | - | - | - |
| Axis | axis-3d | - | axis-x | - | - | axes | - | - | - | - | - | - | - | - |
| Section / slice | slice | - | slice | - | - | - | slice-line | - | - | - | - | - | Slice | - |
| Component / group | boxes | package | package | - | package | group | group-line | group | boxes | group | group_24_regular | - | - | - |
| Link (instance) | link | link | link | LinkIcon | link | link | instance-line | link | link | link | link_24_regular | link-outline | - | link-line |
| **Covered (of 38)** | 34 | 21 | 36 | 8 | 31 | 28 | 26 | 23 | 30 | 21 | 24 | 17 | 15 | 6 |


Notes on the matrix:
- Lucide and Feather have no union, subtract, intersect or exclude icons; Lucide has "combine" and "git-merge", which are not exact boolean icons.
- Tabler's "layers-union", "layers-subtract" and "layers-intersect" cover three of the four boolean operations (not exclude).
- Phosphor, Bootstrap and Iconoir have named boolean icons (union, intersect, exclude; Bootstrap also subtract).
- Heroicons is weak for CAD: 8 of 38 concepts by name.
- The "Line" concept matches a plain minus in most sets, not a line-segment icon, so a dedicated line-segment icon may still need drawing.

## 3. Open CAD programs: own icon sets and licences

| Program | Code licence (as written) | Icon licence (as written) | Reuse in MIT OR Apache-2.0 program |
|---|---|---|---|
| FreeCAD | GNU LESSER GENERAL PUBLIC LICENSE Version 2.1 (https://raw.githubusercontent.com/FreeCAD/FreeCAD/main/LICENSE) | not verified (wiki.freecad.org blocked; GitHub icon folder blocked) | not verified |
| Blender | Blender site: "The source code we develop at is default being licensed as GNU GPL Version 2 or later." (https://www.blender.org/about/license/) | Only a forum post (https://devtalk.blender.org/t/license-for-blender-icons/5522) says: "There is no separate license for the icons, so they should be assumed to be GPL licensed." Post date not visible; not an official statement. | no (GPL) |
| LibreCAD | GPLv2: "LibreCAD is free software; you can redistribute it and/or modify it under the terms of the GNU General Public License version 2 (GPLv2)" (https://raw.githubusercontent.com/LibreCAD/LibreCAD/master/LICENSE) | "The SVG icons in `librecad/res/icons` were all released under the CC0 license." (same file) | yes (CC0, no notice needed). Icon list not checked against the concepts. |
| QCAD community edition | "The QCAD 3 source code is open source and distributed under GPL version 3 with optional exceptions." (https://raw.githubusercontent.com/qcad/qcad/master/LICENSE.txt) | "Icons and documentation are distributed under the terms of the 'Creative Commons Attribution 3.0 Unported' license." (same file) | yes with notice (CC BY 3.0 requires attribution). Icon list not checked. |
| OpenSCAD | GPL with a CGAL linking exception (https://raw.githubusercontent.com/openscad/openscad/master/COPYING) | not verified (Debian sources and repo icon paths blocked or not found) | not verified |
| SolveSpace | "GNU GENERAL PUBLIC LICENSE Version 3" (https://raw.githubusercontent.com/solvespace/solvespace/master/COPYING.txt) | not verified | not verified |
| KiCad | "The majority of KiCad's source code is developed and distributed under the terms of the GPLv3 or later." (https://raw.githubusercontent.com/KiCad/kicad-source-mirror/master/LICENSE.README) | "Icons must be licensed as Creative Commons Attribution-ShareAlike (CC-BY-SA) using an embedded license in the SVG file." (https://dev-docs.kicad.org/en/rules-guidelines/icon-design/index.html) | no (share-alike terms do not fit an MIT OR Apache-2.0 program) |

## 4. Summary table

Coverage counts the concepts in section 2 (38) that have a name match in the set. Reuse values follow the licence text above; "not verified" means the licence could not be opened.

| Set | Licence | Reuse in MIT OR Apache-2.0 program | Strokes or fills | CAD concepts covered (of 38, name match) |
|---|---|---|---|---|
| Lucide | ISC | yes with notice (plus Feather MIT notice for the listed icons) | strokes | 34 |
| Feather | MIT | yes with notice | strokes | 21 |
| Tabler Icons | MIT | yes with notice | strokes (outline) | 36 |
| Heroicons (outline) | MIT | yes with notice | strokes | 8 |
| Phosphor | MIT | yes with notice | fills (256 grid) | 31 |
| Iconoir | MIT | yes with notice | strokes (some filled dots) | 28 |
| Remix Icon | Remix Icon License v1.0 (custom) | no, unless legal check | fills | 26 |
| Material Symbols | Apache-2.0 | yes with notice | fills (960 grid) | 23 |
| Bootstrap Icons | MIT | yes with notice | fills (16 grid) | 30 |
| Carbon | Apache-2.0 | yes with notice | fills (32 grid) | 21 |
| Fluent UI System Icons | MIT | yes with notice | fills | 24 |
| Eva Icons | MIT (npm; repo LICENSE not verified) | yes with notice | fills | 17 |
| Akar Icons | MIT | yes with notice | strokes (React code) | 15 |
| Majesticons | MIT | yes with notice | strokes | 6 |
| LibreCAD icons | CC0 | yes | not checked | not checked |
| QCAD icons | CC BY 3.0 | yes with notice (attribution) | not checked | not checked |
| Blender icons | GPL (forum statement only) | no | not checked | not checked |
| FreeCAD icons | not verified | not verified | not checked | not checked |
| OpenSCAD icons | not verified | not verified | not checked | not checked |
| SolveSpace icons | not verified | not verified | not checked | not checked |
| KiCad icons | CC-BY-SA | no | not checked | not checked |

## Five-line summary

1. Best fit: Tabler Icons (MIT; 24 x 24, stroke 2, pure strokes; 36 of 38 CAD concepts by name) and Lucide (ISC; 24 x 24, stroke 2, pure strokes; 34 of 38).
2. Both need their copyright and permission notice kept in copies; Lucide also keeps Feather's MIT notice for the Feather-derived icons it lists.
3. Phosphor, Remix, Material Symbols, Fluent, Carbon, Bootstrap and Eva are fill-based, so they do not match the stroke style; Remix's custom licence also rules it out without legal review.
4. Not verified: the FreeCAD, OpenSCAD and SolveSpace icon licences; Blender's icon licence (only a forum post); the Eva and Remix repo LICENSE files; and LibreCAD's and QCAD's icon lists against the concepts.
5. Blender and KiCad icons cannot go into an MIT OR Apache-2.0 program (GPL and CC-BY-SA respectively); LibreCAD's CC0 icons are the only CAD-program set that is clearly reusable without conditions.
