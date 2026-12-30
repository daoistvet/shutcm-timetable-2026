### Purpose
The `data` module provides static configuration and reference data for the academic scheduling system. It defines the institutional calendar structure (periods, blocks, holidays), active semester context, and detailed curriculum plans including credit requirements and course modules.

### Key files
*   **`data/calendar.json`**: Defines the global academic calendar for the 2026-2027 academic year. Contains period time slots (`8:00-8:40` to `19:40-20:20`), daily blocks (Morning/Afternoon/Evening), and semester-specific metadata including start dates, week counts, exam periods, and holiday definitions.
*   **`data/plans.json`**: Stores curriculum structures keyed by intake year (e.g., `"2024"`). Includes program details (name, degree type, total credits) and breakdown of mandatory/elective/practice credits along with specific course modules.
*   **`data/semester.json`**: A lightweight runtime configuration specifying the currently active semester (`"S2"`), its label, date range, and teaching week count.

### Interfaces and data flow
*   **Calendar Resolution**: Applications use `calendar.json` to map abstract period IDs (1-12) to concrete time strings and group them into logical blocks (`morning`, `afternoon`, `evening`).
*   **Semester Context**: `semester.json` acts as a pointer or state indicator, identifying which semester ID from `calendar.json` is currently relevant for UI display or logic calculations.
*   **Curriculum Validation**: `plans.json` provides the source of truth for credit constraints and course categorization (e.g., "Public Basic Courses", "Medical Basic Courses") required for schedule generation or student progress tracking.

### Conventions
*   **Period Numbering**: Periods are integer keys `1` through `12`. Periods 1-5 constitute the Morning block, 6-9 the Afternoon block, and 10-12 the Evening block.
*   **Date Format**: All dates in JSON files follow ISO 8601 format (`YYYY-MM-DD`).
*   **Bilingual Labels**: Most structural elements include both Chinese (`label`) and English (`labelEn`) fields to support internationalization.
*   **Program Keys**: In `plans.json`, programs are nested under their intake year string (e.g., `"2024"` -> `"中医"`).
*   **Credit Types**: Credits in `plans.json` are categorized strictly into `mandatory`, `elective`, and `practice` within the `degree` object.

### Pitfalls
*   **Hardcoded Academic Year**: `calendar.json` is specific to the 2026-2027 academic year. Changing the active year requires updating this file entirely; it does not dynamically generate dates based on current system time.
*   **Semester Mismatch**: Ensure the `active` field in `semester.json` matches an existing `id` in the `semesters` array of `calendar.json`. If `semester.json` points to `"S2"` but `calendar.json` only defines `"S1"`, downstream logic will fail.
*   **Period Gaps**: Note that there is no period defined between 12:00 and 13:30 (lunch break) and 16:40 and 18:00 (dinner break). Do not assume continuous hourly increments across all 12 periods.
*   **Plan Versioning**: `plans.json` uses intake years as top-level keys. Students admitted in different years may have different curriculum structures even if they share the same major name. Always query the plan corresponding to the student's admission year.
