#!/usr/bin/env python3
from __future__ import annotations

import argparse
import json
import re
import shutil
from dataclasses import dataclass
from pathlib import Path
from typing import Any
from xml.etree import ElementTree as ET


UI_SVG_ROOT = Path(__file__).resolve().parents[1]
REPO_ROOT = UI_SVG_ROOT.parent
SOURCE_ROOT = UI_SVG_ROOT / "assets" / "source-icons"
VARIANT_DIRS = {
    "filled": SOURCE_ROOT / "filled",
    "loader": SOURCE_ROOT / "loader",
    "outlined": SOURCE_ROOT / "outlined",
    "twotone": SOURCE_ROOT / "twotone",
}
OUTPUT = UI_SVG_ROOT / "assets" / "icon_manifest.json"
DEFAULT_ANT_INLINE_SVG_ROOT = (
    REPO_ROOT
    / "react-components"
    / "ant-design"
    / "node_modules"
    / "@ant-design"
    / "icons-svg"
    / "inline-svg"
)
ANT_VARIANTS = ("filled", "outlined", "twotone")


NUMBER_RE = re.compile(r"^-?\d+(?:\.\d+)?$")


def local_name(tag: str) -> str:
    if "}" in tag:
        return tag.rsplit("}", 1)[1]
    return tag


def to_camel_case(name: str) -> str:
    name = name.split(":", 1)[-1]
    if name == "class":
        return "className"
    if "-" not in name:
        return name
    head, *tail = name.split("-")
    return head + "".join(piece[:1].upper() + piece[1:] for piece in tail if piece)


def coerce_scalar(value: str) -> Any:
    value = value.strip()
    if NUMBER_RE.match(value):
        if "." in value:
            return float(value)
        return int(value)
    return value


def parse_view_box(value: str) -> list[Any]:
    return [coerce_scalar(piece) for piece in value.replace(",", " ").split() if piece]


def normalize_attrs(element: ET.Element, *, skip: set[str] | None = None) -> dict[str, Any]:
    skip = skip or set()
    attrs: dict[str, Any] = {}
    for raw_name, raw_value in element.attrib.items():
        name = local_name(raw_name)
        if name in skip:
            continue
        attrs[to_camel_case(name)] = coerce_scalar(raw_value)
    return attrs


def encode_node(element: ET.Element) -> dict[str, Any]:
    node: dict[str, Any] = {
        "tag": local_name(element.tag),
    }
    attrs = normalize_attrs(element)
    if attrs:
        node["attrs"] = attrs
    children = [encode_node(child) for child in list(element) if isinstance(child.tag, str)]
    if children:
        node["children"] = children
    text = (element.text or "").strip()
    if text:
        node["text"] = text
    return node


def layer_name(element: ET.Element, fallback: str) -> str:
    class_name = element.attrib.get("class")
    if class_name:
        return class_name.strip()
    element_id = element.attrib.get("id")
    if element_id:
        return element_id.strip()
    return fallback


def is_flat_path_layer(nodes: list[ET.Element]) -> bool:
    return all(local_name(node.tag) == "path" and not list(node) for node in nodes)


def encode_layer(name: str, nodes: list[ET.Element]) -> dict[str, Any]:
    layer: dict[str, Any] = {"name": name}
    if is_flat_path_layer(nodes):
        layer["paths"] = [normalize_attrs(node) for node in nodes]
    else:
        layer["nodes"] = [encode_node(node) for node in nodes]
    return layer


@dataclass(frozen=True)
class IconEntry:
    name: str
    variant: str
    view_box: tuple[Any, ...]
    payload: dict[str, Any]


