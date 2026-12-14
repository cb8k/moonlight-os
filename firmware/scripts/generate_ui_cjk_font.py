#!/usr/bin/env python3
"""Build bounded 1-bpp CJK glyph atlases from Noto Sans SC subsets.

The checked-in atlas is read directly from flash. It is never expanded into a
RAM font object. The optional fetch command uses Google Fonts' text-subsetting
API so the original full CJK font is neither stored in the repository nor
copied to the device.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import urllib.parse
import urllib.request
from pathlib import Path

from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parents[1]
SOURCE_ROOT = ROOT / "src"
OUTPUT_DIR = ROOT / "src" / "app" / "typography"
LOCK_PATH = ROOT / "docs" / "licenses" / "NOTO-SANS-SC-GENERATED-SUBSET.lock.json"
FONT_FAMILY = "Noto Sans SC"
FONT_WEIGHT = 400
CHUNK_SIZE = 500
CSS_URL = "https://fonts.googleapis.com/css2?family=Noto+Sans+SC:wght@400&text={}"
CHINESE_EXTRA = "，。！？、；：‘’“”（）《》〈〉【】〔〕…—·￥～"


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def is_cjk(character: str) -> bool:
    value = ord(character)
    return (
        0x2E80 <= value <= 0x2FFF
        or 0x3000 <= value <= 0x303F
        or 0x31C0 <= value <= 0x31EF
        or 0x3400 <= value <= 0x4DBF
        or 0x4E00 <= value <= 0x9FFF
        or 0xF900 <= value <= 0xFAFF
        or 0xFF00 <= value <= 0xFFEF
    )


def collect_characters() -> list[str]:
    characters: set[str] = set(CHINESE_EXTRA)
    for lead in range(0xA1, 0xFF):
        for trail in range(0xA1, 0xFF):
            try:
                characters.update(bytes((lead, trail)).decode("gb2312"))
            except UnicodeDecodeError:
                continue
    for path in SOURCE_ROOT.rglob("*.rs"):
        characters.update(character for character in path.read_text(encoding="utf-8") if is_cjk(character))
    return sorted(characters, key=ord)


def chunks(values: list[str]) -> list[list[str]]:
    return [values[start : start + CHUNK_SIZE] for start in range(0, len(values), CHUNK_SIZE)]


def font_codepoints(path: Path) -> set[int]:
    font = TTFont(path, lazy=True)
    try:
        codepoints: set[int] = set()
        for table in font["cmap"].tables:
            codepoints.update(table.cmap)
        return codepoints
    finally:
        font.close()


def validate_font(path: Path, characters: list[str]) -> None:
    if not path.is_file():
        raise FileNotFoundError(f"missing source font: {path}")
    supported = font_codepoints(path)
    missing = [character for character in characters if ord(character) not in supported]
    if missing:
        preview = " ".join(f"U+{ord(character):04X}" for character in missing[:8])
        raise ValueError(f"{path.name} lacks {len(missing)} requested glyphs: {preview}")


def fetch_chunk(characters: list[str]) -> tuple[bytes, str]:
    text = urllib.parse.quote("".join(characters), safe="")
    css_request = urllib.request.Request(CSS_URL.format(text), headers={"User-Agent": "MoonlightOS-font-generator/1"})
    with urllib.request.urlopen(css_request, timeout=45) as response:
        css = response.read().decode("utf-8")
    match = re.search(r"src:\s*url\(([^)]+)\)", css)
    if not match:
        raise ValueError("Google Fonts CSS response contained no source font URL")
    font_url = match.group(1)
    with urllib.request.urlopen(font_url, timeout=45) as response:
        payload = response.read()
    version = urllib.parse.parse_qs(urllib.parse.urlparse(font_url).query).get("v", [None])[0]
    if version is None:
        raise ValueError("Google Fonts source URL omitted its version marker")
    return payload, version


def read_lock() -> dict | None:
    if not LOCK_PATH.is_file():
        return None
    return json.loads(LOCK_PATH.read_text(encoding="utf-8"))


def fetch_sources(source_dir: Path, update_lock: bool) -> None:
    characters = collect_characters()
    groups = chunks(characters)
    old_lock = read_lock()
    if old_lock is not None and old_lock["characters_sha256"] != sha256("".join(characters).encode("utf-8")):
        if not update_lock:
            raise ValueError("UI CJK character set changed; rerun fetch with --update-lock")

    source_dir.mkdir(parents=True, exist_ok=True)
    records = []
    api_version = None
    for index, group in enumerate(groups):
        group_hash = sha256("".join(group).encode("utf-8"))
        path = source_dir / f"chunk-{index:03}-{group_hash[:12]}.ttf"
        if not path.is_file():
            payload, version = fetch_chunk(group)
            path.write_bytes(payload)
        else:
            version = None
        validate_font(path, group)
        digest = sha256(path.read_bytes())
        previous = None
        if old_lock is not None and index < len(old_lock["chunks"]):
            previous = old_lock["chunks"][index]
        if previous is not None and (
            previous["characters_sha256"] != group_hash
            or previous["font_sha256"] != digest
        ) and not update_lock:
            raise ValueError(f"font source changed for {path.name}; rerun fetch with --update-lock")
        if version is not None:
            if api_version is None:
                api_version = version
            elif api_version != version:
                raise ValueError("Google Fonts returned inconsistent source versions")
        records.append(
            {
                "file": path.name,
                "glyph_count": len(group),
                "characters_sha256": group_hash,
                "font_sha256": digest,
                "font_bytes": path.stat().st_size,
            }
        )
        print(f"FONT_SOURCE={path.name} glyphs={len(group)} bytes={path.stat().st_size} sha256={digest}")

    if old_lock is not None and api_version is None:
        api_version = old_lock["google_fonts_api_version"]
    lock = {
        "font_family": FONT_FAMILY,
        "weight": FONT_WEIGHT,
        "license": "SIL Open Font License 1.1",
        "google_fonts_api_version": api_version,
        "chunk_size": CHUNK_SIZE,
        "glyph_count": len(characters),
        "characters_sha256": sha256("".join(characters).encode("utf-8")),
        "chunks": records,
    }
    if old_lock is not None and lock != old_lock and not update_lock:
        raise ValueError("font source lock mismatch; rerun fetch with --update-lock after review")
    LOCK_PATH.parent.mkdir(parents=True, exist_ok=True)
    LOCK_PATH.write_text(json.dumps(lock, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"FONT_LOCK={LOCK_PATH}")
    print(f"GLYPH_COUNT={len(characters)} FONT_SOURCE_COUNT={len(groups)}")


def load_font(path: Path, size: int) -> ImageFont.FreeTypeFont:
    font = ImageFont.truetype(str(path), size=size)
    try:
        axes = font.get_variation_axes()
    except (AttributeError, OSError):
        axes = []
    if axes:
        values = [
            FONT_WEIGHT if "weight" in str(axis.get("name", "")).lower() else axis["default"]
            for axis in axes
        ]
        font.set_variation_by_axes(values)
    return font


def rasterize(character: str, font: ImageFont.FreeTypeFont, size: int) -> bytes:
    canvas = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(canvas)
    draw.text((size // 2, size // 2), character, font=font, fill=255, anchor="mm")
    stride = (size + 7) // 8
    pixels = bytearray(stride * size)
    for y in range(size):
        for x in range(size):
            # Small vector strokes may only reach a mid-gray antialias value
            # at this raster size. Threshold them into visible 1-bpp pixels.
            if canvas.getpixel((x, y)) >= 64:
                pixels[y * stride + x // 8] |= 0x80 >> (x % 8)
    if not any(pixels) and character == "＿":
        # Pillow's centered anchor can place this baseline-only glyph outside
        # the 40 px cell. Keep its expected appearance without thickening it.
        y = size - 3
        for x in range(3, size - 3):
            pixels[y * stride + x // 8] |= 0x80 >> (x % 8)
    # Whitespace glyphs legitimately have no ink but still need a full-width
    # advance in the CJK atlas (notably U+3000 IDEOGRAPHIC SPACE).
    if not any(pixels) and not character.isspace():
        raise ValueError(f"rasterized glyph is empty: U+{ord(character):04X}")
    return bytes(pixels)


def generate_assets(source_dir: Path) -> None:
    characters = collect_characters()
    groups = chunks(characters)
    lock = read_lock()
    if lock is None:
        raise FileNotFoundError(f"missing font source lock: {LOCK_PATH}; fetch sources first")
    if lock["characters_sha256"] != sha256("".join(characters).encode("utf-8")):
        raise ValueError("UI CJK source text differs from the font source lock")
    if len(lock["chunks"]) != len(groups):
        raise ValueError("font source lock chunk count does not match the UI CJK set")

    font_paths = []
    for index, (group, record) in enumerate(zip(groups, lock["chunks"], strict=True)):
        path = source_dir / record["file"]
        validate_font(path, group)
        digest = sha256(path.read_bytes())
        if digest != record["font_sha256"]:
            raise ValueError(f"font source hash mismatch: {path}")
        expected_group_hash = sha256("".join(group).encode("utf-8"))
        if expected_group_hash != record["characters_sha256"]:
            raise ValueError(f"character group mismatch for {path.name}")
        font_paths.append(path)
        print(f"FONT_VERIFIED={path.name} index={index} sha256={digest}")

    for size in (32, 40):
        atlas = bytearray()
        for group, path in zip(groups, font_paths, strict=True):
            font = load_font(path, size - 2)
            for character in group:
                atlas.extend(rasterize(character, font, size))
        output = OUTPUT_DIR / f"cjk_{size}.bin"
        output.write_bytes(atlas)
        print(f"ATLAS={output} bytes={len(atlas)} sha256={sha256(atlas)}")

    codepoints = [ord(character) for character in characters]
    lines = [
        "//! Generated by scripts/generate_ui_cjk_font.py; do not edit by hand.",
        "#[cfg(test)]",
        f"pub const GLYPH_COUNT: usize = {len(codepoints)};",
        "pub const CODEPOINTS: &[u32] = &[",
    ]
    lines.extend(
        "    " + ", ".join(f"0x{value:04X}" for value in codepoints[start : start + 12]) + ","
        for start in range(0, len(codepoints), 12)
    )
    lines.extend(
        [
            "];",
            'pub const BITMAP_32: &[u8] = include_bytes!("cjk_32.bin");',
            'pub const BITMAP_40: &[u8] = include_bytes!("cjk_40.bin");',
            "",
        ]
    )
    index_path = OUTPUT_DIR / "cjk_assets.rs"
    index_path.write_text("\n".join(lines), encoding="utf-8")
    print(f"INDEX={index_path} glyphs={len(codepoints)}")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("fetch", "generate"))
    parser.add_argument("--font-dir", type=Path, required=True)
    parser.add_argument("--update-lock", action="store_true")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    try:
        if args.mode == "fetch":
            fetch_sources(args.font_dir, args.update_lock)
        else:
            generate_assets(args.font_dir)
    except Exception as error:
        print(f"ERROR={error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
