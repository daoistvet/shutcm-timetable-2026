# Module: public

## Purpose
Serves as the static, dependency-free frontend for the SHUTCM international-student timetable application. It handles rendering of weekly schedules, course planning (electives/practice), and curriculum roadmaps based on a pre-loaded global data object. The module includes built-in internationalization (i18n) supporting Chinese (`zh`) and English interfaces.

## Key files
*   `public/app.js` (43 KB): Core application logic. Defines the `I18N` dictionary, manages state via `window.DATA`, and handles UI interactions such as view switching (Week/Plan/Courses/Roadmap), filtering, and sharing.
*   `public/data.js` (207 KB): Static dataset containing all course, schedule, and cohort information. Exposed globally as `window.DATA`.
*   `public/index.html` (3 KB): Entry point HTML structure.
*   `public/styles.css` (16 KB): Styling for the timetable grid, badges, and interactive elements.

## Interfaces and data flow
*   **Global Data Injection**: The application relies entirely on `window.DATA` being defined before `app.js` executes. `app.js` reads this constant directly:
    ```javascript
    const DATA = window.DATA;
    ```
*   **Internationalization Interface**: The `I18N` object in `app.js` provides localized strings and dynamic badge generators. Key methods include:
    *   `weekBadge(w, range)`: Generates week-specific labels (e.g., "第X周 · Range").
    *   `intakeTab(y)`: Labels cohorts by year (e.g., "2023 级").
    *   View toggles: `viewWeek`, `viewPlan`, `viewCourses`, `viewRoadmap`.
*   **User Interaction Flow**:
    1.  User selects a view mode (e.g., "选课规划" / Course Planning).
    2.  App filters `DATA` based on current cohort/intake.
    3.  Mandatory courses are displayed as fixed; electives allow checkbox selection (`planTitleElective`).
    4.  Credit accumulation is tracked against targets (`creditTarget`, `creditNow`).
    5.  Sharing functionality generates a copyable link (`share`, `copied`).

## Conventions
*   **Strict Mode**: `app.js` begins with `"use strict";`.
*   **No Dependencies**: Explicitly stated in the header comment; no external libraries (jQuery, React, etc.) are used.
*   **Chinese-First i18n**: The primary language keys and default labels are in Chinese (`zh`), with English translations provided for specific tracks or interface elements (e.g., `trackEnglish`, `print: "打印 / Print"`).
*   **Badge Naming**: Status indicators use consistent suffixes like `Badge` (e.g., `examBadge`, `breakBadge`, `holidayBadge`).
*   **Credit Terminology**: Uses `creditsUnit` ("学分") and distinguishes between mandatory (`planTitleMandatory`) and elective (`planTitleElective`) categories.

## Pitfalls
*   **Data Coupling**: Since `data.js` is ~207 KB and loaded synchronously via `window.DATA`, any change to the data structure requires immediate updates to `app.js` parsing logic. There is no API abstraction layer.
*   **Hardcoded Logic**: Business rules for credit targets and elective constraints (e.g., "pick one" groups) are likely embedded in `app.js` rather than driven purely by metadata in `data.js`. Verify if new curriculum changes require code edits vs. data-only updates.
*   **Language Mixing**: UI strings mix Chinese and English within single keys (e.g., `print: "打印 / Print"`). Ensure CSS handles mixed-width text correctly to avoid layout shifts.
*   **Static State**: The app appears to manage selection state client-side only. If persistence across reloads is required, it must be implemented via localStorage or URL parameters, which may not be fully supported in the current excerpt.
