#!/usr/bin/env python3
"""Transcript report and audit for opencode solver sessions.

Usage: python3 -I tools/opencode/oc_report.py NAME DAY [DAY ...]

Reads the session exports written by run_day.sh (OC_BASE/logs/NAME-dayNN.json,
outside the repo because they hold puzzle text and input) and prints, per
day, the same kind of report transcript_report.py gives for Claude sessions:
prompts, active time, requests, tokens, cost, and every tool call with audit
flags. Cost is opencode's own estimate from its model price table.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from transcript_report import audit_call, fmt_ms  # noqa: E402

OC_BASE = ROOT.parent / "2026-opencode"
DENIED = re.compile(r"Operation not permitted|Permission denied: |permission\.rejected")


def tool_view(c, ws):
    """Map an opencode tool part to (Claude-style name, input) for audit_call.

    opencode tools resolve relative paths against the workspace, so do the
    same here (audit_call would otherwise resolve them against our cwd).
    """
    name, inp = c.get("name"), dict(c.get("state", {}).get("input") or {})
    if name in ("shell", "bash"):
        return "Bash", inp
    p = inp.get("path")
    if p and not Path(p).is_absolute():
        inp["path"] = str(ws / p)
    return name, inp


def python_check(cmd):
    """Classify a python call: None if not python, else a flag or ''."""
    if not re.search(r"\bpython3?\b", cmd):
        return None
    body = cmd
    writes = re.search(r"\.(rs|md|toml)['\"]", body) and ("write(" in body or "write_text(" in body)
    prints = "print(" in body
    if writes and not prints:
        return ""
    return "python call: review"


def summarize(path, ws, name):
    d = json.load(open(path))
    msgs = d["messages"]
    prompts, calls, requests = [], [], 0
    tok = {"input": 0, "output": 0, "reasoning": 0, "read": 0, "write": 0}
    cost = 0.0
    turns, cur = [], None
    for m in msgs:
        t = m.get("time", {})
        if m.get("type") in (None, "user") and "text" in m:
            prompts.append(m["text"])
            cur = [t.get("created"), t.get("created")]
            turns.append(cur)
            continue
        if m.get("type") == "assistant":
            requests += 1
            cost += m.get("cost") or 0
            k = m.get("tokens") or {}
            for f in ("input", "output", "reasoning"):
                tok[f] += k.get(f, 0)
            tok["read"] += (k.get("cache") or {}).get("read", 0)
            tok["write"] += (k.get("cache") or {}).get("write", 0)
            if cur and t.get("completed"):
                cur[1] = max(cur[1], t["completed"])
            for c in m.get("content") or []:
                if c.get("type") != "tool":
                    continue
                n, inp = tool_view(c, ws)
                flags = audit_call(n, inp, ws, name)
                st = c.get("state", {})
                out = json.dumps(st.get("error") or st.get("content") or "")
                if DENIED.search(out):
                    flags.append("DENIED (sandbox or permission rule)")
                pc = python_check(inp.get("command", "")) if n == "Bash" else None
                if pc:
                    flags.append(pc)
                calls.append((c.get("name"), inp, flags))
    active = sum(e - s for s, e in turns if s and e)
    return dict(info=d["info"], prompts=prompts, calls=calls, requests=requests,
                tok=tok, cost=cost, active=active)


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    name, days = sys.argv[1], [int(x) for x in sys.argv[2:]]
    ws = OC_BASE / name
    for day in days:
        path = OC_BASE / "logs" / f"{name}-day{day:02d}.json"
        s = summarize(path, ws, name)
        mdl = s["info"]["model"]["id"]
        out = [f"# Transcript report: {name}\n", f"## Session {s['info']['id']} (opencode)\n"]
        out.append(f"- Prompt: {s['prompts'][0] if s['prompts'] else '(none)'}")
        for p in s["prompts"][1:]:
            out.append(f"- Follow-up prompt: {p[:200]}")
        out.append(f"- Active time: {fmt_ms(s['active'])}")
        out.append(f"- Requests (main loop): {s['requests']}; tool calls: {len(s['calls'])}")
        out.append(f"- **Cost (opencode estimate): ${s['cost']:.4f}**\n")
        t = s["tok"]
        out.append("| Model | Input | Output | Reasoning | Cache write | Cache read | Cost |")
        out.append("|---|---:|---:|---:|---:|---:|---:|")
        out.append(f"| {mdl} (transcript check) | {t['input']:,} | {t['output'] + t['reasoning']:,} |"
                   f" {t['reasoning']:,} | {t['write']:,} | {t['read']:,} | ${s['cost']:.4f} |\n")
        flagged = [c for c in s["calls"] if c[2]]
        out.append(f"### Audit: {'no issues found' if not flagged else f'{len(flagged)} flagged call(s)'}\n")
        for n, inp, fl in s["calls"]:
            what = inp.get("command") or inp.get("path") or inp.get("pattern") or json.dumps(inp)
            what = what.splitlines()[0][:120] if what else ""
            mark = f" — **{'; '.join(fl)}**" if fl else ""
            out.append(f"- `{n}`: `{what}`{mark}")
        text = "\n".join(out) + "\n"
        (ROOT / "reports" / f"day-{day:02d}-{name}-transcripts.md").write_text(text)
        print(f"day {day}: {fmt_ms(s['active'])}, {s['requests']} requests, {len(s['calls'])} tool calls, "
              f"{t['output'] + t['reasoning']:,} output tokens (incl. {t['reasoning']:,} reasoning), "
              f"${s['cost']:.4f}, audit: {len(flagged)} flagged")
        for n, inp, fl in flagged:
            print(f"   !! {n}: {(inp.get('command') or inp.get('path') or '')[:100]!r} -> {'; '.join(fl)}")


if __name__ == "__main__":
    main()
