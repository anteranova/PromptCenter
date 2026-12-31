"""Genera los iconos de PromptCenter: fondo azul oscuro mate y tres
secciones apiladas, como las tarjetas del editor.

Uso: python scripts/generar-iconos.py
Requiere Pillow (pip install Pillow).
"""
import os

from PIL import Image, ImageDraw

DESTINO = os.path.join(os.path.dirname(__file__), "..", "src-tauri", "icons")


def dibujar(size):
    img = Image.new("RGBA", (size, size), (15, 30, 60, 255))
    d = ImageDraw.Draw(img)
    margen = size * 0.16
    ancho = size - 2 * margen
    alto = size * 0.16
    hueco = size * 0.09
    y = size * 0.20
    for i, color in enumerate([(30, 78, 216), (70, 110, 180), (120, 150, 200)]):
        d.rounded_rectangle(
            [margen, y + i * (alto + hueco), margen + ancho, y + i * (alto + hueco) + alto],
            radius=size * 0.03,
            fill=color + (255,),
        )
    return img


def main():
    os.makedirs(DESTINO, exist_ok=True)
    for size, nombre in [(512, "icon.png"), (128, "128x128.png"), (256, "128x128@2x.png"), (32, "32x32.png")]:
        dibujar(size).save(os.path.join(DESTINO, nombre))
    dibujar(512).save(
        os.path.join(DESTINO, "icon.ico"),
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print("Iconos generados en", os.path.normpath(DESTINO))


if __name__ == "__main__":
    main()
