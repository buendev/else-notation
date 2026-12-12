"""ELSE notation – seal (conformance mark) in the style of else / Text. Set. Fly!
Colours #1F3864, #2E74B5, #B84A47 on a white disc, font Luciole (CC BY 4.0), text as paths.
Usage: python build_siegel.py <fonts-folder> <output-folder> [version] [--alle]
With --alle ("all"), png/, webp/, pdf/ and eps/ are created next to svg/ in the parent folder of the output folder
(needs cairosvg and Pillow)."""
import math, os, sys
ALLE = "--alle" in sys.argv
sys.argv = [a for a in sys.argv if a != "--alle"]
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen

FD  = sys.argv[1] if len(sys.argv) > 1 else "fonts"
OUT = sys.argv[2] if len(sys.argv) > 2 else "svg"
VER = sys.argv[3] if len(sys.argv) > 3 else "1.3"

NAVY, BLUE, RED = "#1F3864", "#2E74B5", "#B84A47"
TEXTS = {
 "de": dict(top="ELSE-NOTATION", bottom="LESBAR. EINDEUTIG. FÜR ALLE.",
            alt=f"ELSE-Notation – Lesbar. Eindeutig. Für alle. – kompatibel mit ELSE-Notation {VER}"),
 "en": dict(top="ELSE NOTATION", bottom="READABLE. UNAMBIGUOUS. FOR ALL.",
            alt=f"ELSE notation – Readable. Unambiguous. For all. – compatible with ELSE notation {VER}"),
}

class F:
    def __init__(s, p):
        s.f = TTFont(p); s.gs = s.f.getGlyphSet(); s.cmap = s.f.getBestCmap(); s.upm = s.f['head'].unitsPerEm
        s.cap = s.f['OS/2'].sCapHeight / s.upm
    def adv(s, ch, size): return s.f['hmtx'][s.cmap[ord(ch)]][0] / s.upm * size
    def width(s, t, size, tr=0): return sum(s.adv(c, size) for c in t) + tr*(len(t)-1)
    def _p(s, ch, m):
        pen = SVGPathPen(s.gs); s.gs[s.cmap[ord(ch)]].draw(TransformPen(pen, m)); return pen.getCommands()
    def centered(s, t, cx, y, size, tr=0):
        x = cx - s.width(t, size, tr)/2; sc = size/s.upm; out = []
        for ch in t:
            if ch != ' ': out.append(s._p(ch, (sc, 0, 0, -sc, x, y)))
            x += s.adv(ch, size) + tr
        return " ".join(out)
    def arc(s, t, R, size, tr, top):
        advs = [s.adv(c, size) for c in t]; total = sum(advs) + tr*(len(t)-1); sc = size/s.upm; out = []; cum = 0
        for ch, w in zip(t, advs):
            m = cum + w/2
            th = (-math.pi/2 - total/(2*R) + m/R) if top else (math.pi/2 + total/(2*R) - m/R)
            rot = th + math.pi/2 if top else th - math.pi/2
            px, py = 500 + R*math.cos(th), 500 + R*math.sin(th); c, sn = math.cos(rot), math.sin(rot)
            if ch != ' ': out.append(s._p(ch, (sc*c, sc*sn, sc*sn, -sc*c, px - w/2*c, py - w/2*sn)))
            cum += w + tr
        return " ".join(out)

BOLD = F(f"{FD}/Luciole-Bold.ttf"); BOLDIT = F(f"{FD}/Luciole-Bold-Italic.ttf")

def fit(t, R, deg, size, tr):
    while math.degrees(BOLD.width(t, size, tr)/R) > deg: size -= 1
    return size

def dots(ang):
    return "".join(f'<circle cx="{500+r*math.cos(ang):.1f}" cy="{500+r*math.sin(ang):.1f}" r="7" fill="{RED}"/>'
                   for r in (352, 374, 396))

def braille():
    s = []
    for x0, on in ((402, {1, 5}), (500, {1, 3, 4, 5})):   # e, n
        for d in range(1, 7):
            x, y = x0 + (0 if d <= 3 else 34), 420 + ((d-1) % 3)*36
            s.append(f'<circle cx="{x}" cy="{y}" r="{13 if d in on else 5}" fill="{BLUE}"/>')
    return "".join(s)

