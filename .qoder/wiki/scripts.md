# Module: scripts

## Purpose
The `scripts` module contains the build pipeline and diagnostic tooling for generating a university timetable application. The primary function is to extract structured schedule data from PDF timetables (using PyMuPDF/`fitz`) and HTML course lists, normalize Chinese academic terminology (days, periods, weeks, rooms), and output JSON data consumed by the frontend (`public/data.json`). It also includes extensive debugging utilities for inspecting PDF geometry, text extraction accuracy, and data mapping consistency.

## Key files
- **`build.py`**: Core engine. Contains functions for PDF parsing (`pdf_page_lines`, `pdf_page_geometry`, `parse_legend_text`), token extraction (`extract_tokens`, `merge_tokens`), and data assembly. Defines constants like `TIMETABLE_PDF` and `DAY_KEYS`.
- **`validate.py`**: Data integrity checks ensuring generated JSON matches expected schemas or source constraints.
- **`_dbg_*.py`**: A suite of ad-hoc debugging scripts targeting specific issues:
    - `_dbg_chars.py`: Inspects non-CJK characters and token merging logic in PDF lines.
    - `_dbg_ids.py`: Cross-references group IDs between `data/plans.json` and `public/data.json`.
    - `_dbg_jwiec.py`: Parses HTML-based course listings (likely from an external system) using regexes for days, periods, and rooms.
    - `_dbg_last.py`, `_dbg_leg2.py`, `_dbg_legend.py`, `_dbg_p12.py`: Visualize and debug PDF page layout, legend parsing, and word coordinate clustering on specific pages (e.g., p4, p12, p20).
- **`_inspect_input.py`**, **`_proto_grid.py`**: Utilities for raw input inspection and grid prototype testing.
- **Data Artifacts**:
    - `_dbg_s1.json`: Snapshot of parsed semester 1 data.
    - `_inspect_out.txt`: Raw output dump from inspection tools.
    - `_pdf_courselist.txt`, `_pdf_guide.txt`, `_pdf_timetable.txt`: Text extractions from source PDFs for reference.

## Interfaces and data flow
1. **Input Sources**:
   - **PDF Timetables**: Accessed via `B.TIMETABLE_PDF`. Pages are opened with `fitz.open()`.
   - **HTML Course Lists**: Parsed in `_dbg_jwiec.py` from file paths defined in `ROOT`.
   - **JSON Configs**: `data/plans.json` provides initial group definitions.

2. **Processing Pipeline** (`build.py`):
   - **Geometry Extraction**: `pdf_page_geometry(page)` returns y-coordinates for headers, period rows, and legends, plus x-coordinates for day columns (`colx`).
   - **Text Line Extraction**: `pdf_page_lines(doc[page_index])` returns `(day_lines_dict, legend_text, title)`. Words are clustered into lines based on Y-coordinate proximity.
   - **Tokenization**: `extract_tokens(line_string)` splits raw text into semantic tokens (course name, teacher, room, time). `merge_tokens()` handles fragmented CJK text.
   - **Legend Parsing**: `parse_legend_text(legend_str)` maps abbreviations/codes to full names or categories.

3. **Output**:
   - Generates `public/data.json` containing groups, entries, courses, and schedules.
   - Structure: `{ "groups": [ { "id": "...", "entries": [ { "course": "...", ... } ] } ] }`.

4. **Debugging Flow**:
   - Scripts import `build as B` to reuse parsing logic.
   - They often redirect `sys.stdout` to UTF-8 to handle Chinese characters correctly in console output.
   - Example: `_dbg_p12.py` prints raw word coordinates `(y, x)` to verify if text blocks align with expected column boundaries.

## Conventions
- **UTF-8 Enforcement**: All debug scripts explicitly wrap stdout: `sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8")` or use `sys.stdout.reconfigure(encoding="utf-8")`. This is critical due to mixed CJK/Latin content.
- **Path Manipulation**: Debug scripts insert `scripts` into `sys.path` (`sys.path.insert(0, r"scripts")`) to allow direct import of `build` as `B`.
- **Naming**: Files prefixed with `_dbg_` are temporary diagnostics and not part of the production build. Prefix `_` indicates internal/private utility.
- **Coordinate System**: PDF words are processed using `(x0, y0, x1, y1, text, block_no, line_no, word_no)` tuples from `page.get_text("words")`. Sorting is typically done by `(round(y/4), x)` to reconstruct visual lines.
- **Regex Patterns**: Standardized patterns for Chinese academic terms:
    - Days: `周([一二三四五六日天])` mapped to English keys (`mon`, `tue`, etc.).
    - Periods: Numbers 1-12, potentially separated by dots.
    - Weeks: Ranges `\d{1,2}-\d{1,2}`.
    - Rooms: Enclosed in parentheses `（教室...）`.

## Pitfalls
- **PDF Layout Fragility**: `pdf_page_geometry` relies on fixed Y-thresholds for headers and legends. If the source PDF format changes slightly (e.g., font size shift), word clustering may fail, leading to merged or split lines. Use `_dbg_legend.py` to visualize band sorting.
- **Character Encoding Issues**: Without explicit UTF-8 stdout wrapping, printing Chinese characters in Windows terminals often results in `UnicodeEncodeError` or mojibake. Always include the wrapper in new debug scripts.
- **Token Merging Errors**: CJK characters can be fragmented across PDF text spans. `merge_tokens` logic must be carefully tested with `_dbg_chars.py` to ensure non-CJK artifacts (like spaces or punctuation) don't break course names.
- **Hardcoded Page Indices**: Debug scripts reference specific page numbers (e.g., `doc[12]`, `doc[20]`). These indices are brittle and depend on the exact version of the input PDF. Verify page count and structure before reusing these snippets.
- **External Dependency on `plans.json`**: `_dbg_ids.py` assumes `data/plans.json` exists and has a specific structure. Missing or malformed input causes immediate failure.
- **HTML Parsing Complexity**: `_dbg_jwiec.py` uses fragile regexes to parse HTML `<li>` tags. Nested tags or attribute variations (e.g., single vs double quotes in `class=`) can cause field extraction failures. Prefer proper HTML parsers if stability becomes an issue.
