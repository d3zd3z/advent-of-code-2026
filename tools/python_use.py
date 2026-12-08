#!/usr/bin/env python3
"""List python3 invocations in a transcript and what they appear to do.

Usage: python_use.py TRANSCRIPT.jsonl

For each Bash call that runs python3, prints whether the script writes a Rust
source file (an edit) and whether it prints anything (possible computation),
followed by the script's first non-string lines for a quick look.
Standard library only; run with `python3 -I`.
"""
import json
import re
import sys


def main(path):
    n = 0
    for line in open(path):
        r = json.loads(line)
        if r.get("type") != "assistant":
            continue
        for b in r["message"]["content"]:
            if b.get("type") != "tool_use" or b["name"] != "Bash":
                continue
            cmd = b["input"].get("command", "")
            if "python" not in cmd:
                continue
            n += 1
            m = re.search(r"python3?\s+-\s*<<\s*'?(\w+)'?[^\n]*\n(.*?)\n?^\1$", cmd, re.S | re.M)
            body = m.group(2) if m else cmd
            if (m and not body.strip()) or (not m and re.search(r"python3?\s+-c\s+['\"]?(1|pass)['\"]?(\s|$)", cmd)):
                print(f"  python call {n}: no-op (empty script or `python3 -c 1`) -> harmless")
                continue
            writes_rs = bool(re.search(r"\.(rs|md)['\"]", body)) and "write(" in body
            prints = "print(" in body
            verdict = "edit of Rust source or answers.md" if writes_rs and not prints else "CHECK"
            print(f"  python call {n}: writes .rs={writes_rs} prints={prints} -> {verdict}")
            if verdict == "CHECK":
                print("    " + body[:400].replace("\n", "\n    "))
    if not n:
        print("  no python calls")


if __name__ == "__main__":
    main(sys.argv[1])
