#!/usr/bin/env python3
"""Extract puzzle text and known answers from an Advent of Code day page.

Usage:
    aoc_page.py markdown PAGE.html PARTS   # print parts 1..PARTS as Markdown
    aoc_page.py count PAGE.html            # print number of puzzle parts shown
    aoc_page.py answers PAGE.html          # print accepted answers, one per line
    aoc_page.py response PAGE.html         # print the main text of a submit reply

Only <article class="day-desc"> content is converted, so the "Your puzzle
answer was ..." paragraphs that follow a solved part never reach the models.
Standard library only; run with `python3 -I`.
"""

import re
import sys
from html.parser import HTMLParser

# Placeholder markers for <em> and <code>, resolved in PageParser._finish.
EM = "\x01"
CODE = "\x02"


class PageParser(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.articles = []      # Markdown text of each day-desc article
        self.answers = []       # text of <code> in "Your puzzle answer was"
        self.main_text = []     # plain text of every <article> (submit reply)
        self._out = None        # list collecting the current article's text
        self._depth = 0         # nesting depth inside the current article
        self._in_any_article = 0
        self._stack = []        # open inline tags inside the article
        self._pre = False
        self._p_text = None     # text of the current <p> outside articles
        self._p_code = []

    # --- helpers -----------------------------------------------------------
    def _emit(self, s):
        if self._out is not None:
            self._out.append(s)

    def _in(self, tag):
        return tag in self._stack

    # --- parser callbacks --------------------------------------------------
    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "article":
            self._in_any_article += 1
            if "day-desc" in (a.get("class") or "").split():
                self._out = []
                self._depth = 0
                return
        if tag == "p" and self._out is None and not self._in_any_article:
            self._p_text = []
            self._p_code = []
        if self._out is None:
            return
        self._depth += 1
        self._stack.append(tag)
        if tag == "h2":
            self._emit("\n\n## ")
        elif tag == "p":
            self._emit("\n\n")
        elif tag == "pre":
            self._pre = True
            self._emit("\n\n```\n")
        elif tag == "code" and not self._pre:
            self._emit(CODE)
        elif tag == "em" and not self._pre:
            self._emit(EM)
        elif tag == "li":
            self._emit("\n- ")
        elif tag in ("ul", "ol"):
            self._emit("\n")
        elif tag == "a":
            self._href = a.get("href", "")
            if self._href.startswith("/"):
                self._href = "https://adventofcode.com" + self._href
            self._emit("[")
        elif tag == "br":
            self._emit("  \n")

    def handle_endtag(self, tag):
        if tag == "article":
            if self._out is not None and self._depth == 0:
                self.articles.append(self._finish(self._out))
                self._out = None
            self._in_any_article = max(0, self._in_any_article - 1)
            return
        if tag == "p" and self._p_text is not None:
            text = "".join(self._p_text)
            if text.strip().startswith("Your puzzle answer was") and self._p_code:
                self.answers.append(self._p_code[0])
            self._p_text = None
        if self._out is None:
            return
        # Close back to the matching open tag (HTML may omit some end tags).
        while self._stack:
            top = self._stack.pop()
            self._depth -= 1
            self._close(top)
            if top == tag:
                break

    def _close(self, tag):
        if tag == "pre":
            self._pre = False
            if self._out and not self._out[-1].endswith("\n"):
                self._emit("\n")
            self._emit("```")
        elif tag == "code" and not self._pre:
            self._emit(CODE)
        elif tag == "em" and not self._pre:
            self._emit(EM)
        elif tag == "a":
            self._emit(f"]({self._href})")

    def handle_data(self, data):
        if self._in_any_article:
            self.main_text.append(data)
        if self._p_text is not None:
            self._p_text.append(data)
            if self._p_code is not None and self.lasttag == "code":
                self._p_code.append(data.strip())
        if self._out is not None:
            if not self._pre:
                data = re.sub(r"\s+", " ", data)
            self._emit(data)

    @staticmethod
    def _finish(parts):
        text = "".join(parts)
        # Emphasised code, in either nesting order, becomes bold code.
        text = re.sub(f"{CODE}{EM}(.*?){EM}{CODE}", r"**`\1`**", text)
        text = re.sub(f"{EM}{CODE}(.*?){CODE}{EM}", r"**`\1`**", text)
        text = text.replace(CODE, "`").replace(EM, "*")
        text = re.sub(r"## --- (.*?) ---", r"## \1", text)
        text = re.sub(r"[ \t]+\n", "\n", text)
        text = re.sub(r"\n{3,}", "\n\n", text)
        return text.strip() + "\n"


def parse(path):
    with open(path, encoding="utf-8") as f:
        p = PageParser()
        p.feed(f.read())
        p.close()
    return p


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    cmd, path = argv[1], argv[2]
    page = parse(path)
    if cmd == "count":
        print(len(page.articles))
    elif cmd == "markdown":
        parts = int(argv[3])
        if len(page.articles) < parts:
            sys.exit(f"page has only {len(page.articles)} part(s)")
        body = "\n".join(page.articles[:parts])
        # First heading is the day title: make it the document title.
        body = body.replace("## ", "# ", 1)
        sys.stdout.write(body)
    elif cmd == "answers":
        for a in page.answers:
            print(a)
    elif cmd == "response":
        text = re.sub(r"\s+", " ", "".join(page.main_text)).strip()
        print(text)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv)
