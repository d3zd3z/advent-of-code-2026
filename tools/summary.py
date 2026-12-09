#!/usr/bin/env python3
"""Tabulate cost, active time and output tokens per model per day.

Reads reports/day-NN-MODEL-transcripts.md (written by transcript_report.py)
and prints Markdown tables. Standard library only; run with `python3 -I`.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODELS = ("haiku", "sonnet", "opus", "fable", "glm", "kimi", "kimi31", "qwen4a3b", "qwen4max")
NAMES = {"haiku": "Haiku 5.5", "sonnet": "Sonnet 5.5", "opus": "Opus 5.5", "fable": "Fable 5.2", "glm": "GLM 5.4", "kimi": "Kimi K3", "kimi31": "Kimi K3.1 Pro", "qwen4a3b": "Qwen 4 35B-A3B", "qwen4max": "Qwen 4 Max"}


def parse(path):
    text = path.read_text()
    cost = sum(float(c) for c in re.findall(r"\*\*Cost[^$]*\$([\d.]+)\*\*", text))
    secs = 0
    for m, s in re.findall(r"Active time: (?:(\d+)m)?(\d+)s", text):
        secs += int(m or 0) * 60 + int(s)
    out = 0
    for row in re.findall(r"^\| [\w./-]+ \(transcript check\) \| [\d,]+ \| ([\d,]+) \|", text, re.M):
        out += int(row.replace(",", ""))
    return cost, secs, out


def fmt_t(s):
    return f"{s // 60}m{s % 60:02d}s" if s >= 60 else f"{s}s"


days = sorted({int(p.name[4:6]) for p in (ROOT / "reports").glob("day-??-*-transcripts.md")})
data = {}
for d in days:
    for m in MODELS:
        p = ROOT / "reports" / f"day-{d:02d}-{m}-transcripts.md"
        if p.exists():
            data[d, m] = parse(p)

for title, idx, f in (("Cost (USD)", 0, lambda v: f"${v:.3f}"),
                      ("Active time", 1, fmt_t),
                      ("Output tokens", 2, lambda v: f"{v:,}")):
    print(f"### {title}\n")
    print("| Day | " + " | ".join(NAMES[m] for m in MODELS) + " |")
    print("|---|" + "---:|" * len(MODELS))
    for d in days:
        print(f"| {d} | " + " | ".join(f(data[d, m][idx]) if (d, m) in data else "" for m in MODELS) + " |")
    sub = [d for d in days if d >= 2]
    print(f"| **2-{days[-1]} total** | " + " | ".join(
        f"**{f(sum(data[d, m][idx] for d in sub if (d, m) in data))}**" for m in MODELS) + " |")
    print()
