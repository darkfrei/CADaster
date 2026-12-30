Changed files of tools/icons. Lay them over a copy of tools/icons; the other g_*.py are unchanged and not handed in.

build.py    changed: lays the pictures of g_menu.py and g_next.py over everything else; new mode --over (below).
g_menu.py   new: the eight menu pictures of part 1, with their role lines.
g_next.py   new: the thirty pictures of part 1b, with their role lines.
shapes.py   new: shared shapes (cubes, bands, arrow heads); needs the Python package shapely.

WARNING. A plain full build (python3 build.py <out>) does NOT give the set of today, with or without
these files: unchanged tools/icons gives 1383 lines, the tree's icons_set.txt has 1956. tools/icons-gen
(tried on a copy) gives 1876: 48 pictures of the tree missing, 6 different. Do not write its output over
crates/app/src/icons_set.txt. Without an argument build.py also still writes to an old default path.

To rebuild, keeping the set of today and replacing only the 38 pictures:
  python3 build.py <set out> --over <icons_set.txt> <icons_roles.txt> <roles out> --ways <icons_ways.txt> <ways out>
The way.* pictures live in icons_ways.txt, hence --ways.
