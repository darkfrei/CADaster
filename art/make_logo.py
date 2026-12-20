# the CADaster sign: a hexagonal letter C as a solid in isometric view, with measure marks.
# writes mark.svg (the sign, clear background), mark-body.svg (without the measure marks, for
# small sizes), PNG previews and icon-64.rgba for the window of the program
INK, SKY, CORAL, BLUE, GREEN, AMBER = "#101611", "#4bb3d5", "#de916c", "#5c89ca", "#52a088", "#e8b766"
A, B, C, D, E, F = (565, 130), (100, 395), (100, 925), (565, 1190), (880, 1015), (880, 850)
G, H, I, J = (1015, 395), (1015, 545), (875, 620), (875, 470)
K, K2, L, M, P = (565, 290), (565, 440), (240, 475), (240, 850), (565, 1030)
Q, Q2, R, S = (375, 550), (375, 770), (565, 880), (740, 775)
FACES = [
    (SKY, [A, G, J, K, L, B]),             # top
    (SKY, [G, H, I, J]),                   # end of the upper arm
    (CORAL, [B, L, M, P, D, C]),           # left side
    (BLUE, [L, K, K2, Q, Q2, M]),          # front of the back
    (BLUE, [K, J, I, K2]),                 # front of the upper arm
    (BLUE, [Q2, R, S, F, P, M]),           # top of the lower arm
    (GREEN, [P, F, E, D]),                 # front of the lower arm
]
PANEL = [[(730, 944), (730, 1098)], [(730, 990), (880, 905)], [(730, 1044), (880, 960)]]
MARKS = [[(425, 48), (530, 108)], [(600, 108), (705, 50)], [(1045, 375), (1150, 315)], [(1045, 525), (1150, 468)],
         [(620, 620), (838, 492)], [(908, 835), (1012, 775)], [(908, 995), (1012, 937)], [(875, 1058), (875, 1175)]]
ARROW = [(672, 89), (1093, 331)]
HEADS = [[(712, 92), (672, 89), (694, 122)], [(1053, 328), (1093, 331), (1071, 298)]]

def svg(marks):
    pts = lambda p: " ".join(f"{x},{y}" for x, y in p)
    s = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1250 1250">',
         f'<g transform="translate(0 6)" stroke="{INK}" stroke-linejoin="round" stroke-linecap="round" fill="none">']
    for color, p in FACES:
        s.append(f'<polygon points="{pts(p)}" fill="{color}" stroke-width="20"/>')
    for p in PANEL:
        s.append(f'<polyline points="{pts(p)}" stroke-width="12"/>')
    if marks:
        for p in MARKS:
            s.append(f'<polyline points="{pts(p)}" stroke-width="7"/>')
        s.append(f'<polyline points="{pts(ARROW)}" stroke="{AMBER}" stroke-width="9"/>')
        for p in HEADS:
            s.append(f'<polygon points="{pts(p)}" fill="{AMBER}" stroke="{AMBER}" stroke-width="6"/>')
    s += ['</g>', '</svg>']
    return "\n".join(s)

open("mark.svg", "w").write(svg(True))
open("mark-body.svg", "w").write(svg(False))

from PIL import Image, ImageDraw
def raster(size, marks):
    S = 4 if size > 200 else 16
    n = size * S
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # with marks the whole drawing is shown; without them the body fills the picture
    box = (0, -6, 1250) if marks else (20, 80, 1160)
    at = lambda p: ((p[0] - box[0]) * n / box[2], (p[1] - box[1]) * n / box[2])
    w = lambda v: max(1, round(v * n / box[2]))
    def stroke(p, color, width, closed=False):
        q = [at(x) for x in p]
        d.line(q + ([q[0], q[1]] if closed else []), fill=color, width=w(width), joint="curve")
        for x, y in q:
            r = w(width) / 2
            d.ellipse([x - r, y - r, x + r, y + r], fill=color)
    for color, p in FACES:
        d.polygon([at(x) for x in p], fill=color)
    for color, p in FACES:
        stroke(p, INK, 20 if marks else 26, True)
    for p in PANEL:
        stroke(p, INK, 12)
    if marks:
        for p in MARKS:
            stroke(p, INK, 7)
        stroke(ARROW, AMBER, 9)
        for p in HEADS:
            d.polygon([at(x) for x in p], fill=AMBER)
    return img.resize((size, size), Image.LANCZOS)

raster(1024, True).save("mark-1024.png")
raster(256, False).save("icon-256.png")
icon = raster(64, False)
icon.save("icon-64.png")
open("icon-64.rgba", "wb").write(icon.tobytes())
# a Windows icon file with the usual sizes
raster(256, False).save("cadaster.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (256, 256)])
