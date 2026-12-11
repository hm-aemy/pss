#!/usr/bin/env python3

# SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz
#
# SPDX-License-Identifier: CC0-1.0

"""Extract the numbered code examples from the PSS specification PDF.

Usage (needs PyMuPDF: `pip install pymupdf`):
    python3 scripts/extract_spec_examples.py Portable_Test_Stimulus_Standard_v3.1.pdf tests/corpus/spec

Examples are typeset in a monospace font (Courier New) and followed by a
caption "Example N—Title". Walking backwards from each caption, we collect
consecutive lines made up only of monospace text (skipping page headers and
footers, so examples may span pages) and rebuild indentation from the
x-coordinates.

Two index files are written next to the examples:

* `index.tsv`: number, clause, file name and title of each example. The
  clause is the innermost numbered heading before the example's first line,
  taken from the PDF bookmarks.
* `clauses.tsv`: number and title of every numbered heading.

The output is copyrighted by Accellera: keep it local (it is git-ignored).
"""

import re
import sys
from pathlib import Path

import pymupdf

CAPTION = re.compile(r"^Example (\d+)—(.*)$")
OTHER_CAPTION = re.compile(r"^(Example|Syntax|Table|Figure) \d+—")
PAGE_JUNK = re.compile(
    r"^(Copyright © \d{4} Accellera.*|Portable Test and Stimulus Standard \d.*|\d+)$"
)
# Captions whose code is not PSS (written with a .txt extension).
NON_PSS = re.compile(r"\bC\b|C\+\+|SystemVerilog|tool output|pre-processor")
# Numbered bookmarks: "11.3.1 Action traversal statement" or "4. Lexical ...".
HEADING = re.compile(r"^(\d+(?:\.\d+)*)\.? (.*)$")


def is_mono(font: str) -> bool:
    return any(m in font for m in ("Courier", "Consolas", "Mono"))


class Line:
    def __init__(self, page: int, y: float, spans: list):
        self.page = page
        self.y = y
        self.spans = sorted(spans, key=lambda s: s["bbox"][0])
        self.text = "".join(s["text"] for s in self.spans).strip()
        visible = [s for s in self.spans if s["text"].strip()]
        # Whitespace-only rows are neutral (they occur inside code blocks).
        # The PDF occasionally sets a stray brace of a code line in a
        # proportional font; tolerate punctuation-only non-mono spans.
        stray = "".join(s["text"] for s in visible if not is_mono(s["font"]))
        has_mono = any(is_mono(s["font"]) for s in visible)
        self.mono = not stray or (has_mono and not stray.strip("{}();, "))
        # Bulleted lists in the prose set their items, and the em-dash bullet
        # itself, in Courier. When such a list ends a page and an example
        # starts the next one, the list would be taken as part of the example.
        if self.text.startswith("—"):
            self.mono = False
        self.x0 = self.spans[0]["bbox"][0]
        self.size = max(s["size"] for s in self.spans)

    def render(self, x_origin: float, char_w: float) -> str:
        out = ""
        for s in self.spans:
            col = max(0, round((s["bbox"][0] - x_origin) / char_w))
            if len(out) < col:
                out += " " * (col - len(out))
            out += s["text"]
        return out.rstrip()


def page_lines(doc) -> list[Line]:
    lines: list[Line] = []
    for pno, page in enumerate(doc):
        rows: dict[float, list] = {}
        for block in page.get_text("dict")["blocks"]:
            for line in block.get("lines", []):
                for span in line["spans"]:
                    if not span["text"]:
                        continue
                    y = span["origin"][1]  # baseline
                    key = next((k for k in rows if abs(k - y) <= 1.5), y)
                    rows.setdefault(key, []).append(span)
        for y in sorted(rows):
            lines.append(Line(pno, y, rows[y]))
    return lines


