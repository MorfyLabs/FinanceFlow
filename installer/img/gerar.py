"""Gera as imagens do assistente de instalação a partir do ícone do app. Uso: python3 installer/img/gerar.py"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

here = Path(__file__).resolve().parent
assets = here.parent.parent / "crates/app/assets"
logo = Image.open(assets / "icon.png").convert("RGBA")
NAVY, DEEP, WHITE, MUTED, GREEN = (14, 20, 32), (10, 15, 24), (238, 242, 248), (142, 155, 176), (5, 150, 105)

def font(name, size):
    return ImageFont.truetype(str(assets / f"fonts/Inter-{name}.otf"), size)

def side(scale):
    w, h = 164 * scale, 314 * scale
    im = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(im)
    for y in range(h):
        t = y / h
        d.line([(0, y), (w, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(NAVY, DEEP)))
    mark = logo.resize((76 * scale, 76 * scale), Image.LANCZOS)
    im.paste(mark, ((w - mark.width) // 2, 62 * scale), mark)
    d.text((w / 2, 164 * scale), "FinanceFlow", font=font("Bold", 21 * scale), fill=WHITE, anchor="mm")
    d.rounded_rectangle([w / 2 - 16 * scale, 184 * scale, w / 2 + 16 * scale, 188 * scale], 2 * scale, fill=GREEN)
    for i, line in enumerate(("Estoque e financeiro", "da sua loja")):
        d.text((w / 2, (206 + 15 * i) * scale), line, font=font("Regular", 11 * scale), fill=MUTED, anchor="mm")
    d.text((w / 2, h - 18 * scale), "MorfyLabs", font=font("SemiBold", 10 * scale), fill=MUTED, anchor="mm")
    return im

for percent, scale in ((100, 1), (200, 2), (300, 3)):
    side(scale).save(here / f"lado-{percent}.png")
    logo.resize((58 * scale, 58 * scale), Image.LANCZOS).save(here / f"canto-{percent}.png")
