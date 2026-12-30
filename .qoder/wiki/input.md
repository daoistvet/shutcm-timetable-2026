# Module: `input`

## Purpose
The `input` module serves as a repository for static HTML data sources, specifically containing course selection records. It holds raw or pre-processed HTML files representing user-selected courses, likely used as fixtures, test data, or source inputs for downstream parsing and analysis tasks.

## Key files
*   `input/jwiec/20261230_jwiec_selected_courses.html`: A large (~276 KB) HTML document containing selected course data associated with the identifier `jwiec` and date `20261230`. This file is the primary artifact in this directory structure.

## Interfaces and data flow
*   **Input Source**: The module does not expose programmatic interfaces (no `.py`, `.js`, or compiled binaries). It acts purely as a static data store.
*   **Consumption Pattern**: Other modules within the project are expected to read these HTML files directly from the filesystem path `input/jwiec/...`.
*   **Data Structure**: The content is standard HTML. Consumers must parse the DOM structure to extract specific course information (e.g., table rows, list items, or divs containing course metadata).

## Conventions
*   **Directory Hierarchy**: Files are organized under `input/<user_identifier>/<date>_<description>.html`.
    *   `<user_identifier>`: e.g., `jwiec`.
    *   `<date>`: Format `YYYYMMDD` (e.g., `20261230`).
    *   `<description>`: Snake-case description of the content (e.g., `selected_courses`).
*   **File Naming**: Strict adherence to the timestamped naming convention ensures uniqueness and chronological sorting capabilities.

## Pitfalls
*   **Size Limitations**: The file is ~276 KB. While manageable for most parsers, loading multiple such files simultaneously into memory may cause performance issues if not handled with streaming parsers or chunked reading.
*   **Static Nature**: These files do not update dynamically. If the underlying course data changes, new files must be generated and added; existing files will remain stale.
*   **Parsing Fragility**: Since the data is HTML, it is susceptible to structural changes in the source system that generated it. Hardcoded selectors in consumer code may break if the HTML layout shifts.
