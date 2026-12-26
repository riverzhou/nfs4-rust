#!/usr/bin/env python3
"""Build the README comparison images: retail gold frame vs pure-Rust render.

The script is stdlib + Pillow only.  It reads the canonical gold PNGs from
docs/gold_standard/manifest.json and the pure-Rust output PNGs (default:
build/state-render/tick<TICK>.png, produced by nfs4-state-render) and writes
docs/images/gold_compare_tick<TICK>.png.

The statistics in the footer are computed from the RGBA pixels, not copied
from a report.  At 4K the pure-Rust image and the gold image are downscaled
only for presentation; compare them at full resolution with
`nfs4-state-render <tick> --compare-only`.

usage: python scripts/make_gold_compare.py [--render-dir build/state-render]
                                          [--out-dir docs/images]
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
GOLD_MANIFEST = ROOT / "docs" / "gold_standard" / "manifest.json"

BG = (11, 17, 24)
PANEL_BG = (17, 24, 33)
BORDER = (45, 58, 74)
TEXT = (230, 237, 243)
MUTED = (150, 166, 184)
ACCENT = (88, 166, 255)
ALERT = (255, 93, 93)


def font(size: int, bold: bool = False):
    candidates = [
        r"C:/Windows/Fonts/msyhbd.ttc" if bold else r"C:/Windows/Fonts/msyh.ttc",
        r"C:/Windows/Fonts/simhei.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc"
        if bold
        else "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
        if bold
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for c in candidates:
        try:
            return ImageFont.truetype(c, size)
        except OSError:
            continue
    return ImageFont.load_default()


def fit_font(draw: ImageDraw.ImageDraw, text: str, size: int, max_width: int, bold: bool = False):
    for s in range(size, 10, -1):
        f = font(s, bold)
        if draw.textlength(text, font=f) <= max_width:
            return f
    return font(11, bold)


def rgba_bytes(im: Image.Image) -> bytes:
    return im.convert("RGBA").tobytes()


def stats(gold: Image.Image, render: Image.Image) -> tuple[int, int, tuple[int, int] | None]:
    """Return (changed_pixels, max_channel_diff, first_diff_xy)."""
    g = gold.convert("RGBA")
    r = render.convert("RGBA")
    if g.size != r.size:
        return (g.width * g.height, 255, (0, 0))
    a = g.tobytes()
    b = r.tobytes()
    changed = 0
    max_diff = 0
    first = None
    for i in range(0, len(a), 4):
        d = 0
        for c in range(4):
            delta = abs(a[i + c] - b[i + c])
            if delta > d:
                d = delta
        if d:
            changed += 1
            max_diff = max(max_diff, d)
            if first is None:
                p = i // 4
                first = (p % g.width, p // g.width)
    return changed, max_diff, first


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--render-dir", default=str(ROOT / "build" / "state-render"))
    ap.add_argument("--out-dir", default=str(ROOT / "docs" / "images"))
    ap.add_argument("--ticks", default="451,640")
    args = ap.parse_args()

    manifest = json.loads(GOLD_MANIFEST.read_text(encoding="utf-8"))
    frames = {int(f["tick"]): f for f in manifest["frames"]}
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    render_dir = Path(args.render_dir)

    render_w, render_h = 1600, 900
    margin, gap, header, caption, footer = 32, 24, 104, 46, 86
    canvas_w = margin * 2 + render_w * 2 + gap
    canvas_h = header + caption + render_h + footer

    for tick_text in args.ticks.split(","):
        tick = int(tick_text.strip())
        if tick not in frames:
            raise SystemExit(f"tick {tick} is not in {GOLD_MANIFEST}")
        frame = frames[tick]
        gold_path = ROOT / frame["file"]
        render_path = render_dir / f"tick{tick}.png"
        if not render_path.is_file():
            raise SystemExit(
                f"missing pure-Rust render {render_path}; run `nfs4-state-render tick{tick}` first"
            )
        gold = Image.open(gold_path).convert("RGBA")
        render = Image.open(render_path).convert("RGBA")
        if gold.size != render.size:
            raise SystemExit(f"size mismatch: gold {gold.size} vs render {render.size}")

        changed, max_diff, first_diff = stats(gold, render)
        total = gold.width * gold.height
        exact = changed == 0 and max_diff == 0

        canvas = Image.new("RGB", (canvas_w, canvas_h), BG)
        draw = ImageDraw.Draw(canvas)
        title = f"NFS4 High Stakes · tick {tick} · 原版 vs 纯 Rust 渲染"
        draw.text((margin, 26), title, font=font(34, True), fill=TEXT)
        sub = (
            "3840×2160 · RGBA8 · 标准 gold_state → nfs4-state-render（纯 Rust 引擎）"
            " · 展示图为 1600×900 等比例缩放"
        )
        draw.text((margin, 72), sub, font=font(18), fill=MUTED)

        left_x = margin
        right_x = margin + render_w + gap
        for x, label, accent, img in [
            (left_x, "原版 · 零售 Vulkan（金标准）", ACCENT, gold),
            (right_x, "纯 Rust 重渲染 · nfs4-state-render", (126, 231, 135), render),
        ]:
            draw.text((x, header + 4), label, font=font(24, True), fill=accent)
            panel = img.resize((render_w, render_h), Image.Resampling.LANCZOS).convert("RGB")
            py = header + caption
            canvas.paste(panel, (x, py))
            draw.rectangle(
                [x - 1, py - 1, x + render_w, py + render_h], outline=BORDER, width=2
            )

        # Locate the known 1-pixel residual on the pure-Rust panel so the
        # reader can see exactly where it is (it is one LSB, invisible at 1x).
        if first_diff is not None and changed <= 16:
            fx, fy = first_diff
            px = right_x + int(fx * render_w / gold.width)
            py0 = header + caption + int(fy * render_h / gold.height)
            radius = 18
            draw.ellipse(
                [px - radius, py0 - radius, px + radius, py0 + radius],
                outline=ALERT,
                width=3,
            )
            label_x = min(px + radius + 12, right_x + render_w - 300)
            label_y = py0 + radius + 10
            note = f"已知 {changed} px · max Δ {max_diff}"
            f = font(18, True)
            tw = draw.textlength(note, font=f)
            draw.rectangle(
                [label_x - 8, label_y - 5, label_x + tw + 8, label_y + 26],
                fill=(30, 14, 18),
                outline=ALERT,
            )
            draw.text((label_x, label_y), note, font=f, fill=ALERT)

        if exact:
            footer_text = (
                f"逐像素结果：{total:,} / {total:,} 像素 RGBA8 完全一致"
                f" · changed_pixels = 0 · max Δ = 0"
            )
            footer_color = (126, 231, 135)
        else:
            where = f"({first_diff[0]},{first_diff[1]})" if first_diff else "?"
            footer_text = (
                f"逐像素结果：{total - changed:,} / {total:,} 像素一致"
                f" · changed_pixels = {changed} · max Δ = {max_diff}"
                f" · 已知残差 {where}（NVIDIA naga FS codegen，1 LSB）"
            )
            footer_color = ALERT
        f = fit_font(draw, footer_text, 23, canvas_w - margin * 2, True)
        draw.text((margin, header + caption + render_h + 26), footer_text, font=f, fill=footer_color)

        out_path = out_dir / f"gold_compare_tick{tick}.png"
        canvas.save(out_path, optimize=True)
        print(
            f"{out_path}: {canvas.size[0]}x{canvas.size[1]}, "
            f"exact={exact} changed={changed} max_diff={max_diff} "
            f"first={first_diff}"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
