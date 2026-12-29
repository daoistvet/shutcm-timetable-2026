# -*- coding: utf-8 -*-
"""Scratch: dump structure of the input xls files for inspection."""
import sys
import xlrd
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
INPUT = Path(__file__).resolve().parent.parent / "input"

for f in sorted(INPUT.glob("*.xls")):
    print("=" * 70)
    print("FILE:", f.name)
    wb = xlrd.open_workbook(str(f))
    print("sheets:", wb.sheet_names())
    for sh in wb.sheets():
        print(f"\n--- sheet '{sh.name}' rows={sh.nrows} cols={sh.ncols}")
        nrows = min(sh.nrows, 60)
        for r in range(nrows):
            vals = []
            for c in range(sh.ncols):
                t = sh.cell_type(r, c)
                v = sh.cell_value(r, c)
                if t in (xlrd.XL_CELL_EMPTY, xlrd.XL_CELL_BLANK):
                    continue
                s = str(v).replace("\n", "\\n")
                if len(s) > 60:
                    s = s[:60] + "…"
                vals.append(f"[{c}]{s}")
            if vals:
                print(f"r{r:02d}:", " | ".join(vals))
        if sh.nrows > nrows:
            print(f"... ({sh.nrows - nrows} more rows)")
