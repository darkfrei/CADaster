GROUPS = []
def group(name):
    GROUPS.append((name, []))
def thing(tid, pick, **variants):
    """variants: A=strokes, B=strokes ...; pick: the letter used as <id>"""
    vs = {k.upper(): v for k, v in variants.items()}
    assert pick.upper() in vs, tid
    for g, ts in GROUPS:
        for k, (t, _, _) in enumerate(ts):
            if t == tid:          # a later file redraws a thing in its place
                ts[k] = (tid, pick.upper(), vs)
                return
    GROUPS[-1][1].append((tid, pick.upper(), vs))
