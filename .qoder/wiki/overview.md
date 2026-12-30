# overview (whole repository)

## Purpose
This repository hosts a fully static, interactive website for international students at Shanghai University of Traditional Chinese Medicine (SHUTCM). It provides recommended timetables organized by intake year (2023–2026) and class group. Key features include:
- **Weekly Timetable**: Mon–Fri grid with color-coded course types (mandatory, elective, practical, optional), week ranges, room decoding, and "current week" highlighting based on the academic calendar.
- **Elective Planner**: Interactive selection tool for electives and single-choice groups, with credit counting against semester targets, `localStorage` persistence, and URL sharing.
- **Course Catalogue**: Filterable/searchable list of all courses with details like code, credits, schedule, teacher, and room.
- **Degree Roadmap**: Visual representation of the 5-year guided teaching plan with credit requirements and current year/semester highlighting.

The site requires no backend or server-side build steps; it consists of plain HTML/CSS/JS and pre-generated data files.

## Key files
- `public/index.html`, `public/styles.css`, `public/app.js`: The deployable static frontend assets.
- `public/data.js`, `public/data.json`: Generated data files containing timetable and catalogue information consumed by the frontend.
- `scripts/build.py`: Python script that parses source Excel files and generates `public/data.js` and `public/data.json`. Requires `pandas` and `xlrd`.
- `data/calendar.json`: Academic calendar data, including period times and semester weeks, transcribed from official documents.
- `data/plans.json`: Curated 5-year teaching plans (currently for the 2024 TCM intake), transcribed from PDFs.
- `input/`: Directory for source `.xls` timetable/catalogue files, plan PDFs, and calendar images. Not part of the deployed site.
- `vercel.json`: Configuration for static deployment on Vercel, specifying `public` as the output directory.
- `README.md`: Documentation for project structure, live views, and regeneration instructions.

## Interfaces and data flow
1. **Data Ingestion**: Source Excel files (`input/*.xls`) are parsed by `scripts/build.py`.
2. **Transformation**: The build script processes timetable sheets and course catalogues, applying logic for room code decoding (e.g., `国教院208` → IEC 208, numeric codes to floor/room) and structuring data for frontend consumption.
3. **Output Generation**: `scripts/build.py` writes processed data to `public/data.js` and `public/data.json`.
4. **Frontend Consumption**: `public/app.js` loads data from `public/data.js` to render the four main views (Timetable, Planner, Catalogue, Roadmap).
5. **State Management**: User selections in the Elective Planner are saved to `localStorage` and can be encoded into URLs for sharing. The "current week" highlight relies on date calculations using `data/calendar.json`.
6. **Deployment**: The entire `public/` directory is served statically via Vercel.

## Conventions
- **Static Site Architecture**: No server-side processing; all logic runs client-side after initial page load. Data must be regenerated locally and committed before deployment.
- **Room Code Decoding**: Specific rules apply for translating raw room codes into human-readable formats:
  - `国教院XXX` → IEC XXX
  - `标XXX` → SRC XXX
  - 4-digit numbers → `X楼 YYY` (e.g., `8206` → 8F 206)
  - 5-digit numbers → `XX楼 YYY` (e.g., `11203` → 11F 203)
  - Special venues mapped directly (e.g., 体育馆, 博物馆).
- **Color Coding**: Course types are visually distinguished:
  - 必修 (Mandatory)
  - 选修 (Elective)
  - 实践·见习 (Practical/Apprenticeship)
  - 任选一项 (Single-choice from group)
- **Data Updates**: To add new cohorts or semesters, update `data/plans.json` and `data/calendar.json`, then rerun the build script with new input files.

## Pitfalls
- **Build Dependency**: `scripts/build.py` requires specific Python libraries (`pandas`, `xlrd`). Ensure these are installed before attempting to regenerate data.
- **Manual Transcription**: `data/calendar.json` and `data/plans.json` are manually transcribed from official sources. Changes to the academic calendar or degree requirements must be updated here manually, not automatically parsed.
- **Stale Data**: The site serves static JSON/JS files. If source Excel files in `input/` change but `scripts/build.py` is not run and the output not committed, the deployed site will show outdated information.
- **Input File Paths**: When adding a new semester, you must explicitly update the `TIMETABLE_XLS` and `CATALOG_XLS` variables at the top of `scripts/build.py` to point to the correct filenames in `input/`.
- **Browser Storage**: Elective planner state persists in `localStorage`. Clearing browser storage will reset user selections unless they were shared via URL.
