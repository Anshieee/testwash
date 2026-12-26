#!/usr/bin/env python3
"""Generate docs/report-preview.svg from `testwash --demo --format json`.

Zero external dependencies (Python 3 stdlib only).

Usage:
  python3 scripts/gen_report_preview.py
  python3 scripts/gen_report_preview.py --bin target/debug/testwash --sync-readme
  python3 scripts/gen_report_preview.py --bin target/debug/testwash --check
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import textwrap
from pathlib import Path
from xml.sax.saxutils import escape

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_OUT = REPO_ROOT / "docs" / "report-preview.svg"
README_PATH = REPO_ROOT / "README.md"


def run_demo_json(binary: str | None) -> dict:
    if binary:
        cmd = [binary, "--demo", "--format", "json"]
    else:
        cmd = ["cargo", "run", "--quiet", "--locked", "--", "--demo", "--format", "json"]
    proc = subprocess.run(cmd, cwd=REPO_ROOT, capture_output=True, text=True)
    if proc.returncode not in (0, 1):
        raise RuntimeError(
            f"testwash --demo failed (rc={proc.returncode}): {proc.stderr.strip()}"
        )
    return json.loads(proc.stdout)


def wrap_lines(text: str, width: int, max_lines: int = 3) -> list[str]:
    clean = " ".join(text.split())
    lines = textwrap.wrap(clean, width=width, break_long_words=True, break_on_hyphens=False)
    if not lines:
        return [""]
    if len(lines) > max_lines:
        lines = lines[:max_lines]
        if len(lines[-1]) >= 3:
            lines[-1] = lines[-1][:-1] + "…"
    return lines


def render_svg(data: dict) -> str:
    version = str(data.get("version", "0.0.0"))
    summary = data.get("summary", {})
    findings = data.get("findings", [])

    files_scanned = int(summary.get("files_scanned", 0))
    total = int(summary.get("total", len(findings)))
    errors = int(summary.get("errors", 0))
    warnings = int(summary.get("warnings", 0))

    badge_text = "ERRORS FOUND" if errors > 0 else ("WARNINGS FOUND" if warnings > 0 else "CLEAN")
    badge_w = max(130, len(badge_text) * 8 + 30)

    W = 920
    PAD = 28
    INNER_W = W - PAD * 2

    # Pre-compute row heights so cards and text never clip.
    col_level = PAD + 14
    col_rule = PAD + 104
    col_loc = PAD + 314
    col_detail = PAD + 484
    detail_w = W - PAD - col_detail - 16
    ev_box_chars = max(36, int((detail_w - 20) / 6.7))
    msg_chars = max(36, int(detail_w / 6.9))

    rows_layout = []
    for f in findings:
        msg_lines = wrap_lines(str(f.get("message", "")), msg_chars, max_lines=3)
        ev_raw = str(f.get("evidence", ""))
        ev_lines = wrap_lines(ev_raw, ev_box_chars, max_lines=2) if ev_raw else []
        ev_h = (len(ev_lines) * 15 + 14) if ev_lines else 0
        row_h = max(62, 16 + len(msg_lines) * 16 + (8 + ev_h if ev_h else 0) + 14)
        rows_layout.append((f, msg_lines, ev_lines, ev_h, row_h))

    header_y = 24
    header_h = 84
    cards_y = header_y + header_h + 18
    cards_h = 74
    table_y = cards_y + cards_h + 18
    table_head_h = 34
    table_body_h = sum(r[4] for r in rows_layout) if rows_layout else 56
    table_h = table_head_h + table_body_h
    footer_y = table_y + table_h + 24
    H = footer_y + 28

    parts: list[str] = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-label="testwash v{escape(version)} offline report preview">',
        "  <style>",
        "    text { font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Liberation Mono', monospace; }",
        "    .title { font-size: 20px; font-weight: 800; fill: #f4f4f4; letter-spacing: 1px; }",
        "    .sub { font-size: 11px; fill: #9e9e9e; letter-spacing: 0.6px; }",
        "    .label { font-size: 10px; font-weight: 700; fill: #8f8f8f; letter-spacing: 0.8px; }",
        "    .stat { font-size: 26px; font-weight: 800; fill: #f4f4f4; }",
        "    .th { font-size: 10px; font-weight: 700; fill: #b0b0b0; letter-spacing: 0.8px; }",
        "    .cell { font-size: 11.5px; fill: #e6e6e6; }",
        "    .msg { font-size: 11.5px; font-weight: 700; fill: #f2f2f2; }",
        "    .ev { font-size: 11px; fill: #d0d0d0; }",
        "    .badge-txt { font-size: 10.5px; font-weight: 800; fill: #0d0d0d; letter-spacing: 0.6px; }",
        "    .lvl-txt { font-size: 10px; font-weight: 800; fill: #0d0d0d; letter-spacing: 0.4px; }",
        "    .foot { font-size: 10px; fill: #767676; letter-spacing: 0.7px; }",
        "  </style>",
        f'  <rect x="0" y="0" width="{W}" height="{H}" fill="#0a0a0a"/>',
        f'  <rect x="{PAD}" y="{header_y}" width="{INNER_W}" height="{header_h}" fill="#141414" stroke="#3a3a3a" stroke-width="2"/>',
        f'  <text x="{PAD + 20}" y="{header_y + 36}" class="title">[ TESTWASH :: REPORT ]</text>',
        f'  <text x="{PAD + 20}" y="{header_y + 58}" class="sub">OFFLINE STATIC GATE // ZERO LLM // v{escape(version)}</text>',
        f'  <rect x="{W - PAD - badge_w - 20}" y="{header_y + 26}" width="{badge_w}" height="32" fill="#f0f0f0"/>',
        f'  <text x="{W - PAD - badge_w / 2 - 20}" y="{header_y + 46}" text-anchor="middle" class="badge-txt">{escape(badge_text)}</text>',
    ]

    # 4 stat cards
    gap = 14
    card_w = (INNER_W - gap * 3) / 4
    stats = [
        ("FILES SCANNED", files_scanned),
        ("TOTAL FINDINGS", total),
        ("ERRORS", errors),
        ("WARNINGS", warnings),
    ]
    for idx, (lbl, val) in enumerate(stats):
        cx = PAD + idx * (card_w + gap)
        parts.extend(
            [
                f'  <rect x="{cx:.1f}" y="{cards_y}" width="{card_w:.1f}" height="{cards_h}" fill="#141414" stroke="#3a3a3a" stroke-width="1.5"/>',
                f'  <line x1="{cx:.1f}" y1="{cards_y + 1}" x2="{cx + card_w:.1f}" y2="{cards_y + 1}" stroke="#d8d8d8" stroke-width="2"/>',
                f'  <text x="{cx + 16:.1f}" y="{cards_y + 26}" class="label">{lbl}</text>',
                f'  <text x="{cx + 16:.1f}" y="{cards_y + 56}" class="stat">{val}</text>',
            ]
        )

    # Table container & header
    parts.extend(
        [
            f'  <rect x="{PAD}" y="{table_y}" width="{INNER_W}" height="{table_h}" fill="#111111" stroke="#3a3a3a" stroke-width="1.5"/>',
            f'  <rect x="{PAD}" y="{table_y}" width="{INNER_W}" height="{table_head_h}" fill="#181818" stroke="#3a3a3a" stroke-width="1"/>',
            f'  <text x="{col_level}" y="{table_y + 21}" class="th">LEVEL</text>',
            f'  <text x="{col_rule}" y="{table_y + 21}" class="th">RULE</text>',
            f'  <text x="{col_loc}" y="{table_y + 21}" class="th">LOCATION</text>',
            f'  <text x="{col_detail}" y="{table_y + 21}" class="th">DETAILS</text>',
        ]
    )

    ry = table_y + table_head_h
    if not rows_layout:
        parts.append(
            f'  <text x="{W / 2}" y="{ry + 32}" text-anchor="middle" class="cell">No test-weakening findings detected.</text>'
        )
    else:
        for idx, (f, msg_lines, ev_lines, ev_h, row_h) in enumerate(rows_layout):
            if idx > 0:
                parts.append(
                    f'  <line x1="{PAD}" y1="{ry}" x2="{W - PAD}" y2="{ry}" stroke="#262626" stroke-width="1"/>'
                )
            sev = str(f.get("severity", "error")).upper()
            pill_w = 68 if sev == "WARNING" else 56
            pill_fill = "#d8d8d8" if sev == "WARNING" else "#f5f5f5"
            parts.extend(
                [
                    f'  <rect x="{col_level}" y="{ry + 16}" width="{pill_w}" height="20" fill="{pill_fill}"/>',
                    f'  <text x="{col_level + pill_w / 2}" y="{ry + 30}" text-anchor="middle" class="lvl-txt">{escape(sev)}</text>',
                    f'  <text x="{col_rule}" y="{ry + 30}" class="cell">{escape(str(f.get("rule_id", "")))}</text>',
                    f'  <text x="{col_loc}" y="{ry + 30}" class="cell">{escape(str(f.get("file", "")))}:{escape(str(f.get("line", "")))}</text>',
                ]
            )
            my = ry + 26
            for ml in msg_lines:
                parts.append(f'  <text x="{col_detail}" y="{my}" class="msg">{escape(ml)}</text>')
                my += 16
            if ev_lines:
                by = my - 6
                parts.append(
                    f'  <rect x="{col_detail}" y="{by}" width="{detail_w}" height="{ev_h}" fill="#080808" stroke="#2d2d2d" stroke-width="1"/>'
                )
                ey = by + 18
                for el in ev_lines:
                    parts.append(f'  <text x="{col_detail + 10}" y="{ey}" class="ev">{escape(el)}</text>')
                    ey += 15
            ry += row_h

    parts.extend(
        [
            f'  <text x="{W / 2}" y="{footer_y + 6}" text-anchor="middle" class="foot">GENERATED LOCALLY BY TESTWASH // NO SCRIPTS // NO NETWORK // CSP: DEFAULT-SRC &apos;NONE&apos;</text>',
            "</svg>",
            "",
        ]
    )
    return "\n".join(parts)


def sync_readme(version: str) -> bool:
    if not README_PATH.is_file():
        return False
    original = README_PATH.read_text(encoding="utf-8")
    updated = re.sub(
        r"Echolonius/testwash@v\d+\.\d+\.\d+",
        f"Echolonius/testwash@v{version}",
        original,
    )
    updated = re.sub(
        r"(repo:\s*https://github\.com/Echolonius/testwash\s*\n\s*rev:\s*)v\d+\.\d+\.\d+",
        rf"\1v{version}",
        updated,
    )
    if updated != original:
        README_PATH.write_text(updated, encoding="utf-8")
        return True
    return False


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate docs/report-preview.svg from testwash --demo")
    parser.add_argument("--bin", dest="binary", help="Path to testwash binary (defaults to cargo run)")
    parser.add_argument("--output", default=str(DEFAULT_OUT), help="Output SVG path")
    parser.add_argument("--sync-readme", action="store_true", help="Also sync version pins in README.md")
    parser.add_argument("--check", action="store_true", help="Fail with exit 1 if output SVG is out of date")
    args = parser.parse_args()

    data = run_demo_json(args.binary)
    version = str(data.get("version", "0.0.0"))
    svg = render_svg(data)
    out_path = Path(args.output)

    if args.check:
        if not out_path.is_file() or out_path.read_text(encoding="utf-8") != svg:
            print(
                f"{out_path} is out of date for v{version}. Run: python3 scripts/gen_report_preview.py --sync-readme",
                file=sys.stderr,
            )
            return 1
        print(f"{out_path} is up to date (v{version}).")
        return 0

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(svg, encoding="utf-8")
    print(f"Wrote {out_path} (v{version}, {len(svg)} bytes)")

    if args.sync_readme:
        changed = sync_readme(version)
        print("Updated README.md version pins." if changed else "README.md version pins already up to date.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