def parse_icon(svg_path: Path, variant: str) -> IconEntry:
    root = ET.parse(svg_path).getroot()
    if local_name(root.tag) != "svg":
        raise ValueError(f"{svg_path} does not contain an <svg> root")

    view_box = parse_view_box(root.attrib.get("viewBox", "0 0 0 0"))
    svg_attrs = normalize_attrs(root, skip={"xmlns", "viewBox", "width", "height"})

    layers: list[dict[str, Any]] = []
    direct_main_nodes: list[ET.Element] = []

    for child in list(root):
        if not isinstance(child.tag, str):
            continue
        if local_name(child.tag) == "g":
            layers.append(encode_layer(layer_name(child, f"layer-{len(layers)}"), list(child)))
        else:
            direct_main_nodes.append(child)

    if direct_main_nodes:
        layers.insert(0, encode_layer("main", direct_main_nodes))

    payload: dict[str, Any] = {
        "name": svg_path.stem,
        "variant": variant,
        "viewBox": view_box,
        "layers": layers,
    }

    width = root.attrib.get("width")
    if width is not None:
        payload["width"] = coerce_scalar(width)
    height = root.attrib.get("height")
    if height is not None:
        payload["height"] = coerce_scalar(height)
    if svg_attrs:
        payload["svgAttrs"] = svg_attrs

    return IconEntry(
        name=svg_path.stem,
        variant=variant,
        view_box=tuple(view_box),
        payload=payload,
    )


def build_manifest() -> dict[str, Any]:
    icons: list[IconEntry] = []
    for variant, directory in VARIANT_DIRS.items():
        for svg_path in sorted(directory.glob("*.svg")):
            icons.append(parse_icon(svg_path, variant))

    variant_order = {"outlined": 0, "filled": 1, "twotone": 2, "loader": 3}
    icons.sort(key=lambda entry: (entry.name, variant_order.get(entry.variant, 99), entry.variant))

    return {
        "version": 1,
        "stats": {
            "iconCount": len(icons),
            "variantCounts": {
                variant: sum(1 for entry in icons if entry.variant == variant)
                for variant in VARIANT_DIRS
            },
        },
        "icons": [entry.payload for entry in icons],
    }


def sync_ant_inline_svg(source_root: Path, target_root: Path) -> dict[str, int]:
    imported_counts: dict[str, int] = {}
    for variant in ANT_VARIANTS:
        source_dir = source_root / variant
        if not source_dir.is_dir():
            raise FileNotFoundError(
                f"Ant inline-svg variant directory is missing: {source_dir}"
            )

        target_dir = target_root / variant
        target_dir.mkdir(parents=True, exist_ok=True)

        for existing in target_dir.glob("*.svg"):
            existing.unlink()

        count = 0
        for svg_path in sorted(source_dir.glob("*.svg")):
            shutil.copy2(svg_path, target_dir / svg_path.name)
            count += 1
        imported_counts[variant] = count

    return imported_counts


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--import-ant-inline-svg",
        action="store_true",
        help=(
            "sync filled/outlined/twotone from "
            "@ant-design/icons-svg/inline-svg before manifest generation"
        ),
    )
    parser.add_argument(
        "--ant-inline-svg-root",
        type=Path,
        default=DEFAULT_ANT_INLINE_SVG_ROOT,
        help="path to @ant-design/icons-svg/inline-svg",
    )
    parser.add_argument(
        "--source-root",
        type=Path,
        default=SOURCE_ROOT,
        help="local svg icon source root",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=OUTPUT,
        help="manifest output path",
    )
    return parser.parse_args()


def main() -> None:
    args = parse_args()
    global SOURCE_ROOT, OUTPUT, VARIANT_DIRS
    SOURCE_ROOT = args.source_root
    OUTPUT = args.output
    VARIANT_DIRS = {
        "filled": SOURCE_ROOT / "filled",
        "loader": SOURCE_ROOT / "loader",
        "outlined": SOURCE_ROOT / "outlined",
        "twotone": SOURCE_ROOT / "twotone",
    }

    if args.import_ant_inline_svg:
        imported_counts = sync_ant_inline_svg(args.ant_inline_svg_root, SOURCE_ROOT)
        imported_summary = ", ".join(
            f"{variant}={count}" for variant, count in imported_counts.items()
        )
        print(f"Imported Ant inline-svg families: {imported_summary}")

    manifest = build_manifest()
    OUTPUT.write_text(
        json.dumps(manifest, ensure_ascii=True, indent=2, sort_keys=False) + "\n",
        encoding="utf-8",
    )
    print(f"Wrote {OUTPUT} with {manifest['stats']['iconCount']} icons")


if __name__ == "__main__":
    main()
