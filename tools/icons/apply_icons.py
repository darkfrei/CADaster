# gives every ribbon action the icon of its own id (or the alias below) when that picture is drawn
import re, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import importlib, reg
for m in ['g_tree', 'g_file', 'g_sketch', 'g_solid', 'g_sheet', 'g_std', 'g_ui', 'g_fix']:
    importlib.import_module(m)
drawn = {t for g, ts in reg.GROUPS for t, _, _ in ts}
ALIAS = {
    "sheet.flange": "sheet.flange_l",
    "sketch.extrude": "model.extrude", "sketch.revolve": "model.revolve", "sketch.section": "view.section",
    "new.part": "tree.part", "new.assembly": "tree.assembly", "new.standard": "tree.part_standard",
    "plane.xy": "plane.xy", "view.corner": "view.corner", "view.fit": "view.fit",
    "model.extrude": "model.extrude", "detail.holes": "detail.holes",
}
root = "/home/claude/work/app-icons/crates/app/src/"
files = [root + "ribbon_core.rs", root + "addons/sheet/ribbon.rs"]
pat = re.compile(r'(Action::new\(\s*"([^"]+)",\s*"[^"]*",\s*")([^"]*)(")', re.S)
log = []
for f in files:
    s = open(f).read()
    def rep(m):
        aid, old = m.group(2), m.group(3)
        want = ALIAS.get(aid, aid)
        if want in drawn:
            log.append((aid, old, want))
            return m.group(1) + want + m.group(4)
        return m.group(0)
    s = pat.sub(rep, s)
    # the default row with its own icon
    s = s.replace('"Mirror copy",\n        "perp",', '"Mirror copy",\n        "combine.mirror_copy",') if "combine.mirror_copy" in drawn else s
    open(f, "w").write(s)
for l in log:
    print("%-20s %-10s -> %s" % l)
