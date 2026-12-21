# reads and writes icons_set.txt and icons_roles.txt of the working copy
import re
from shapely.geometry import Polygon, LineString, Point

REPO = "/home/claude/work/app-icons3/crates/app/src/"
SET = REPO + "icons_set.txt"
ROLES = REPO + "icons_roles.txt"
OLD24 = ["select", "line", "rect", "circle", "parallel", "perp", "angle", "grid", "snap", "hex", "measure", "move", "section", "chamfer", "sheet", "revolve", "extrude", "sketch", "cube", "assembly", "front", "undo", "clear", "save"]


def parse_strokes(body):
    out = []
    for st in body.split(";"):
        pts = []
        for p in st.split():
            x, y = p.split(",")
            pts.append((float(x), float(y)))
        if len(pts) >= 2:
            out.append(pts)
    return out


class Files:
    def __init__(self):
        self.lines = open(SET).read().splitlines()
        self.roles_lines = open(ROLES).read().splitlines()

    # ---- set
    def pictures(self):
        d = {}
        for l in self.lines:
            if l.startswith("I "):
                name, body = (l[2:].split(" ", 1) + [""])[:2]
                d[name] = body
        return d

    def things(self):
        return [l[2:].strip() for l in self.lines if l.startswith("T ")]

    def groups(self):
        return [l[2:].strip() for l in self.lines if l.startswith("G ")]

    def variants(self, tid):
        pics = self.pictures()
        out = []
        for c in "abcdefghijklmnopqrstuvwxyz":
            if f"{tid}.{c}" in pics:
                out.append(f"{tid}.{c}")
            else:
                break
        return out

    def next_letter(self, tid):
        return "abcdefghijklmnopqrstuvwxyz"[len(self.variants(tid))]

    def set_picture(self, name, body):
        for i, l in enumerate(self.lines):
            if l.startswith(f"I {name} "):
                self.lines[i] = f"I {name} {body}"
                return
        raise KeyError(name)

    def add_picture_after_thing(self, tid, name, body):
        # after the last I line of tid or its variants
        last = None
        for i, l in enumerate(self.lines):
            if l.startswith("I "):
                n = l[2:].split(" ", 1)[0]
                if n == tid or (n.startswith(tid + ".") and len(n) == len(tid) + 2):
                    last = i
        self.lines.insert(last + 1, f"I {name} {body}")

    def add_thing(self, group, tid, bodies):
        """bodies: [main, a, b ...]"""
        if group not in self.groups():
            self.lines.append(f"G {group}")
        # the end of the group
        gi = self.lines.index(f"G {group}")
        end = len(self.lines)
        for j in range(gi + 1, len(self.lines)):
            if self.lines[j].startswith("G "):
                end = j
                break
        new = [f"T {tid}", f"I {tid} {bodies[0]}"] + [f"I {tid}.{'abcdefghijklmnopqrstuvwxyz'[k]} {b}" for k, b in enumerate(bodies[1:])]
        self.lines[end:end] = new

    # ---- roles
    def roles(self):
        d = {}
        for l in self.roles_lines:
            t = l.strip()
            if not t or t.startswith("#"):
                continue
            name, rest = (t.split(None, 1) + [""])[:2]
            d[name] = rest.split()
        return d

    def set_roles(self, name, tokens, after=None):
        text = f"{name} {' '.join(tokens)}"
        for i, l in enumerate(self.roles_lines):
            t = l.strip()
            if t and not t.startswith("#") and t.split()[0] == name:
                self.roles_lines[i] = text
                return
        # insert after `after` (or its variants), else at the end
        if after:
            last = None
            for i, l in enumerate(self.roles_lines):
                t = l.strip()
                if t and not t.startswith("#"):
                    n = t.split()[0]
                    if n == after or (n.startswith(after + ".") and len(n) == len(after) + 2):
                        last = i
            if last is not None:
                self.roles_lines.insert(last + 1, text)
                return
        self.roles_lines.append(text)

    def save(self):
        open(SET, "w").write("\n".join(self.lines) + "\n")
        open(ROLES, "w").write("\n".join(self.roles_lines) + "\n")


def spread(tokens, n):
    return [tokens[i] if i < len(tokens) else (tokens[-1] if tokens else "l") for i in range(n)]


def inherited(main_strokes, main_tokens, var_strokes):
    """the tokens a variant gets by the rule of icons.rs (identical stroke, else first role, no fill)"""
    own = spread(main_tokens, len(main_strokes))
    first = main_tokens[0][0] if main_tokens else "l"
    out = []
    for s in var_strokes:
        if s in main_strokes:
            out.append(own[main_strokes.index(s)])
        else:
            out.append(first)
    return out


def _dist(s, m):
    ls = LineString(m) if len(m) >= 2 else None
    if ls is None:
        return 99
    return sum(ls.distance(Point(p)) for p in s) / len(s)


def guessed(main_strokes, main_tokens, var_strokes):
    """better tokens for a variant: an identical stroke keeps its token; a stroke close to a
    stroke of the thing takes its role (and its fill when both are closed); a closed stroke
    that holds no other stroke is filled with the light colour of its role"""
    own = spread(main_tokens, len(main_strokes))
    first = main_tokens[0][0] if main_tokens else "l"
    out = []
    for k, s in enumerate(var_strokes):
        if s in main_strokes:
            out.append(own[main_strokes.index(s)])
            continue
        best, bd = None, 99
        for j, m in enumerate(main_strokes):
            d = (_dist(s, m) + _dist(m, s)) / 2
            if d < bd:
                best, bd = j, d
        closed = len(s) >= 4 and abs(s[0][0] - s[-1][0]) < 1e-6 and abs(s[0][1] - s[-1][1]) < 1e-6
        if best is not None and bd < 1.6:
            t = own[best]
            role = t[0]
            marks = t[1:]
            if not closed:
                marks = "*" if "*" in marks else ""
            out.append(role + marks)
            continue
        role = first
        if closed:
            try:
                pg = Polygon(s)
                holds = any(pg.contains(Point(p)) for j, o in enumerate(var_strokes) if j != k for p in o)
                if pg.is_valid and pg.area > 6 and not holds:
                    out.append(role + "+")
                    continue
            except Exception:
                pass
        out.append(role)
    return out
