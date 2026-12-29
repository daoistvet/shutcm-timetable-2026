# -*- coding: utf-8 -*-
"""Scratch: prototype rebuilding the weekly grid from the S2 timetable PDF
using word coordinates, so we can confirm the parsing approach."""
import sys
import fitz
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
INPUT = Path(__file__).resolve().parent.parent / "input"
PDF = INPUT / "2026-2027-2国际学生推荐课表（教室更新）.pdf"
PAGE = int(sys.argv[1]) - 1 if len(sys.argv) > 1 else 0

doc = fitz.open(str(PDF))
page = doc[PAGE]
words = page.get_text("words")  # x0,y0,x1,y1,word,block,line,word_no
print("page", PAGE + 1, "words:", len(words), "rect:", page.rect)

# Show the left column (period labels) and header row to find geometry
ys = sorted({round(w[1]) for w in words})
print("\n-- distinct y tops (first 40):", ys[:40])
xs = sorted({round(w[0]) for w in words})
print("-- distinct x lefts (first 40):", xs[:40])

# Print words grouped by rounded y band to see row structure
from collections import defaultdict
rows = defaultdict(list)
for w in words:
    rows[round(w[1] / 6) * 6].append(w)
print("\n-- rows (yband -> [(x, text)]) --")
for y in sorted(rows):
    cells = sorted(rows[y], key=lambda w: w[0])
    print(y, [(round(w[0]), w[4]) for w in cells])
doc.close()
