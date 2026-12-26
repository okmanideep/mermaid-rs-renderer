#!/usr/bin/env python3
"""Render every locked audit example with a before and an after mmdr binary.

Both PNGs are produced from the exact same .mmd file bytes. The example hashes
are checked against audit/examples.lock.json before any rendering starts, so a
before/after pair can never silently compare different diagram sources.

Usage:
  python3 audit/render_before_after.py \
    --before-bin /path/to/baseline/mmdr \
    --after-bin target/release/mmdr \
    --out-dir /tmp/audit-compare
"""
from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def verify_lock() -> dict[str, str]:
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
    return actual


def render(mmdr: Path, mmd: Path, out: Path) -> None:
    proc = subprocess.run(
        [str(mmdr), "-i", str(mmd), "-o", str(out), "-e", "png"],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        raise SystemExit(f"{mmdr} failed on {mmd}: {proc.stderr[:500]}")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--before-bin", required=True)
    ap.add_argument("--after-bin", required=True)
    ap.add_argument("--out-dir", required=True)
    ap.add_argument("--record", help="optional JSON file recording hashes and outputs")
    args = ap.parse_args()

    hashes = verify_lock()
    before_bin = Path(args.before_bin)
    after_bin = Path(args.after_bin)
    out_dir = Path(args.out_dir)
    before_dir = out_dir / "before"
    after_dir = out_dir / "after"
    before_dir.mkdir(parents=True, exist_ok=True)
    after_dir.mkdir(parents=True, exist_ok=True)

    records = []
    for rel, digest in hashes.items():
        name = rel.removesuffix(".mmd").replace("/", "__")
        mmd = ROOT / "examples" / rel
        before_png = before_dir / f"{name}.png"
        after_png = after_dir / f"{name}.png"
        render(before_bin, mmd, before_png)
        render(after_bin, mmd, after_png)
        assert hashlib.sha256(mmd.read_bytes()).hexdigest() == digest
        records.append(
            {
                "example": rel.removesuffix(".mmd"),
                "mmd_sha256": digest,
                "before_png": str(before_png),
                "after_png": str(after_png),
            }
        )

    if args.record:
        Path(args.record).write_text(
            json.dumps({"examples": records}, indent=2) + "\n"
        )
    print(f"rendered {len(records)} locked examples with identical sources")


if __name__ == "__main__":
    main()
