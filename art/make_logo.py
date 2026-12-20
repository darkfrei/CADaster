# draws the CADaster mark: a hexagonal letter C as a solid, with a measure line.
# writes logo.svg (with the name), mark.svg (the sign alone) and icon-64.rgba for the window
import math
R, r = 100.0, 72.0
k = math.sqrt(3) / 2
gap = r - 0.5 * R
front = [(k*R, -R/2), (0, -R), (-k*R, -R/2), (-k*R, R/2), (0, R), (k*R, R/2), (k*R, gap),
         (0, r), (-k*r, r/2), (-k*r, -r/2), (0, -r), (k*R, -gap)]
D = (-22.0, -28.0)
back = [(x + D[0], y + D[1]) for x, y in front]
WHITE, GREY, BG = "#f4f6f8", "#8b939c", "#1b1f24"
# four colors of about the same lightness, so none of them shouts
BLUE, SKY, CORAL, DEEP, CYAN = "#4a84e8", "#36b4e6", "#e2805c", "#2f5fb8", "#3dbd8a"

def shapes():
    out = []  # (kind, points, color, width, fill)
    # only the walls that are seen: their outward side looks along D
    area = sum(front[i][0]*front[(i+1) % 12][1] - front[(i+1) % 12][0]*front[i][1] for i in range(12))
    sign = 1 if area > 0 else -1
    for i in range(12):
        p, q = front[i], front[(i+1) % 12]
        n = ((q[1]-p[1])*sign, -(q[0]-p[0])*sign)
        if n[0]*D[0] + n[1]*D[1] > 1e-9:
            l = (n[0]**2 + n[1]**2) ** 0.5
            inner = 6 <= i <= 10
            color = DEEP if inner else (CORAL if n[0]/l < -0.9 else SKY)
            out.append(("poly", [p, q, back[(i+1) % 12], back[i]], WHITE, 4.0, color))
    out.append(("poly", front, WHITE, 4.0, BLUE))
    # the measure line along the upper right side, pushed outward
    n = (0.5, -k)                       # outward normal of that side
    a = (0 + D[0] + n[0]*26, -R + D[1] + n[1]*26)
    b = (k*R + D[0] + n[0]*26, -R/2 + D[1] + n[1]*26)
    out.append(("line", [a, b], CYAN, 3.0, None))
    d = ((b[0]-a[0])/100.0, (b[1]-a[1])/100.0)
    for p, s in ((a, 1), (b, -1)):
        tip = [(p[0] + s*d[0]*14 + n[0]*6, p[1] + s*d[1]*14 + n[1]*6), p, (p[0] + s*d[0]*14 - n[0]*6, p[1] + s*d[1]*14 - n[1]*6)]
        out.append(("open", tip, CYAN, 3.0, None))
    for p in ((0 + D[0], -R + D[1]), (k*R + D[0], -R/2 + D[1])):
        out.append(("line", [(p[0] + n[0]*8, p[1] + n[1]*8), (p[0] + n[0]*38, p[1] + n[1]*38)], GREY, 2.0, None))
    return out

def svg(with_name):
    w, h = 360, (440 if with_name else 340)
    s = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">',
         f'<rect width="{w}" height="{h}" fill="{BG}"/>', '<g transform="translate(192 204)" stroke-linejoin="round" stroke-linecap="round">']
    for kind, pts, color, width, fill in shapes():
        p = " ".join(f"{x:.1f},{y:.1f}" for x, y in pts)
        tag = "polygon" if kind == "poly" else "polyline"
        s.append(f'<{tag} points="{p}" fill="{fill or "none"}" stroke="{color}" stroke-width="{width}"/>')
    s.append('</g>')
    if with_name:
        s.append(f'<text x="180" y="405" text-anchor="middle" font-family="Segoe UI, Helvetica, Arial, sans-serif" font-size="58">'
                 f'<tspan fill="{WHITE}" font-weight="700">CAD</tspan><tspan fill="{SKY}" font-weight="400">aster</tspan></text>')
    s.append('</svg>')
    return "\n".join(s)

open("logo.svg", "w").write(svg(True))
open("mark.svg", "w").write(svg(False))

from PIL import Image, ImageDraw
def raster(size, name=None):
    S = 8
    img = Image.new("RGBA", (size*S, size*S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    f = size * S / 300.0
    at = lambda p: ((p[0] + 158) * f, (p[1] + 176) * f)
    for kind, pts, color, width, fill in shapes():
        q = [at(p) for p in pts]
        wpx = max(1, int(width * f * 1.6))
        if kind == "poly":
            if fill: d.polygon(q, fill=fill)
            d.line(q + [q[0]], fill=color, width=wpx, joint="curve")
        else:
            d.line(q, fill=color, width=wpx, joint="curve")
    return img.resize((size, size), Image.LANCZOS)
raster(64).save("icon-64.png"); open("icon-64.rgba", "wb").write(raster(64).tobytes())
raster(512).save("mark-512.png")
