# Module: `scripts`

## Purpose
This directory contains the build pipeline, validation logic, and a collection of ad-hoc debugging utilities for generating a university course timetable web application. The core functionality involves parsing PDF timetables (using `fitz`/PyMuPDF), extracting structured data (courses, groups, rooms, time slots), and compiling this into JSON artifacts (`public/data.json`) consumed by the frontend. The `_dbg_*` files are ephemeral scripts used during development to inspect PDF geometry, text extraction results, and intermediate data structures.

## Key Files
- **`build.py`** (43 KB): The primary entry point for data generation. Contains functions for PDF page geometry analysis (`pdf_page_geometry`), line extraction (`pdf_page_lines`), legend parsing (`parse_legend_text`), token merging (`merge_tokens`, `extract_tokens`), and entry construction (`build_entries_pdf`). Defines constants like `TIMETABLE_PDF` and `DAY_KEYS`.
- **`validate.py`** (10 KB): Validation script to ensure the integrity of the generated data against expected schemas or business rules.
- **`_dbg_*.py`**: A suite of diagnostic scripts:
  - `_dbg_chars.py`: Inspects non-CJK characters and token extraction on specific pages.
  - `_dbg_ids.py`: Compares group IDs between source plans (`data/plans.json`) and output (`public/data.json`).
  - `_dbg_last.py`: Checks legend parsing and specific course entries (e.g., "文体", "中医文化") across multiple pages.
  - `_dbg_leg2.py` / `_dbg_legend.py`: Debugs legend area detection and word sorting within legend bounds.
  - `_dbg_p12.py` / `_dbg_p12b.py` / `_dbg_p16.py`: Detailed inspection of page 12 and 16 geometry, column boundaries, period Y-coordinates, and raw word positions relative to grid lines.
  - `_dbg_s1.json`: Large snapshot of S1 semester data for reference/debugging.
- **`_inspect_*.py`**: Scripts for high-level inspection of input PDFs and output text dumps.
- **`_proto_grid.py`**: Prototype code for grid layout calculations.

## Interfaces and Data Flow
1. **Input**: 
   - Source PDFs referenced via `B.TIMETABLE_PDF`.
   - Reference plans in `data/plans.json`.
2. **Processing (`build.py`)**:
   - Opens PDF using `fitz`.
   - For each relevant page:
     - Determines geometry (`yhead`, `colx`, `period_y`, `legend_y`).
     - Extracts text lines and legend blocks.
     - Parses legend to map colors/symbols to metadata.
     - Constructs `entries` by associating text tokens with day/time slots based on geometric proximity.
3. **Output**:
   - Generates `public/data.json` containing structured timetable data (groups, entries, courses).
   - Intermediate debug outputs often print to stdout or write to `_inspect_out.txt`.

## Conventions
- **Debug Script Prefix**: All temporary diagnostic scripts use the `_dbg_` prefix. They are not part of the production build pipeline.
- **Path Manipulation**: Debug scripts explicitly insert `"scripts"` into `sys.path` to import `build.py` as module `B`.
- **Encoding Handling**: Scripts force UTF-8 encoding for `sys.stdout` using `io.TextIOWrapper` to correctly display Chinese characters in terminal outputs.
- **Hardcoded References**: Debug scripts frequently hardcode specific page indices (e.g., `doc[12]`, `doc[16]`) and search strings (e.g., "教室", "岳阳") for targeted investigation.
- **Module Import**: `build.py` is imported as `B` in debug contexts to access internal helper functions without exposing them publicly.

## Pitfalls
- **Ephemeral Nature of Debug Scripts**: The `_dbg_*` files are highly context-dependent, referencing specific page numbers and data states that may change after subsequent builds. They should not be relied upon for long-term maintenance or automated testing.
- **Geometry Sensitivity**: `build.py` relies heavily on precise PDF coordinate calculations (`colx`, `period_y`). Small changes in PDF layout or rendering engine behavior can break extraction logic, requiring updates to `pdf_page_geometry` or related helpers.
- **Tokenization Complexity**: The `extract_tokens` and `merge_tokens` functions handle complex cases involving CJK vs. non-CJK characters and multi-line course names. Misinterpretation here leads to incorrect room/time associations.
- **Data Consistency Checks**: `_dbg_ids.py` highlights potential mismatches between `data/plans.json` and `public/data.json`. Ensure these sources remain synchronized if manual edits are made.
- **Large JSON Snapshots**: `_dbg_s1.json` is >200KB. Avoid committing unnecessary large debug snapshots to version control; they clutter the repository and slow down operations.
