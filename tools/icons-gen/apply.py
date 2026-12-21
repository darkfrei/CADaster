# builds the two text files from the originals plus every definition; prints the lists
import shutil, sys, importlib
sys.path.insert(0, "/home/claude/work/icons3-scratch/gen")
import lib, writer

ORIG = "/home/claude/work/icons3-scratch/orig/"
REG = []
ROLEFIX = {}


def N(tid, group, *draws):
    REG.append((tid, group, "new", draws))


def R(tid, *draws):
    REG.append((tid, None, "redraw", draws))


def ROLE(tid, tokens):
    ROLEFIX[tid] = tokens.split()


MODULES = ["d_new_draw", "d_model", "d_struct", "d_view", "d_util", "d_sheet", "d_redraw"]


def main(only=None):
    shutil.copy(ORIG + "icons_set.txt", writer.SET)
    shutil.copy(ORIG + "icons_roles.txt", writer.ROLES)
    for m in MODULES:
        try:
            mod = importlib.import_module(m)
        except ModuleNotFoundError as e:
            if e.name == m:
                continue
            raise
        mod.define(N, R, ROLE)
    f = writer.Files()
    pics = {k: writer.parse_strokes(v) for k, v in f.pictures().items()}
    roles = f.roles()
    things = f.things()
    redraw_ids = {t for t, _, m, _ in REG if m == "redraw"}
    new_ids = [t for t, _, m, _ in REG if m == "new"]
    for t, _, m, _ in REG:
        if m == "redraw" and t not in things:
            raise SystemExit(f"redraw of unknown {t}")
        if m == "new" and t in things:
            raise SystemExit(f"new {t} exists already")
    seen = set()
    for t, *_ in REG:
        if t in seen:
            raise SystemExit(f"{t} defined twice")
        seen.add(t)
    variant_fixed = []
    # 1. every existing variant that differs from its thing: explicit roles (old thing as the base)
    for t in things:
        base, toks = pics[t], roles.get(t, ["l"])
        if t in ROLEFIX:
            toks = ROLEFIX[t]
        for v in f.variants(t):
            if v == "tree.part.b":
                continue  # the test keeps this one on the plain rule
            vs = pics[v]
            want = writer.guessed(base, toks, vs) if vs != base else writer.spread(toks, len(base))
            if t in redraw_ids or want != writer.inherited(base, toks, vs) or t in ROLEFIX:
                f.set_roles(v, want, after=t)
                variant_fixed.append(v)
    # 2. role corrections of things that keep their drawing
    for t, toks in ROLEFIX.items():
        if t in redraw_ids:
            continue
        f.set_roles(t, toks)
    # 3. redraws
    added_variants = []
    mine = []
    for t, _, m, draws in REG:
        if m != "redraw":
            continue
        old_body = f.pictures()[t]
        old_strokes = writer.parse_strokes(old_body)
        old_toks = ROLEFIX.get(t, roles.get(t, ["l"]))
        keep = not any(pics[v] == old_strokes for v in f.variants(t))
        st, tk = lib.compile_items(draws[0])
        f.set_picture(t, lib.stroke_text(st))
        f.set_roles(t, [lib.tokens_text(tk)])
        if keep:
            n = f"{t}.{f.next_letter(t)}"
            f.add_picture_after_thing(t, n, old_body)
            f.set_roles(n, writer.spread(old_toks, len(old_strokes)), after=t)
            added_variants.append(n)
        for d in draws[1:]:
            st, tk = lib.compile_items(d)
            n = f"{t}.{f.next_letter(t)}"
            mine.append(n)
            f.add_picture_after_thing(t, n, lib.stroke_text(st))
            f.set_roles(n, [lib.tokens_text(tk)], after=t)
            added_variants.append(n)
    # 4. new things
    for t, g, m, draws in REG:
        if m != "new":
            continue
        bodies, toks = [], []
        for d in draws:
            st, tk = lib.compile_items(d)
            bodies.append(lib.stroke_text(st))
            toks.append(lib.tokens_text(tk))
        f.add_thing(g, t, bodies)
        f.set_roles(t, [toks[0]])
        for k, tt in enumerate(toks[1:]):
            f.set_roles(f"{t}.{'abcdefghijklmnopqrstuvwxyz'[k]}", [tt], after=t)
    f.save()
    corrected = [t for t in ROLEFIX if t not in redraw_ids]
    out = "/home/claude/work/icons3-scratch/"
    open(out + "list_new.txt", "w").write("\n".join(new_ids))
    open(out + "list_redraw.txt", "w").write("\n".join(t for t, _, m, _ in REG if m == "redraw"))
    open(out + "list_rolefix.txt", "w").write("\n".join(corrected))
    mm = []
    for t, _, m, d in REG:
        mm.append(t)
        if m == "new":
            mm += f.variants(t)
        else:
            mm += [v for v in mine if v.rsplit(".", 1)[0] == t]
    open(out + "list_mine.txt", "w").write("\n".join(mm))
    allv = []
    for t, _, m, d in REG:
        allv.append(t)
        allv += f.variants(t)
    open(out + "list_all_touched.txt", "w").write("\n".join(allv))
    nvar = sum(len(f.variants(t)) for t, _, m, _ in REG if m == "new")
    print(f"new things {len(new_ids)} (+{nvar} variants), redrawn {len(redraw_ids)} (+{len(added_variants)} variants), role-fixed things {len(corrected)}, variants with explicit roles {len(variant_fixed)}")


if __name__ == "__main__":
    main()
