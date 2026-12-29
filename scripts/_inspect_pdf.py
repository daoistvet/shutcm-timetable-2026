# -*- coding: utf-8 -*-
"""Scratch: dump text of the input PDFs for inspection (PyMuPDF)."""
import sys
import fitz  # PyMuPDF
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
INPUT = Path(__file__).resolve().parent.parent / "input"

ONLY = sys.argv[1] if len(sys.argv) > 1 else None
MAXPAGES = int(sys.argv[2]) if len(sys.argv) > 2 else 99

for f in sorted(INPUT.glob("*.pdf")):
    if ONLY and ONLY not in f.name:
        continue
    print("=" * 78)
    print("FILE:", f.name)
    doc = fitz.open(str(f))
    print("pages:", doc.page_count)
    for pi in range(min(doc.page_count, MAXPAGES)):
        page = doc[pi]
        print(f"\n----- page {pi + 1} -----")
        print(page.get_text("text"))
    doc.close()
