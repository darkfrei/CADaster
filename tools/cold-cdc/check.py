"""check.py <cadaster> <answer.txt> <empty folder>: runs the 12 scripts of an answer and compares what they made (volume, box, words).
A script is right when it runs at the first try and its bodies are those that were asked for."""
import math, os, re, subprocess, sys
cad, answer, out = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3]
os.makedirs(out, exist_ok=True)
pi = math.pi
# (number of shown bodies, volume of all of them or None, size of the box of all or None, words in the output, share the volume may be off)
WANT = {
    1: (1, 24000, (80, 50, 6), [], 1e-4), 2: (1, 48000 - pi * 16 * 2, (100, 60, 8), [], 1e-4),
    3: (1, (1200 - (4 - pi) * 9) * 20, (40, 30, 20), [], 1e-4), 4: (1, None, (None, None, 140), [], 0),
    5: (2, None, None, [], 0), 6: (1, (pi * (3600 - 400) - 6 * pi * 25) * 12, (120, 120, 12), [], 1e-4),
    7: (5, 5 * pi * 9 * 20, (None, None, 20), [], 1e-4), 8: (1, 60 * 20 * 10 * 15, (100, 60, 50), [], 1e-4),
    9: (1, None, (76, 76, 10), [], 0), 10: (1, 60 * 40 * 30 - 56 * 36 * 28, (60, 40, 30), [], 1e-4),
    11: (1, 54000 - 6 * (pi * 6.25 * 10 + pi * 2.5 / 3 * (25 + 12.5 + 6.25) - pi * 6.25 * 2.5), (90, 60, 10), [], 1e-3),
    12: (1, pi * (225 - 100) * 50, None, ["heavy"], 1e-4),
}
text = open(answer).read()
blocks = {int(n): code for n, code in re.findall(r"###\s*(\d+)[^\n]*\n+```(?:lua)?\n(.*?)```", text, re.S)}
probe = '\nlocal b = measure:box { all = true }\nprint("BOX", b.size[1], b.size[2], b.size[3])'
right = 0
for n, (count, volume, size, words, share) in WANT.items():
    folder = os.path.join(out, str(n)); os.makedirs(folder, exist_ok=True)
    if n not in blocks:
        print(n, "NO SCRIPT"); continue
    file = os.path.join(folder, "t.cdc"); open(file, "w").write(blocks[n] + probe)
    r = subprocess.run([cad, "--open", file, "--run", "list"], capture_output=True, text=True, timeout=300, cwd=folder)
    if r.returncode:
        print(n, "REFUSED", (r.stderr.strip().splitlines() or ["?"])[0][:400]); continue
    parts = [l for l in r.stdout.splitlines() if re.search(r'": (part|instance|member)', l) and "hidden" not in l and "cutting tool" not in l]
    vol = sum(float(m) for l in parts for m in re.findall(r"(?:volume )?([\d.]+) mm3", l)[:1])
    box = [float(x) for l in r.stdout.splitlines() if l.startswith("BOX") for x in l.split()[1:]]
    bad = []
    if volume is not None and n != 7 and abs(vol - volume) > share * volume: bad.append(f"volume {vol:.1f}, wanted {volume:.1f}")
    if size: bad += [f"size {box}, wanted {size}" for a, b in zip(box, size) if b is not None and abs(a - b) > 0.6][:1]
    if n == 7 and not ("5 members" in r.stdout or len(parts) >= 5 or "count 5" in r.stdout or "5 x" in r.stdout): bad.append("not five pegs")
    if n not in (5, 7) and len(parts) != count: bad.append(f"{len(parts)} bodies, wanted {count}")
    if n == 5 and len(parts) < 2: bad.append("not two parts")
    bad += [f'"{w}" was not printed' for w in words if w not in r.stdout]
    if n == 12 and not os.path.exists(os.path.join(folder, "tube.step")): bad.append("no tube.step")
    if bad: print(n, "WRONG", "; ".join(bad))
    else: right += 1; print(n, "right")
print(f"{right} of 12 right at the first try")