def headings(doc) -> list[tuple[int, float, str, str]]:
    """The numbered bookmarks as (page, y, number, title), in document order.

    Bookmark targets are in PDF coordinates (origin at the bottom left);
    `y` is converted to the top-down coordinates of `Line.y`.
    """
    out = []
    for _level, text, _page, dest in doc.get_toc(simple=False):
        m = HEADING.match(text)
        if not m or "to" not in dest:
            continue
        page = dest["page"]
        y = doc[page].rect.height - dest["to"].y
        out.append((page, y, m.group(1), m.group(2).strip()))
    return out


def clause_of(heads: list[tuple[int, float, str, str]], line: Line) -> str:
    """The number of the innermost heading before `line`."""
    current = ""
    for page, y, number, _title in heads:
        if (page, y) > (line.page, line.y):
            break
        current = number
    return current


def extract(lines: list[Line]):
    for i, line in enumerate(lines):
        m = CAPTION.match(line.text)
        if not m or line.mono or "....." in line.text:  # skip list of examples
            continue
        num = int(m.group(1))
        title = re.sub(r"\s*\((?i:cont)\.?\)?\s*$", "", m.group(2)).strip()
        block: list[Line] = []
        j = i - 1
        while j >= 0:
            prev = lines[j]
            if PAGE_JUNK.match(prev.text):
                j -= 1
                continue
            if not prev.mono or OTHER_CAPTION.match(prev.text):
                break
            block.append(prev)
            j -= 1
        block.reverse()
        yield num, title, block


def render(block: list[Line]) -> str:
    block = [l for l in block if l.text] and block
    while block and not block[0].text:
        block = block[1:]
    while block and not block[-1].text:
        block = block[:-1]
    char_w = 0.6 * block[0].size  # Courier advance width
    x_origin = min(l.x0 for l in block)
    line_h = block[0].size * 1.15
    out: list[str] = []
    for k, l in enumerate(block):
        if k > 0 and l.page == block[k - 1].page:
            gap = l.y - block[k - 1].y
            out.extend([""] * min(2, max(0, round(gap / line_h) - 1)))
        out.append(l.render(x_origin, char_w))
    return clean_typography("\n".join(out) + "\n")


# The PDF turns straight quotes into curly ones; PSS only knows the straight.
QUOTES = str.maketrans({"“": '"', "”": '"', "‘": "'", "’": "'"})


def clean_typography(code: str) -> str:
    """Undoes the typesetting of the PDF so that the examples lex as PSS.

    `…` marks code that the spec leaves out. It becomes a comment, which
    keeps the meaning and is valid PSS.
    """
    return code.translate(QUOTES).replace("…", "/*…*/")


def main() -> None:
    pdf, dest = Path(sys.argv[1]), Path(sys.argv[2])
    dest.mkdir(parents=True, exist_ok=True)
    doc = pymupdf.open(pdf)
    lines = page_lines(doc)
    heads = headings(doc)
    examples: dict[int, tuple[str, list[Line]]] = {}
    for num, title, block in extract(lines):
        # Examples split over pages have "(cont.)" captions: concatenate.
        prev_title, prev_block = examples.get(num, (title, []))
        examples[num] = (prev_title, prev_block + block)
    empty = []
    index = []
    for num, (title, block) in sorted(examples.items()):
        if not any(l.text for l in block):
            empty.append(num)
            continue
        ext = "txt" if NON_PSS.search(title) else "pss"
        name = f"example_{num:03}.{ext}"
        header = f"// Example {num}: {title}\n"
        (dest / name).write_text(header + render(block), encoding="utf-8")
        index.append(f"{num}\t{clause_of(heads, block[0])}\t{name}\t{title}\n")
    (dest / "index.tsv").write_text("".join(index), encoding="utf-8")
    (dest / "clauses.tsv").write_text(
        "".join(f"{number}\t{title}\n" for _, _, number, title in heads), encoding="utf-8"
    )
    print(f"wrote {len(examples) - len(empty)} examples to {dest}")
    if empty:
        print(f"no code found for examples: {empty}")


if __name__ == "__main__":
    main()
