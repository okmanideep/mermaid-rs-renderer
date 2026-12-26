#!/usr/bin/env python3
"""Objective audit for the exhaustive Mermaid example suite.

For each .mmd file in audit/examples it records:
  - whether the CLI renders it and which diagram kind the parser produced
  - canvas size, SVG text count, and deterministic output hash
  - expected labels from audit/manifest.json that never appear in the SVG
  - text bounding boxes outside the canvas
  - overlapping text pairs (approximate monospace metrics)
  - text boxes painted over by a later opaque rectangle (clipping/occlusion)

Usage:
  python3 audit/run_audit.py --mmdr /path/to/mmdr [--out audit/results.json]
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import subprocess
import tempfile
import unicodedata
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def mat_mul(a, b):
    return [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]


def parse_transform(value: str):
    m = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
    for name, args in re.findall(r"(\w+)\(([^)]*)\)", value or ""):
        nums = [float(x) for x in re.split(r"[,\s]+", args.strip()) if x]
        if name == "translate":
            tx = nums[0]
            ty = nums[1] if len(nums) > 1 else 0.0
            t = [1, 0, 0, 1, tx, ty]
        elif name == "scale":
            sx = nums[0]
            sy = nums[1] if len(nums) > 1 else sx
            t = [sx, 0, 0, sy, 0, 0]
        elif name == "rotate":
            ang = math.radians(nums[0])
            c, s = math.cos(ang), math.sin(ang)
            if len(nums) >= 3:
                cx, cy = nums[1], nums[2]
                t = mat_mul([1, 0, 0, 1, cx, cy], mat_mul([c, s, -s, c, 0, 0], [1, 0, 0, 1, -cx, -cy]))
            else:
                t = [c, s, -s, c, 0, 0]
        elif name == "matrix" and len(nums) == 6:
            t = nums
        else:
            continue
        m = mat_mul(m, t)
    return m


def apply(m, x, y):
    return (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])


def char_width(ch: str, fs: float) -> float:
    if unicodedata.east_asian_width(ch) in ("W", "F"):
        return fs
    return fs * 0.6


def normalize(text: str) -> str:
    return re.sub(r"\s+", " ", text).strip()


def parse_svg(path: Path):
    raw = path.read_text(encoding="utf-8")
    root = ET.fromstring(raw)
    vb = [float(x) for x in root.attrib.get("viewBox", "0 0 1000 1000").replace(",", " ").split()]
    if len(vb) == 4:
        bx0, by0, w, h = vb
    else:
        bx0, by0 = 0.0, 0.0
        w = float(root.attrib.get("width", "1000"))
        h = float(root.attrib.get("height", "1000"))

    texts = []
    shapes = []  # (kind, bbox, opaque, order)
    counter = [0]

    def walk(el, matrix):
        tag = el.tag.split("}")[-1]
        order = counter[0]
        counter[0] += 1
        local = parse_transform(el.attrib.get("transform", ""))
        matrix = mat_mul(matrix, local)
        if tag == "text":
            try:
                x = float(el.attrib.get("x", 0))
                y = float(el.attrib.get("y", 0))
                fs = float(el.attrib.get("font-size", 14))
            except ValueError:
                x, y, fs = 0.0, 0.0, 14.0
            anchor = el.attrib.get("text-anchor", "start")
            ts = [c for c in el if c.tag.split("}")[-1] == "tspan"]
            lines = []
            if ts:
                cy = y
                for i, t in enumerate(ts):
                    dy = float(t.attrib.get("dy", 0) or 0)
                    cy = (y + dy) if i == 0 else (cy + dy)
                    tx = float(t.attrib.get("x", x))
                    lines.append((tx, cy, "".join(t.itertext())))
            else:
                lines.append((x, y, "".join(el.itertext())))
            if lines:
                minx = miny = 1e18
                maxx = maxy = -1e18
                label_parts = []
                for tx, cy, txt in lines:
                    label_parts.append(txt)
                    tw = sum(char_width(c, fs) for c in txt)
                    if anchor == "middle":
                        x0 = tx - tw / 2
                    elif anchor == "end":
                        x0 = tx - tw
                    else:
                        x0 = tx
                    x1 = x0 + tw
                    y0, y1 = cy - 0.8 * fs, cy + 0.2 * fs
                    for px, py in ((x0, y0), (x1, y0), (x0, y1), (x1, y1)):
                        gx, gy = apply(matrix, px, py)
                        minx, maxx = min(minx, gx), max(maxx, gx)
                        miny, maxy = min(miny, gy), max(maxy, gy)
                texts.append({
                    "text": normalize(" ".join(label_parts)),
                    "bbox": (minx, miny, maxx, maxy),
                    "order": order,
                })
        elif tag in ("rect", "circle", "ellipse", "polygon"):
            try:
                if tag == "rect":
                    x = float(el.attrib.get("x", 0)); y = float(el.attrib.get("y", 0))
                    rw = float(el.attrib.get("width", 0)); rh = float(el.attrib.get("height", 0))
                    pts = ((x, y), (x + rw, y), (x, y + rh), (x + rw, y + rh))
                elif tag == "circle":
                    cx = float(el.attrib.get("cx", 0)); cy = float(el.attrib.get("cy", 0)); r = float(el.attrib.get("r", 0))
                    pts = ((cx - r, cy - r), (cx + r, cy - r), (cx - r, cy + r), (cx + r, cy + r))
                elif tag == "ellipse":
                    cx = float(el.attrib.get("cx", 0)); cy = float(el.attrib.get("cy", 0))
                    rx = float(el.attrib.get("rx", 0)); ry = float(el.attrib.get("ry", 0))
                    pts = ((cx - rx, cy - ry), (cx + rx, cy - ry), (cx - rx, cy + ry), (cx + rx, cy + ry))
                else:
                    nums = [float(v) for v in re.split(r"[,\s]+", el.attrib.get("points", "").strip()) if v]
                    pts = tuple(zip(nums[0::2], nums[1::2]))
                if not pts:
                    raise ValueError
                xs, ys = [], []
                for px, py in pts:
                    gx, gy = apply(matrix, px, py)
                    xs.append(gx); ys.append(gy)
                fill = el.attrib.get("fill", "#000")
                opacity = float(el.attrib.get("fill-opacity", 1) or 1)
                opaque = fill not in ("none", "transparent", "") and opacity >= 0.5
                shapes.append({
                    "kind": tag,
                    "bbox": (min(xs), min(ys), max(xs), max(ys)),
                    "opaque": opaque,
                    "order": order,
                })
            except ValueError:
                pass
        for child in el:
            walk(child, matrix)

    walk(root, [1, 0, 0, 1, 0, 0])
    return (bx0, by0, bx0 + w, by0 + h), texts, shapes


def overlap_area(a, b):
    x0, y0 = max(a[0], b[0]), max(a[1], b[1])
    x1, y1 = min(a[2], b[2]), min(a[3], b[3])
    if x1 <= x0 or y1 <= y0:
        return 0.0
    return (x1 - x0) * (y1 - y0)


def area(b):
    return max(0.0, b[2] - b[0]) * max(0.0, b[3] - b[1])


def render(mmdr: str, mmd: Path, out: Path):
    return subprocess.run([mmdr, "-i", str(mmd), "-o", str(out), "-e", "svg"], capture_output=True, text=True)


def verify_example_lock():
    """Fail the audit if any example source differs from audit/examples.lock.json."""
    lock = json.loads((ROOT / "examples.lock.json").read_text())
    expected = lock["examples"]
    actual = {}
    for path in sorted((ROOT / "examples").glob("*/*.mmd")):
        actual[str(path.relative_to(ROOT / "examples"))] = hashlib.sha256(
            path.read_bytes()
        ).hexdigest()
    if actual != expected:
        missing = sorted(set(expected) - set(actual))
        added = sorted(set(actual) - set(expected))
        changed = sorted(k for k in actual if k in expected and actual[k] != expected[k])
        raise SystemExit(
            f"audit example lock mismatch (missing={missing}, added={added}, changed={changed})"
        )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--mmdr", default="target/release/mmdr")
    ap.add_argument("--out", default=str(ROOT / "results.json"))
    args = ap.parse_args()
    verify_example_lock()
    manifest = json.loads((ROOT / "manifest.json").read_text())
    results = {}
    with tempfile.TemporaryDirectory(prefix="mmdr-audit-") as td:
        td = Path(td)
        for name, spec in manifest.items():
            mmd = ROOT / "examples" / f"{name}.mmd"
            svg1 = td / (name.replace("/", "__") + ".svg")
            svg2 = td / (name.replace("/", "__") + ".2.svg")
            layout_json = td / (name.replace("/", "__") + ".layout.json")
            p1 = render(args.mmdr, mmd, svg1)
            p2 = render(args.mmdr, mmd, svg2)
            entry = {"kind_expected": spec["kind"], "supported": spec.get("supported", True)}
            if p1.returncode != 0:
                entry.update({"render_ok": False, "error": normalize(p1.stderr)[:300]})
                results[name] = entry
                continue
            kind = None
            lp = subprocess.run([args.mmdr, "-i", str(mmd), "--dumpLayout", str(layout_json), "-o", str(td / "ignore.svg")], capture_output=True, text=True)
            if lp.returncode == 0 and layout_json.exists():
                kind = json.loads(layout_json.read_text()).get("kind")
            bounds, texts, shapes = parse_svg(svg1)
            bx0, by0, bx1, by1 = bounds
            w, h = bx1 - bx0, by1 - by0
            joined = " ".join(t["text"] for t in texts)
            missing = [label for label in spec.get("expected", []) if label not in joined]
            oob = []
            for t in texts:
                b = t["bbox"]
                if b[0] < bx0 - 1 or b[2] > bx1 + 1 or b[1] < by0 - 1 or b[3] > by1 + 1:
                    oob.append({"text": t["text"][:60], "bbox": [round(v, 1) for v in b]})
            overlaps = []
            for i in range(len(texts)):
                for j in range(i + 1, len(texts)):
                    a, b = texts[i]["bbox"], texts[j]["bbox"]
                    ov = overlap_area(a, b)
                    if ov <= 12:
                        continue
                    smaller = min(area(a), area(b))
                    if smaller > 0 and ov / smaller > 0.15:
                        overlaps.append([texts[i]["text"][:50], texts[j]["text"][:50], round(ov)])
            occluded = []
            # Later opaque shapes covering a text box indicate clipping/overpainting.
            for t in texts:
                tb = t["bbox"]
                ta = area(tb)
                if ta <= 0:
                    continue
                for s in shapes:
                    if not s["opaque"] or s["order"] < t["order"]:
                        continue
                    ov = overlap_area(tb, s["bbox"])
                    if ov / ta > 0.30:
                        occluded.append({"text": t["text"][:60], "shape": s["kind"], "fraction": round(ov / ta, 2)})
                        break
            entry.update({
                "render_ok": True,
                "kind_actual": kind,
                "kind_matches": kind == spec["kind"] if spec.get("supported", True) else kind in (spec["kind"], None),
                "width": round(w, 1),
                "height": round(h, 1),
                "text_count": len(texts),
                "deterministic": hashlib.sha256(svg1.read_bytes()).hexdigest() == hashlib.sha256(svg2.read_bytes()).hexdigest(),
                "missing_labels": missing,
                "missing_label_count": len(missing),
                "text_out_of_bounds_count": len(oob),
                "text_out_of_bounds": oob[:8],
                "text_overlap_count": len(overlaps),
                "text_overlaps": overlaps[:8],
                "text_occluded_count": len(occluded),
                "text_occluded": occluded[:8],
            })
            results[name] = entry
    out = Path(args.out)
    out.write_text(json.dumps(results, indent=2) + "\n")
    print(f"Wrote {out}")
    print(f"{'example':44} {'kind':12} {'ok':4} {'miss':4} {'oob':4} {'ovl':4} {'occ':4} {'det':3} size")
    for name, r in results.items():
        if not r.get("render_ok"):
            print(f"{name:44} {'FAIL':12} {r.get('error','')[:60]}")
            continue
        print(f"{name:44} {str(r.get('kind_actual')):12} {str(r.get('kind_matches')):4} {r['missing_label_count']:4} {r['text_out_of_bounds_count']:4} {r['text_overlap_count']:4} {r['text_occluded_count']:4} {str(r['deterministic']):3} {r['width']}x{r['height']}")


if __name__ == "__main__":
    main()
