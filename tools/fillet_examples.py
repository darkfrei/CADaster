# The fillet ladder through the COMMAND: every example, every part, every edge by itself.
#   python3 -I tools/fillet_examples.py [example.cdf ...]        (no names: all of examples/ and examples/sheets/)
# needs the work binary (crates/app: cargo build --profile work). For each edge a process of its own opens the
# example and runs `fillet radius 1 edge <n>`, and where that is too large `fillet radius 0.5 edge <n>`.
# A part of a library is not changed by the program: its copy is taken, each kind of part once.
# Prints one row per example, then the totals and the first refusal of each example.
import collections, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PROGRAM = os.environ.get('CADASTER') or os.path.join(ROOT, 'crates/app/target/work/cadaster')
# from the simplest to the heaviest
FIRST = ['rebuilt-display-cover-button.cdf', 'rebuilt-button-095.cdf', 'rebuilt-button-100.cdf', 'rebuilt-button-105.cdf',
         'rebuilt-display-button-only.cdf', 'rebuilt-cover-ikea.cdf', 'rebuilt-wall-hook.cdf']
LAST = ['screw-shapes.cdf', 'bearing-block.cdf']
# words of the answer -> the kind of the kernel (crates/app/src/fillet.rs, `words`)
KINDS = [('is too large for a short edge', 'NeighbourTooShort'), ('is too large', 'RadiusTooLarge'), ('run smoothly into each other', 'EdgeSmooth'),
         ('screw face (a thread', 'EdgeKind'), ('more than three edges', 'EdgeEndCrowded'), ('that is too small for the fillet to end in', 'EdgeEndCurved'),
         ('runs nearly along the edge', 'EdgeEndSlanted'), ('in a corner', 'EdgesShareVertex'), ('nearly in one plane', 'EdgeAngle'),
         ('stands in the room', 'FilletBlocked'), ('run into each other', 'FilletBlocked'), ('with a small corner', 'EdgeRunsOn'), ('larger than a hollow', 'FilletFolds'),
         ('cannot roll', 'FilletPath'), ('an inner one at another', 'EdgeTurns'), ('cannot be held within', 'FilletTolerance'),
         ('the proof of the body', 'FilletUnproven'), ('off its face', 'EdgeLoose'), ('could not be checked', 'Unsupported')]
SIZE = {'NeighbourTooShort', 'RadiusTooLarge', 'FilletBlocked', 'FilletFolds', 'FilletPath'}


def run(cmds, wait=300):
    try:
        r = subprocess.run([PROGRAM, '--run', '; '.join(cmds)], capture_output=True, text=True, timeout=wait)
        return r.stdout + r.stderr
    except subprocess.TimeoutExpired:
        return 'TIMEOUT'


def lines_of(path):
    with open(path, encoding='utf-8') as f:
        return [t for t in (l.strip() for l in f) if t and not t.startswith('#')]


# the answer to the k-th fillet command from the end: (taken or not, kind, text)
def answer(out, radius, edge):
    head = f'fillet radius {radius} edge {edge} -> '
    said = [l[len(head):] for l in out.splitlines() if l.startswith(head)]
    if not said:
        return False, 'TIMEOUT' if out.endswith('TIMEOUT') else 'NoAnswer', out[-200:]
    text = said[0]
    if not text.startswith('!'):
        return True, 'chain' if 'taken along' in text else 'alone', text
    return False, next((k for w, k in KINDS if w in text), 'Other'), text


def parts_of(base):
    out, seen = run(base + ['list']), set()
    found = []
    for l in out[out.rfind('list -> '):].splitlines():
        m = re.match(r'(?:list -> )?\s*"([^"]+)": part, [\d.]+ mm3', l)
        if not m:
            continue
        std = re.search(r'standard: ([^;]+)', l)
        if std:
            if std.group(1) in seen:
                continue
            seen.add(std.group(1))
        found.append((m.group(1), bool(std)))
    return found


def ladder(path, pool):
    base = lines_of(path)
    n = collections.Counter()
    first = None
    began = time.time()
    for name, std in parts_of(base):
        own = base + ([f'copy row "{name}"'] if std else [f'activate row "{name}"'])
        if std:
            # the copy is the row that is new
            got = re.findall(r'copy row "[^"]+" -> .*?([^\s"][^"\n]*?\.\d+)', run(own))
            rows = set(p for p, _ in parts_all(own)) - set(p for p, _ in parts_all(base))
            own.append(f'activate row "{rows.pop()}"' if rows else f'activate row "{got[0]}"')
        m = re.search(r': (\d+) edges \(mm', run(own + ['edges']))
        if not m:
            print('   ', name, 'no edges:', run(own + ['edges']).strip().splitlines()[-1][:200])
            continue
        jobs = [(k, pool.submit(run, own + [f'fillet radius 1 edge {k}'])) for k in range(int(m.group(1)))]
        for k, j in jobs:
            n['edges'] += 1
            ok, kind, text = answer(j.result(), 1, k)
            if not ok and kind in SIZE:
                small, _, _ = answer(run(own + [f'fillet radius 0.5 edge {k}']), 0.5, k)
                if small:
                    ok, kind = True, 'with 0.5'
            if ok:
                n['taken'] += 1
                n['+' + kind] += 1
            else:
                n[kind] += 1
                if kind != 'EdgeSmooth' and first is None:
                    first = (name, text)
    return n, first, time.time() - began


# all rows with a body, standard or not
def parts_all(base):
    out = run(base + ['list'])
    return [(m, 0) for m in re.findall(r'"([^"]+)": part, [\d.]+ mm3', out[out.rfind('list -> '):])]


def order(p):
    b = os.path.basename(p)
    if b in FIRST:
        return (0, FIRST.index(b), b)
    return (1 if '/sheets/' in p else 3 if b in LAST else 2, 0, b)


def main():
    sys.stdout.reconfigure(line_buffering=True)
    given = sys.argv[1:]
    if not given:
        d = os.path.join(ROOT, 'examples')
        given = sorted([os.path.join(q, f) for q in (d, os.path.join(d, 'sheets')) for f in os.listdir(q) if f.endswith('.cdf')], key=order)
    total, firsts = collections.Counter(), []
    with ThreadPoolExecutor(os.cpu_count() or 2) as pool:
        for path in given:
            n, first, took = ladder(path, pool)
            total += n
            word = ', '.join(f'{k} {v}' for k, v in sorted(n.items()) if k[0].isupper())
            how = ', '.join(f'{k[1:]} {v}' for k, v in sorted(n.items()) if k[0] == '+')
            print(f"{os.path.basename(path)} | edges {n['edges']} | taken {n['taken']} ({how}) | {word or '-'} | {took:.0f} s")
            if first:
                firsts.append((os.path.basename(path), *first))
    print(f"TOTAL | edges {total['edges']} | taken {total['taken']} |", ', '.join(f'{k} {v}' for k, v in sorted(total.items()) if k not in ('edges', 'taken')))
    print('\nThe first refusal of each example (smooth edges are none):')
    for b, name, text in firsts:
        print(f'- {b}, {name}: {text[:260]}')


if __name__ == '__main__':
    main()
