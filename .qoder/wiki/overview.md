# Overview

## Purpose
A fully static, interactive website displaying recommended timetables for international students at Shanghai University of Traditional Chinese Medicine (SHUTCM). The application organizes data by intake year (2023–2026) and class group, providing four primary views: a weekly timetable grid, an elective planner with credit validation, a searchable course catalogue, and a 5-year degree roadmap. It requires no backend or server-side build steps, relying on plain HTML/CSS/JS and pre-generated JSON/JS data files.

## Key files
*   `public/index.html`, `public/styles.css`, `public/app.js`: The deployable static site assets.
*   `public/data.js` / `public/data.json`: Generated runtime data consumed by the frontend.
*   `scripts/build.py`: Python parser that converts source `.xls` files into `public/data.js/json`.
*   `data/calendar.json`: Academic calendar configuration (period times, semester weeks).
*   `data/plans.json`: Curated 5-year teaching plans transcribed from PDFs.
*   `input/`: Source directory for raw `.xls` timetables/catalogues and plan PDFs (not committed to repo in final state, but required for build).
*   `vercel.json`: Deployment configuration specifying `public` as the output directory.

## Interfaces and data flow
1.  **Ingestion**: Raw academic data exists in `input/` as Excel spreadsheets (timetables, catalogues) and PDFs (teaching plans).
2.  **Transformation**: `scripts/build.py` reads these sources alongside `data/calendar.json` and `data/plans.json`. It processes room codes (e.g., decoding `国教院208` to `IEC 208`) and structures the data.
3.  **Output**: The script generates `public/data.js` and `public/data.json`. These files are committed to the repository.
4.  **Runtime**: `public/app.js` loads the generated data. State management for the Elective Planner persists user selections in `localStorage` and supports sharing via URL parameters. The Weekly Timetable highlights "current week" based on dates derived from `calendar.json`.

## Conventions
*   **Room Code Decoding**: 
    *   Specific prefixes map to building names (e.g., `标712` → SRC 712).
    *   4-digit codes represent `x楼 yyy` (e.g., `8206` → 8F 206).
    *   5-digit codes represent `xx楼 yyy` (e.g., `11203` → 11F 203).
    *   Special venues include `体育馆`, `博物馆`, and `全球合作伙伴中心报告厅`.
*   **Course Categorization**: Courses are color-coded and filtered by type: 必修 (Mandatory), 选修 (Elective), 实践·见习 (Practical/Internship), and 任选一项 (Single-choice groups).
*   **Credit Requirements**: The default view targets the 2024 TCM intake, requiring 280 total credits (163.5 mandatory + 34.5 elective + 82 practical).
*   **Data Updates**: Academic calendar changes must be manually reflected in `data/calendar.json`. New cohorts require transcription into `data/plans.json`.

## Pitfalls
*   **Build Dependencies**: Regenerating data requires `pandas` and `xlrd` installed via pip. Failure to install these will break `scripts/build.py`.
*   **Manual Transcription**: Teaching plans (`data/plans.json`) and calendar details (`data/calendar.json`) are not automatically parsed from PDFs/images; they must be manually curated.
*   **Source File Management**: `input/` contains proprietary/source files. Ensure paths in `TIMETABLE_XLS` and `CATALOG_XLS` within `scripts/build.py` match the actual filenames dropped into this directory before running the build.
*   **Static Commit Requirement**: The build step outputs to `public/`. This generated code must be committed to the repository because there is no server-side build process during deployment.
