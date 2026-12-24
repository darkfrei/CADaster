#!/usr/bin/env python3
# stl_shape.py a.stl ...: how well shaped the triangles of binary STL files are (aspect: longest side by its height, 1 = equilateral)
# stl_shape.py --draw out.png "title" a.stl [b.stl]: the mesh as lines, from the side and from below, files side by side
import sys
import numpy as np


def read(path):
    raw = open(path, 'rb').read()
    n = int.from_bytes(raw[80:84], 'little')
    t = np.dtype([('n', '<f4', 3), ('p', '<f4', (3, 3)), ('a', '<u2')])
    return np.frombuffer(raw, t, n, 84)['p'].astype(float), len(raw)


def shape(path):
    p, size = read(path)
    q, own = np.unique(p.reshape(-1, 3) + 0.0, axis=0, return_inverse=True)
    t = own.reshape(-1, 3)
    e = p[:, [1, 2, 0]] - p
    l = np.linalg.norm(e, axis=2)
    area = np.linalg.norm(np.cross(e[:, 0], e[:, 1]), axis=1) / 2
    a = l.max(1) ** 2 * np.sqrt(3) / 4 / np.maximum(area, 1e-300)
    walk = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]])
    code, back = walk[:, 0] * len(q) + walk[:, 1], walk[:, 1] * len(q) + walk[:, 0]
    closed = len(np.unique(code)) == len(code) and np.array_equal(np.sort(code), np.sort(back))
    vol = np.einsum('ij,ij->i', p[:, 0], np.cross(p[:, 1], p[:, 2])).sum() / 6
    return dict(tri=len(p), closed=bool(closed), med=np.median(a), p99=np.percentile(a, 99), max=a.max(), lo=l.min(), hi=l.max(), at=int(np.bincount(t.ravel()).max()), area=area.min(), vol=vol, mb=size / 1e6)


def draw(out, title, files):
    from PIL import Image, ImageDraw, ImageFont
    side, gap, k = 900, 40, 2
    img = Image.new('RGB', ((side + gap) * len(files) * k, (side + 760) * k), 'white')
    d = ImageDraw.Draw(img)
    try:
        font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 22 * k)
    except OSError:
        font = None
    for i, f in enumerate(files):
        p, _ = read(f)
        n = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
        s = shape(f)
        lo, hi = p.reshape(-1, 3).min(0), p.reshape(-1, 3).max(0)
        left = i * (side + gap) * k
        d.text((left + 20 * k, 8 * k), f"{title}: {'before' if i == 0 and len(files) > 1 else 'after'}", fill='black', font=font)
        d.text((left + 20 * k, 38 * k), f"{s['tri']} triangles, aspect median {s['med']:.1f}, 99 % {s['p99']:.1f}, worst {s['max']:.1f}", fill='black', font=font)
        # the side towards -Y, then the foot from below
        scale = min((side - 40) / (hi[0] - lo[0]), (side - 60) / (hi[2] - lo[2])) * k
        cx = left + side * k / 2 - (hi[0] + lo[0]) / 2 * scale
        for t in p[n[:, 1] < 0]:
            d.polygon([(cx + x * scale, (side + 60) * k - (z - lo[2]) * scale) for x, _, z in t], outline=(30, 60, 120))
        foot = p[np.abs(p[:, :, 2]).max(1) < 1e-6]
        r = np.abs(foot[:, :, :2]).max()
        scale = 330 / r * k
        for t in foot:
            d.polygon([(left + side * k / 2 + x * scale, (side + 410) * k + y * scale) for x, y, _ in t], outline=(150, 50, 30))
    img.resize((img.width // k, img.height // k), Image.LANCZOS).save(out)


if __name__ == '__main__':
    if sys.argv[1] == '--draw':
        draw(sys.argv[2], sys.argv[3], sys.argv[4:])
    else:
        for f in sys.argv[1:]:
            s = shape(f)
            print(f"{f.split('/')[-1]:44} {s['tri']:7} {'closed' if s['closed'] else 'OPEN'} aspect {s['med']:.2f} {s['p99']:.2f} {s['max']:.2f} edges {s['lo']:.3f}..{s['hi']:.2f} at a point {s['at']} least area {s['area']:.2e} volume {s['vol']:.1f} {s['mb']:.2f} MB")
