# Module: data

## Purpose
This module stores static configuration and reference data for the academic scheduling system. It defines the institutional calendar (period times, semester dates), active semester state, and curriculum plans (credit requirements, course modules) for specific academic years and majors.

## Key files
*   `data/calendar.json`: Defines the master academic calendar for the 2026-2027 year. Includes period time slots (1-12), daily blocks (Morning/Afternoon/Evening), and detailed semester metadata (start/end dates, exam weeks, holidays, and teaching week counts).
*   `data/plans.json`: Stores curriculum structures keyed by academic year (e.g., "2024") and major (e.g., "中医"). Contains degree credit breakdowns (mandatory, elective, practice) and lists of course modules with counts and credit values.
*   `data/semester.json`: Holds the current active semester context. Defines which semester is currently in view (`active`), its label, date range, and total teaching weeks.

## Interfaces and data flow
*   **Calendar Lookup**: Consumers read `calendar.json` to map period IDs to time strings via `periodTimes` or to group periods into blocks via `blocks`. Semester-specific dates are retrieved from the `semesters` array within this file.
*   **Curriculum Retrieval**: Applications query `plans.json` using a nested key structure: `[year][major]` to retrieve `degree` totals and `modules` arrays for progress tracking or requirement validation.
*   **State Context**: The application reads `semester.json` to determine the `active` semester ID (e.g., "S2"), which likely serves as a filter or default selection when querying data from `calendar.json` or displaying current schedules.

## Conventions
*   **Language Support**: All JSON objects include paired fields for Chinese and English labels (e.g., `label` / `labelEn`, `program` / `programEn`) to support bilingual UI rendering.
*   **Date Format**: ISO 8601 format (`YYYY-MM-DD`) is used consistently for all date fields (`firstWeekMonday`, `examStart`, `start`, `end`).
*   **Period Indexing**: Periods are represented as string keys ("1" through "12") in `periodTimes` but referenced as integer arrays in `blocks.periods`.
*   **Semester IDs**: Semesters use short codes like "S1", "S2" for internal identification.

## Pitfalls
*   **Type Mismatch in Calendar**: When mapping `blocks` to `periodTimes`, note that `blocks.periods` contains integers while `periodTimes` uses string keys. Explicit type conversion is required during lookup.
*   **Static vs. Active Data**: `calendar.json` contains multiple semesters (e.g., S1 details shown in excerpt), but `semester.json` dictates the single `active` semester. Do not assume the first entry in `calendar.semesters` is the current one; always cross-reference with `semester.json.active`.
*   **Year-Specific Plans**: `plans.json` is keyed by year (e.g., "2024"). Ensure the correct academic year is selected based on the student's intake year, not necessarily the current calendar year.
