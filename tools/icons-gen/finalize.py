# writes out/icons-new.txt from the lists apply.py left in the scratch folder
import sys
sys.path.insert(0, "/home/claude/work/icons3-scratch/gen")
import writer

S = "/home/claude/work/icons3-scratch/"
OUT = "/home/claude/work/app-icons3/out/"
f = writer.Files()
new = [l for l in open(S + "list_new.txt").read().split() if l]
red = [l for l in open(S + "list_redraw.txt").read().split() if l]
mine = [l for l in open(S + "list_mine.txt").read().split() if l]
orig = writer.Files.__new__(writer.Files)
orig.lines = open(S + "orig/icons_set.txt").read().splitlines()
orig.roles_lines = open(S + "orig/icons_roles.txt").read().splitlines()
old_roles = orig.roles()
now_roles = f.roles()
guessed = ["combine.cut", "combine.fuse", "combine.common", "model.place", "std.stud", "sheet.clashes", "sys.mcp"]
var_lines = sorted(k for k in now_roles if k not in old_roles and k.rsplit(".", 1)[0] in f.things() and len(k.rsplit(".", 1)[1]) == 1)
changed_things = sorted(k for k in now_roles if k in old_roles and now_roles[k] != old_roles[k] and k not in red)
L = []
L.append("CADaster icons: what changed in this round (icons_set.txt, icons_roles.txt)")
L.append("")
L.append(f"NEW things ({len(new)}); each with its variants (<id>.a ...: another idea to choose from):")
for t in new:
    L.append(f"  {t}  [{', '.join(f.variants(t))}]")
L.append("")
L.append(f"REDRAWN things ({len(red)}): the id keeps its name; the drawing of 0.0.44 stays as a variant when no variant held it already; a new idea is added as the last variant where named:")
for t in red:
    extra = [v for v in mine if v.rsplit('.', 1)[0] == t]
    L.append(f"  {t}" + (f"  [new idea: {', '.join(extra)}]" if extra else ""))
L.append("")
L.append("ROLES CORRECTED (the guesses of 0.0.44, now redrawn with roles that follow section 9 of docs/spec-ribbon-direct.md):")
for t in guessed:
    L.append(f"  {t}")
for t in changed_things:
    L.append(f"  {t}  (roles only)")
L.append("")
L.append(f"VARIANTS that got their OWN roles line ({len(var_lines)}): before, a variant whose strokes differ from its thing was drawn in one colour without fill; now each has explicit tokens (old variants: guessed from the nearest stroke of their thing; new ones: from their drawing). tree.part.b keeps the plain rule (a test pins it).")
row = []
for v in var_lines:
    row.append(v)
    if len(row) == 6:
        L.append("  " + "  ".join(row))
        row = []
if row:
    L.append("  " + "  ".join(row))
open(OUT + "icons-new.txt", "w").write("\n".join(L) + "\n")
print(len(new), len(red), len(var_lines), len(changed_things))
