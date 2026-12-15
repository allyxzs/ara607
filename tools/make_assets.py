#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) — despensa de conservas."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460
POTES = [
    ("contrato.txt", "146 B", (181, 84, 45)),
    ("receitas.txt", "113 B", (125, 140, 63)),
    ("ideias.txt", "102 B", (201, 138, 45)),
    ("receitas-\ncopia.txt", "113 B", (140, 74, 107)),
    ("planilha.csv", "92 B", (63, 109, 140)),
]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    return ImageFont.truetype(caminho, tamanho) if os.path.exists(caminho) else ImageFont.load_default()


def cena(quadro=0):
    img = Image.new("RGB", (W, H), (239, 227, 203))
    d = ImageDraw.Draw(img, "RGBA")
    d.rectangle([50, 16, 770, 82], fill=(74, 53, 32), outline=(201, 164, 92), width=3)
    d.text((410, 36), "ARA 607 · BACKUP AUTOMÁTICO", font=fonte(25, True),
           fill=(247, 239, 224), anchor="mm")
    d.text((410, 64), "despensa de conservas — potes datados, selo de verificação",
           font=fonte(14), fill=(232, 211, 168), anchor="mm")
    # armário e prateleira
    d.rectangle([50, 96, 770, 402], fill=(138, 98, 56), outline=(93, 63, 34), width=10)
    d.rectangle([62, 108, 758, 390], fill=(117, 82, 46))
    d.rectangle([62, 352, 758, 366], fill=(93, 63, 34))
    for i, (nome, tamanho, cor) in enumerate(POTES):
        x = 86 + i * 136
        destaque = i == quadro % len(POTES)
        y0 = 158 - (10 if destaque else 0)
        # tampa rosqueada
        for t in range(9):
            d.rectangle([x + 22 + t * 10, y0, x + 30 + t * 10, y0 + 18],
                        fill=(184, 176, 160) if t % 2 == 0 else (143, 136, 122))
        # vidro com conserva
        d.rounded_rectangle([x, y0 + 18, x + 112, 352], radius=14, fill=cor,
                            outline=(255, 255, 255), width=3)
        d.rectangle([x + 10, y0 + 30, x + 26, 340], fill=(255, 255, 255, 60))
        # rótulo datado
        d.rectangle([x + 12, y0 + 62, x + 100, y0 + 132], fill=(253, 248, 236),
                    outline=(181, 84, 45), width=2)
        d.multiline_text((x + 56, y0 + 88), nome, font=fonte(13, True),
                         fill=(74, 53, 32), anchor="mm", align="center")
        d.text((x + 56, y0 + 120), tamanho, font=fonte(12), fill=(122, 92, 56), anchor="mm")
        # selo de verificação (aparece no pote em destaque)
        if destaque:
            pulso = 1 + 0.08 * math.sin(quadro)
            r = int(30 * pulso)
            cx, cy = x + 56, 316
            d.ellipse([cx - r, cy - r * 2 // 3, cx + r, cy + r * 2 // 3],
                      fill=(253, 248, 236), outline=(92, 122, 46), width=3)
            d.text((cx, cy), "✓ selo", font=fonte(13, True), fill=(92, 122, 46), anchor="mm")
    d.text((410, 428), "5 arquivos · 566 B · 1 duplicado · próxima conserva 2026-12-16 02:30",
           font=fonte(15), fill=(122, 92, 56), anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(2).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=180, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