# White disc behind the whole seal, 11 units wider than the outer ring (edge at 487):
# a light brim like a sticker, so the seal stands out on dark backgrounds (white on white elsewhere).
BRIM = 498

CHECK = "M566,522 L614,570 L748,414"

def seal(lang):
    t = TEXTS[lang]; mid = 374; tr = 5
    st = fit(t["top"], mid, 140, 76, 8); sb = fit(t["bottom"], mid, 158, 76, tr)
    top = BOLD.arc(t["top"], mid - BOLD.cap*st/2, st, 8, True)
    bot = BOLD.arc(t["bottom"], mid + BOLD.cap*sb/2, sb, tr, False)
    vs = 50; vw = BOLDIT.width(VER, vs) + 64
    ver = f'<rect x="{500-vw/2:.1f}" y="672" width="{vw:.1f}" height="64" rx="32" fill="{RED}"/>' \
          f'<path d="{BOLDIT.centered(VER, 500, 722, vs)}" fill="#FFFFFF"/>'
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1000" width="1000" height="1000" role="img" aria-label="{t["alt"]}">
<title>{t["alt"]}</title>
<defs><mask id="cut" maskUnits="userSpaceOnUse" x="0" y="0" width="1000" height="1000">
 <rect width="1000" height="1000" fill="#fff"/>
 <path d="{CHECK}" fill="none" stroke="#000" stroke-width="84" stroke-linecap="round" stroke-linejoin="round"/>
</mask></defs>
<circle cx="500" cy="500" r="{BRIM}" fill="#FFFFFF"/>
<circle cx="500" cy="500" r="474" fill="none" stroke="{NAVY}" stroke-width="26"/>
<circle cx="500" cy="500" r="442" fill="none" stroke="{BLUE}" stroke-width="6"/>
<circle cx="500" cy="500" r="304" fill="none" stroke="{BLUE}" stroke-width="6"/>
<path d="{top}" fill="{NAVY}"/>
<path d="{bot}" fill="{NAVY}"/>
{dots(math.pi)}{dots(0)}
<g transform="translate(-58 -46)">
 <g mask="url(#cut)">
  <rect x="350" y="366" width="300" height="200" rx="28" fill="none" stroke="{NAVY}" stroke-width="18"/>
  <path d="M500,566 L500,626 M440,636 L560,636" fill="none" stroke="{NAVY}" stroke-width="18" stroke-linecap="round"/>
  {braille()}
 </g>
 <path d="{CHECK}" fill="none" stroke="{RED}" stroke-width="44" stroke-linecap="round" stroke-linejoin="round"/>
</g>
{ver}
</svg>'''

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for lang in TEXTS:
        open(f"{OUT}/elsenotation_siegel_{lang}.svg", "w").write(seal(lang))
    if ALLE:
        import cairosvg
        from io import BytesIO
        from PIL import Image
        base = os.path.dirname(os.path.abspath(OUT))
        for sub in ("png", "webp", "pdf", "eps"):
            os.makedirs(os.path.join(base, sub), exist_ok=True)
        for lang in TEXTS:
            name = f"elsenotation_siegel_{lang}"
            svg = open(f"{OUT}/{name}.svg", "rb").read()
            for px in (256, 512, 1024, 2048):
                cairosvg.svg2png(bytestring=svg, write_to=os.path.join(base, "png", f"{name}_{px}px.png"),
                                 output_width=px, output_height=px)
            png = cairosvg.svg2png(bytestring=svg, output_width=1024, output_height=1024)
            Image.open(BytesIO(png)).save(os.path.join(base, "webp", f"{name}_1024px.webp"), "WEBP", quality=90, method=6)
            cairosvg.svg2pdf(bytestring=svg, write_to=os.path.join(base, "pdf", f"{name}.pdf"))
            cairosvg.svg2eps(bytestring=svg, write_to=os.path.join(base, "eps", f"{name}.eps"))
