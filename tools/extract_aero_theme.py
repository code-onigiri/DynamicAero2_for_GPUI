#!/usr/bin/env python3
"""Extract literal WPF brush/color resources from the pinned DynamicAero2 XAML."""

import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "upstream" / "DynamicAero2"
OUTPUT = ROOT / "assets" / "themes.json"
THEMES = {
    "NormalColor": ["Brushes/NormalColor.xaml"],
    "Black": ["Brushes/Material/BlackColors.xaml", "Brushes/Material/Brushes.xaml"],
    "Dark": ["Brushes/Material/DarkColors.xaml", "Brushes/Material/Brushes.xaml"],
    "Light": ["Brushes/Material/LightColors.xaml", "Brushes/Material/Brushes.xaml"],
}
XAML_KEY = "{http://schemas.microsoft.com/winfx/2006/xaml}Key"
RESOURCE = re.compile(r"\{\s*(?:DynamicResource|StaticResource)\s+([^}]+?)\s*\}")


def read_resources(paths):
    values = {}
    for relative in paths:
        root = ET.parse(SOURCE / relative).getroot()
        for node in root.iter():
            key = node.attrib.get(XAML_KEY)
            if not key or (key.startswith("{") and not key.startswith("{x:Static ")):
                continue
            if node.tag == "{http://schemas.microsoft.com/winfx/2006/xaml}Null":
                values[key] = None
                continue
            opacity = node.attrib.get("Opacity")
            value = node.attrib.get("Color")
            if value is None and node.tag.endswith("}Color"):
                value = (node.text or "").strip()
            if value is None:
                value = node.attrib.get("Background")
            if node.tag.endswith("}LinearGradientBrush"):
                stops = []
                for stop in node.iter():
                    if not stop.tag.endswith("}GradientStop"):
                        continue
                    color = stop.attrib.get("Color")
                    if color is None:
                        continue
                    match = RESOURCE.fullmatch(color)
                    stops.append(
                        {
                            "offset": float(stop.attrib.get("Offset", "0")),
                            "color": {"resource": match.group(1)} if match else color,
                        }
                    )
                if stops:
                    values[key] = {
                        "kind": "linear_gradient",
                        "start": node.attrib.get("StartPoint", "0,0"),
                        "end": node.attrib.get("EndPoint", "0,1"),
                        "stops": stops,
                        **({"opacity": float(opacity)} if opacity is not None else {}),
                    }
                continue
            if value is None:
                continue
            match = RESOURCE.fullmatch(value)
            if match:
                values[key] = {"resource": match.group(1)}
                if opacity is not None:
                    values[key]["opacity"] = float(opacity)
            elif opacity is not None:
                values[key] = {"color": value, "opacity": float(opacity)}
            else:
                values[key] = value
    for _ in range(len(values)):
        changed = False
        for key, value in list(values.items()):
            if isinstance(value, dict) and "resource" in value:
                replacement = values.get(value["resource"])
                if isinstance(replacement, str):
                    values[key] = (
                        {"color": replacement, "opacity": value["opacity"]}
                        if "opacity" in value
                        else replacement
                    )
                    changed = True
            elif isinstance(value, dict) and value.get("kind") == "linear_gradient":
                for stop in value["stops"]:
                    color = stop["color"]
                    if isinstance(color, dict) and "resource" in color:
                        replacement = values.get(color["resource"])
                        if isinstance(replacement, str):
                            stop["color"] = replacement
                            changed = True
        if not changed:
            break
    return values


def main():
    extracted = {name: read_resources(paths) for name, paths in THEMES.items()}
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(extracted, indent=2, sort_keys=True) + "\n")
    def unresolved_resources(resources):
        unresolved = set()
        for value in resources.values():
            if isinstance(value, dict) and "resource" in value:
                unresolved.add(value["resource"])
            elif isinstance(value, dict) and value.get("kind") == "linear_gradient":
                unresolved.update(
                    stop["color"]["resource"]
                    for stop in value["stops"]
                    if isinstance(stop["color"], dict)
                )
        return sorted(unresolved)

    unresolved = {name: unresolved_resources(resources) for name, resources in extracted.items()}
    counts = {name: len(resources) for name, resources in extracted.items()}
    print(json.dumps({"resources": counts, "unresolved": unresolved}, sort_keys=True))
    if any(unresolved.values()):
        sys.exit("Unresolved resource references remain")


if __name__ == "__main__":
    if not SOURCE.is_dir():
        sys.exit("Missing upstream sources; see upstream/DynamicAero2.lock")
    main()
