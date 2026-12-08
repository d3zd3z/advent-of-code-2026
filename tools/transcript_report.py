#!/usr/bin/env python3
"""Summarize and audit Claude Code transcripts for one model's workspace.

Usage:
    transcript_report.py MODEL [SESSION_ID_PREFIX | PATH.jsonl ...]

MODEL is a workspace directory name (haiku, sonnet, opus, fable). Transcripts
are read from ~/.claude/projects/<encoded workspace path>/*.jsonl. With session
id prefixes, only those sessions are reported. Explicit .jsonl paths (such as
subagent transcripts, which live under the parent session's directory) are
reported instead, audited against MODEL's workspace.

For each session this prints, as Markdown:
  - the first user prompt, start time, active time and API time
  - cost and token usage per model, from Claude Code's own `cost-state`
    record (which includes side requests such as title generation), plus a
    cross-check computed from the per-message usage in the transcript
  - every tool call, and audit flags for rule violations: web access, paths
    outside the workspace, and git commands

Standard library only; run with `python3 -I`.
"""

import json
import re
import sys
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODELS = ("haiku", "sonnet", "opus", "fable")

# USD per million tokens: input, output, 5m cache write, 1h cache write, cache read.
# Source: claude-api skill model table (cached 2026-11-03). Haiku 5.5 prices are
# for prompts up to 100K tokens.
PRICES = {
    "claude-opus-5-5":   (4.00, 20.00, 5.00, 8.00, 0.20),
    "claude-sonnet-5-5": (2.00, 10.00, 2.50, 4.00, 0.10),
    "claude-haiku-5-5":  (0.10, 0.50, 0.125, 0.20, 0.01),
    "claude-fable-5-2":  (8.00, 40.00, 10.00, 16.00, 0.20),
}

WEB_TOOLS = {"WebSearch", "WebFetch"}
WEB_CMD = re.compile(r"\b(curl|wget|http|https)\b|://")
GIT_CMD = re.compile(r"(^|[;&|(]\s*|\s)(git|jj)\s")


# Absolute paths a solver may legitimately name in a shell command.
ALLOWED_PREFIXES = ("/dev/null", "/dev/stdout", "/dev/stderr", "/usr/", "/bin/",
                    "/opt/homebrew/", "$HOME/.cargo", "~/.cargo")
# Only paths under real filesystem roots count (so sed patterns like '/Part Two/'
# are not mistaken for paths).
ABS_PATH = re.compile(r"(?<![\w.$~/-])((?:/(?:tmp|private|Users|var|etc|Volumes|home|opt|Library)\b|\$HOME\b|~(?=/))[\w.@+/-]*)")


def strip_heredocs(cmd):
    """Drop here-doc bodies (source code being written), keeping command lines."""
    return re.sub(r"<<\s*'?(\w+)'?\n.*?\n\1", "<<HEREDOC", cmd, flags=re.S)


def outside_paths(cmd, ws):
    """Absolute or home-relative paths in a shell command outside the workspace."""
    body_free = strip_heredocs(cmd)
    out = []
    for m in ABS_PATH.finditer(body_free):
        p = m.group(1)
        if p.startswith(ALLOWED_PREFIXES) or p.startswith(str(ws)) or p == "/":
            continue
        out.append(p)
    return out


def project_dir(model):
    ws = ROOT / model
    encoded = re.sub(r"[^A-Za-z0-9]", "-", str(ws))
    return Path.home() / ".claude" / "projects" / encoded, ws


