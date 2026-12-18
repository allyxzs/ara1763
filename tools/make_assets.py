#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
from PIL import Image, ImageDraw, ImageFont
import pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
ACC = "#f472b6"
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
A = rgb(ACC)
def font(size, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        try: return ImageFont.truetype(p, size)
        except Exception: pass
    return ImageFont.load_default()
VALUES = [6, 3, 2]
LABELS = ['Attack', 'Parry', 'Riposte']
def frame(progress=1.0, pulse=0):
    img = Image.new("RGB", (1200, 750), (9, 13, 22))
    d = ImageDraw.Draw(img, "RGBA")
    for i in range(28):
        d.ellipse([820-i*9, -260-i*4, 1420-i*9, 340-i*4], fill=A+(7,))
    d.rounded_rectangle([48, 44, 1152, 706], 30, fill=(17, 24, 39, 235), outline=A+(150,), width=2)
    d.text((84, 76), "ARA 1763", font=font(26, True), fill=A)
    d.text((84, 112), "Fencing Bout Notebook", font=font(46, True), fill=(238, 242, 248))
    d.text((84, 172), "piste strip duel", font=font(25), fill=(159, 176, 195))
    # motif
    kind = 1763
    if kind == 1761:
        d.rounded_rectangle([820, 84, 1088, 352], 16, outline=A, width=6)
        for x, y, c in [(820,84,(239,68,68)),(1088,84,(37,99,235)),(820,352,(226,232,240)),(1088,352,(226,232,240))]:
            d.ellipse([x-22, y-22, x+22, y+22], fill=c)
    elif kind == 1762:
        d.ellipse([838, 84, 1078, 324], outline=A, width=8)
        d.line([958, 204, 958, 132], fill=A, width=9); d.line([958, 204, 1012, 238], fill=A, width=9)
    elif kind == 1763:
        d.rounded_rectangle([800, 170, 1100, 246], 14, fill=A+(70,), outline=A, width=3)
        d.line([812, 208, 1088, 208], fill=A, width=5)
        d.ellipse([918, 176, 954, 240], fill=(248,250,252)); d.ellipse([972, 176, 1008, 240], fill=A)
    elif kind == 1764:
        for r, c in [(128,(248,250,252)),(100,(30,41,59)),(72,(56,189,248)),(44,(239,68,68)),(20,(250,204,21))]:
            d.ellipse([958-r, 218-r, 958+r, 218+r], fill=c)
    else:
        for i in range(5):
            x = 812 + i*58
            d.rounded_rectangle([x, 96, x+44, 330], 10, fill=A+(90+i*34,))
    mx = max(VALUES)
    bw = 960 / len(VALUES)
    for i, (v, lab) in enumerate(zip(VALUES, LABELS)):
        h = (24 + v/mx*250) * progress
        x = 100 + i*bw
        d.rounded_rectangle([x, 620-h, x+bw-22, 620], 12, fill=A+(150+int(90*v/mx),))
        d.text((x+6, 628), str(lab), font=font(20), fill=(159,176,195))
        d.text((x+6, 620-h-34), str(v), font=font(22, True), fill=(238,242,248))
    d.ellipse([84+pulse*14, 662, 100+pulse*14, 678], fill=A)
    d.text((112, 654), "127.0.0.1:17630 · EN / PT / ES · local-first", font=font(22), fill=(159,176,195))
    return img
def main():
    (ROOT/"assets").mkdir(exist_ok=True)
    frame(1.0).save(ROOT/"assets"/"print.png")
    frames = [frame(0.15+0.85*(i/11), i) for i in range(12)]
    frames[0].save(ROOT/"assets"/"demo.gif", save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("wrote assets/print.png and assets/demo.gif")
if __name__ == "__main__":
    main()
