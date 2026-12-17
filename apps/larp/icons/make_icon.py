#!/usr/bin/env python3
r"""Фото -> иконка exe + картинка в самом лаунчере.

Запуск (Windows с Python):
    python apps\larp\icons\make_icon.py C:\путь\к\фото.jpg

Пишет три файла из одного фото:
  apps\larp\icons\icon.ico  — иконка larp.exe (вшивается при сборке): 256..16 px
  apps\larp\ui\logo.png     — логотип в шапке окна лаунчера (256x256)
  apps\larp\ui\hero.png      — фон баннера на странице «Запуск» (1280x400)

После этого build.cmd, и фото видно: на exe, в заголовке окна, на баннере.
Заменить баннер другим фото можно и без пересборки: положить фото как
launcher-hero.jpg (или .png) в корень пакета — рядом с папкой bin\ (не в ней);
см. BRANDING.md.

Требуется Pillow (один раз):  python -m pip install Pillow
"""
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent          # apps\larp\icons
UI = HERE.parent / "ui"                          # apps\larp\ui

# размеры внутри .ico: от 256 (ярлыки/проводник) до 16 (заголовок окна)
SIZES = [(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)]

# баннер страницы «Запуск»: широкий кадр (высота баннера ~220px)
HERO_W, HERO_H = 1280, 400


def center_crop(img: Image.Image, ratio_w: int, ratio_h: int) -> Image.Image:
    """Центр-кроп под соотношение ratio_w:ratio_h — без искажения пропорций."""
    w, h = img.size
    if w * ratio_h > h * ratio_w:  # фото шире, чем нужно — режем бока
        side = h * ratio_w // ratio_h
        left = (w - side) // 2
        return img.crop((left, 0, left + side, h))
    side = w * ratio_h // ratio_w  # фото выше — режем верх/низ
    top = (h - side) // 2
    return img.crop((0, top, w, top + side))


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__ or "запуск: make_icon.py <фото>")
    src = Path(sys.argv[1])
    if not src.is_file():
        sys.exit(f"нет файла: {src}")

    img = Image.open(src)

    # 1) иконка exe: квадрат 256 -> кадры 256..16
    square = center_crop(img, 1, 1).resize((256, 256), Image.LANCZOS).convert("RGBA")
    ico = HERE / "icon.ico"
    square.save(ico, format="ICO", sizes=SIZES)

    # 2) логотип в шапке окна (тот же квадрат, PNG)
    logo = UI / "logo.png"
    square.save(logo, format="PNG")

    # 3) фон баннера на странице «Запуск» (широкий кадр)
    hero = UI / "hero.png"
    wide = center_crop(img, HERO_W, HERO_H).resize((HERO_W, HERO_H), Image.LANCZOS).convert("RGB")
    wide.save(hero, format="PNG", optimize=True)

    frames = Image.open(ico)
    print(f"готово: {ico.name}, {logo.name}, {hero.name}")
    print("иконка (в exe): " + ", ".join(f"{w}x{h}" for w, h in sorted(frames.ico.sizes())))
    print(f"логотип шапки: {square.size[0]}x{square.size[1]}, баннер: {HERO_W}x{HERO_H}")


if __name__ == "__main__":
    main()