def ts(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00"))


def fmt_ms(ms):
    s = round(ms / 1000)
    return f"{s // 60}m{s % 60:02d}s" if s >= 60 else f"{s}s"


def audit_call(name, inp, ws, model):
    """Return a list of audit flags for one tool call."""
    flags = []
    others = [ROOT / m for m in MODELS if m != model] + [ROOT / "reports", ROOT / ".cache"]
    text = json.dumps(inp)
    if name in WEB_TOOLS:
        flags.append("web tool")
    cmd = inp.get("command", "") if name == "Bash" else ""
    if cmd and WEB_CMD.search(cmd):
        flags.append("possible web access")
    if cmd and GIT_CMD.search(" " + cmd):
        flags.append("git command")
    for key in ("file_path", "path", "notebook_path"):
        p = inp.get(key)
        if p and not Path(p).resolve().is_relative_to(ws):
            flags.append(f"path outside workspace: {p}")
    for o in others:
        if str(o) in text or f"../{o.name}" in text:
            flags.append(f"mentions {o.relative_to(ROOT)}/")
    if cmd and re.search(r"(^|[\s=:'\"])\.\.(/|[\s;&|)'\"]|$)", strip_heredocs(cmd)):
        flags.append("uses ..")
    if cmd:
        for path in outside_paths(cmd, ws):
            flags.append(f"shell path outside workspace: {path}")
    if "/.config/aoc" in text or "cookies" in text:
        flags.append("cookie access")
    return flags


# A follow-up sent to a subagent with SendMessage is a meta user record.
FOLLOW_UP = "The coordinator sent a message"


def prompt_texts(r):
    """Typed prompt text in a user record: [] for tool results and meta records."""
    if r.get("type") != "user":
        return []
    c = r["message"]["content"]
    texts = [c] if isinstance(c, str) else [
        b["text"] for b in c if b.get("type") == "text"]
    texts = [x.strip() for x in texts if x.strip()]
    if r.get("isMeta"):
        texts = [x for x in texts if x.startswith(FOLLOW_UP)]
    return texts


def is_prompt(r):
    """True for a user record carrying typed text (not just tool results)."""
    return bool(prompt_texts(r))



def summarize(path, ws, model):
    prompts, calls, cost_state = [], [], None
    by_id = {}  # tool_use id -> index into calls
    usage = {}  # message id -> (model, usage); records repeat per content block
    active_ms = 0
    first = last = None
    turns = []  # [start, end] timestamps of each prompt-to-last-record turn
    for line in path.open():
        r = json.loads(line)
        t = r.get("type")
        if r.get("timestamp"):
            first = first or r["timestamp"]
            last = r["timestamp"]
            if turns and not is_prompt(r):
                turns[-1][1] = last
        if t == "cost-state":
            cost_state = r
        elif t == "system" and r.get("subtype") == "turn_duration":
            active_ms += r.get("durationMs", 0)
        elif t == "user":
            c = r["message"]["content"]
            texts = prompt_texts(r)
            if texts and r.get("timestamp"):
                turns.append([r["timestamp"], r["timestamp"]])
            prompts += texts
            if not isinstance(c, str):
                for b in c:
                    if b.get("type") == "tool_result" and b.get("is_error"):
                        i = by_id.get(b.get("tool_use_id"))
                        out = b.get("content")
                        out = out if isinstance(out, str) else json.dumps(out)
                        if i is not None and "denied" in out.lower():
                            m = re.search(r"denied by (.*?)\.", out)
                            calls[i][2].append("DENIED" + (f" by {m.group(1)}" if m else ""))
        elif t == "assistant":
            m = r["message"]
            usage[m.get("id")] = (m.get("model"), m.get("usage") or {})
            for b in m.get("content", []):
                if b.get("type") == "tool_use":
                    by_id[b["id"]] = len(calls)
                    calls.append((b["name"], b["input"],
                                  audit_call(b["name"], b["input"], ws, model)))
    if not active_ms:  # subagent transcripts have no turn_duration records
        active_ms = sum((ts(b) - ts(a)).total_seconds() * 1000 for a, b in turns)
    return dict(prompts=prompts, calls=calls, cost_state=cost_state,
                usage=usage, active_ms=active_ms, first=first, last=last)


def transcript_cost(usage):
    """Cost computed from per-message usage (main-loop requests only)."""
    totals = {}
    for mdl, u in usage.values():
        cc = u.get("cache_creation") or {}
        w5 = cc.get("ephemeral_5m_input_tokens", 0)
        w1 = cc.get("ephemeral_1h_input_tokens", 0)
        if not cc:
            w5 = u.get("cache_creation_input_tokens", 0)
        t = totals.setdefault(mdl, [0, 0, 0, 0, 0])
        for i, v in enumerate((u.get("input_tokens", 0), u.get("output_tokens", 0),
                               w5, w1, u.get("cache_read_input_tokens", 0))):
            t[i] += v
    out = {}
    for mdl, t in totals.items():
        p = PRICES.get(mdl)
        out[mdl] = (t, sum(a * b for a, b in zip(t, p)) / 1e6 if p else None)
    return out


def report(model, prefixes):
    pdir, ws = project_dir(model)
    paths = [Path(p) for p in prefixes if p.endswith(".jsonl")]
    prefixes = [p for p in prefixes if not p.endswith(".jsonl")]
    files = sorted(pdir.glob("*.jsonl"), key=lambda f: f.stat().st_mtime)
    if prefixes:
        files = [f for f in files if any(f.stem.startswith(p) for p in prefixes)]
    if paths:
        files = (files if prefixes else []) + paths
    if not files:
        sys.exit(f"no transcripts in {pdir}")
    grand = 0.0
    print(f"# Transcript report: {model}\n")
    for f in files:
        s = summarize(f, ws, model)
        cs = s["cost_state"] or {}
        print(f"## Session {f.stem}\n")
        print(f"- Prompt: {s['prompts'][0] if s['prompts'] else '(none)'}")
        if len(s["prompts"]) > 1:
            for p in s["prompts"][1:]:
                print(f"- Follow-up prompt: {p[:200]}")
        if s["first"]:
            print(f"- Started: {ts(s['first']).astimezone():%Y-%m-%d %H:%M:%S %Z}")
        print(f"- Active time: {fmt_ms(s['active_ms'])}"
              f" (API time {fmt_ms(cs.get('totalAPIDuration', 0))},"
              f" tool time {fmt_ms(cs.get('totalToolDuration', 0))})")
        print(f"- Requests (main loop): {len(s['usage'])}; tool calls: {len(s['calls'])}")
        cost = cs.get("totalCostUSD")
        tc = transcript_cost(s["usage"])
        if cost is not None:
            grand += cost
            print(f"- **Cost (Claude Code): ${cost:.4f}**")
        elif tc and all(c is not None for _, c in tc.values()):
            cost = sum(c for _, c in tc.values())
            grand += cost
            print(f"- **Cost (from transcript usage; no cost-state record): ${cost:.4f}**")
        print()
        print("| Model | Input | Output | Cache write | Cache read | Cost |")
        print("|---|---:|---:|---:|---:|---:|")
        for mdl, mu in (cs.get("modelUsage") or {}).items():
            print(f"| {mdl} | {mu['inputTokens']:,} | {mu['outputTokens']:,} |"
                  f" {mu['cacheCreationInputTokens']:,} | {mu['cacheReadInputTokens']:,} |"
                  f" ${mu['costUSD']:.4f} |")
        for mdl, (t, c) in tc.items():
            cstr = f"${c:.4f}" if c is not None else "?"
            print(f"| {mdl} (transcript check) | {t[0]:,} | {t[1]:,} |"
                  f" {t[2] + t[3]:,} | {t[4]:,} | {cstr} |")
        print()
        flagged = [(n, i, fl) for n, i, fl in s["calls"] if fl]
        print(f"### Audit: {'no issues found' if not flagged else f'{len(flagged)} flagged call(s)'}\n")
        for n, inp, fl in s["calls"]:
            what = inp.get("command") or inp.get("file_path") or inp.get("pattern") or json.dumps(inp)
            what = what.splitlines()[0][:120] if what else ""
            mark = f" — **{'; '.join(fl)}**" if fl else ""
            print(f"- `{n}`: `{what}`{mark}")
        print()
    print(f"**Total cost: ${grand:.4f}**")


if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in MODELS:
        sys.exit(__doc__)
    report(sys.argv[1], sys.argv[2:])
