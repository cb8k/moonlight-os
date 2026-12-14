#!/usr/bin/env python3
"""Convert one or more local CJK TTF/OTF files into an SD-card font pack."""

from __future__ import annotations

import argparse
import hashlib
import re
import struct
import sys
from pathlib import Path

import generate_ui_cjk_font as glyphgen


ROOT = Path(__file__).resolve().parents[1]
CODEPOINTS_PATH = ROOT / "src" / "app" / "typography" / "cjk_assets.rs"
HEADER = struct.Struct("<4sHHIQ")
MAGIC = b"MLF1"
VERSION = 1
SIZES = (26, 32, 40)
NAME_PATTERN = re.compile(r"^[A-Za-z0-9_-]{1,24}$")


def codepoints() -> list[int]:
    source = CODEPOINTS_PATH.read_text(encoding="utf-8")
    values = [int(value, 16) for value in re.findall(r"0x([0-9A-Fa-f]{4,6})", source)]
    if not values or values != sorted(set(values)):
        raise ValueError(f"invalid generated CJK codepoint index: {CODEPOINTS_PATH}")
    return values


def fingerprint(values: list[int]) -> int:
    result = 0xCBF29CE484222325
    for value in values:
        for byte in value.to_bytes(4, "little"):
            result ^= byte
            result = (result * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return result


def file_sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def build_pack(
    font_paths: list[Path],
    name: str,
    display_name: str,
    output_root: Path,
    license_note: str,
) -> Path:
    if not NAME_PATTERN.fullmatch(name):
        raise ValueError("pack name must be 1–24 ASCII letters, digits, '-' or '_'")
    display_name = "".join(character for character in display_name if character.isprintable())[:32].strip()
    display_name = display_name or name
    font_paths = [path.expanduser().resolve() for path in font_paths]
    if not font_paths or any(not path.is_file() for path in font_paths):
        raise FileNotFoundError("every --font source must point to a readable TTF/OTF file")
    values = codepoints()
    characters = [chr(value) for value in values]
    coverage = [glyphgen.font_codepoints(path) for path in font_paths]
    font_for_character: dict[str, Path] = {}
    missing = []
    for character in characters:
        source = next(
            (path for path, codepoints in zip(font_paths, coverage, strict=True) if ord(character) in codepoints),
            None,
        )
        if source is None:
            missing.append(character)
        else:
            font_for_character[character] = source
    if missing:
        preview = " ".join(f"U+{ord(character):04X}" for character in missing[:8])
        raise ValueError(f"font sources lack {len(missing)} requested glyphs: {preview}")

    output_dir = output_root.expanduser().resolve() / name
    if output_dir.exists():
        raise FileExistsError(f"refusing to overwrite an existing font pack: {output_dir}")
    output_dir.parent.mkdir(parents=True, exist_ok=True)
    output_dir.mkdir(parents=True)

    created: list[Path] = []
    try:
        for size in SIZES:
            output = output_dir / f"CJK_{size}.MLF"
            fonts = {
                path: glyphgen.load_font(path, size - 2)
                for path in font_paths
            }
            created.append(output)
            with output.open("xb") as stream:
                stream.write(HEADER.pack(MAGIC, VERSION, size, len(values), fingerprint(values)))
                for character in characters:
                    stream.write(
                        glyphgen.rasterize(character, fonts[font_for_character[character]], size)
                    )

        metadata = output_dir / "FONT.TXT"
        created.append(metadata)
        source_hash = hashlib.sha256()
        for path in font_paths:
            source_hash.update(path.name.encode("utf-8"))
            source_hash.update(bytes.fromhex(file_sha256(path)))
        metadata.write_text(
            "\n".join(
                [
                    f"name={name}",
                    f"display_name={display_name}",
                    f"source_files={','.join(path.name for path in font_paths)}",
                    f"source_sha256={source_hash.hexdigest()}",
                    f"license_note={license_note.strip().replace(chr(10), ' ').replace(chr(13), ' ') or 'check source font license'}",
                    f"glyph_count={len(values)}",
                    "strikes=26,32,40",
                    "format=Moonlight MLF1; 1bpp; regular weight",
                    "",
                ]
            ),
            encoding="utf-8",
        )
    except Exception:
        for path in created:
            path.unlink(missing_ok=True)
        output_dir.rmdir()
        raise

    return output_dir


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--font",
        type=Path,
        required=True,
        action="append",
        help="local regular-weight TTF/OTF; repeat for disjoint text subsets",
    )
    parser.add_argument("--name", required=True, help="safe pack folder name, e.g. shuyuan-song")
    parser.add_argument("--display-name", default="", help="name shown in the device settings")
    parser.add_argument(
        "--output-root",
        type=Path,
        required=True,
        help="folder that will contain the generated pack directory",
    )
    parser.add_argument(
        "--license-note",
        default="",
        help="short note copied into FONT.TXT; this does not grant redistribution rights",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    try:
        output = build_pack(
            args.font,
            args.name,
            args.display_name,
            args.output_root,
            args.license_note,
        )
    except Exception as error:
        print(f"ERROR={error}", file=sys.stderr)
        return 1
    print(f"FONT_PACK={output}")
    print(f"INSTALL_TO=/sdcard/RUSTMIX/FONTS/{args.name}")
    print("Select this package from Settings > Appearance > Chinese font on the device.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
