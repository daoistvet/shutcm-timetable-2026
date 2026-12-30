# Module: `public`

## Purpose
The static front-end for the SHUTCM international-student timetable system. It provides a dependency-free, single-page application (SPA) experience that renders course schedules, elective planning tools, and curriculum roadmaps based on pre-loaded JSON data. The interface supports multiple views (Weekly Schedule, Course Planning, Course Catalog, Training Plan) and includes client-side state management for user selections and sharing via URL parameters.

## Key files
*   **`public/app.js`** (~43 KB): Core logic for rendering, state management, i18n dictionary (`I18N`), event handling, and view switching. Consumes global `window.DATA`.
*   **`public/data.js`** (~212 KB): Static dataset containing all course information, cohorts, semesters, and scheduling constraints. Exposed as `window.DATA`.
*   **`public/index.html`**: Entry point; loads CSS, JS, and initializes the app.
*   **`public/styles.css`**: Styling for the timetable grid, plan cards, badges, and responsive layout.

## Interfaces and data flow
1.  **Data Initialization**:
    *   `data.js` executes first, attaching a large object to `window.DATA`.
    *   `app.js` retrieves this via `const DATA = window.DATA;`.
2.  **Rendering Engine**:
    *   The app uses template literals and DOM manipulation (no framework) to render views based on the active tab (`viewWeek`, `viewPlan`, etc.).
    *   State is managed locally within `app.js` scope, reflecting user interactions like selecting electives or filtering by cohort.
3.  **i18n System**:
    *   A hardcoded `I18N` object in `app.js` contains keys for Chinese labels (e.g., `siteTitle`, `weekBadge`, `planTitleElective`).
    *   Functions like `weekBadge(w, range)` are used to dynamically generate text strings.
4.  **Sharing Mechanism**:
    *   Supports generating shareable links (`share: "复制分享链接"`) likely encoding current selection states into URL query parameters.
5.  **External Dependencies**:
    *   None. The module is explicitly designed as a "static front-end (no dependencies)."

## Conventions
*   **Strict Mode**: All JavaScript runs under `"use strict";`.
*   **Global Namespace Pollution Avoidance**: Data is passed via `window.DATA` rather than ES modules or bundlers, suitable for direct browser execution without build steps.
*   **Hardcoded UI Strings**: All user-facing text is defined in the `I18N` constant at the top of `app.js`. Adding new languages requires extending this object.
*   **View Switching Logic**: Uses specific keys in `I18N` (e.g., `viewWeek`, `viewPlan`) to toggle visibility of main sections.
*   **Credit Calculation**: Client-side logic tracks selected elective credits against targets (`creditNow`, `creditTarget`) using data from `DATA`.

## Pitfalls
*   **Large Bundle Size**: `data.js` is ~212 KB uncompressed. This impacts initial load time, especially on slow connections, as it must be fully parsed before any UI interaction occurs.
*   **No Build Process**: Since there are no dependencies or bundlers, minification or tree-shaking is not automatically applied. Manual optimization may be required if performance degrades.
*   **State Persistence**: User selections (electives) are likely ephemeral unless explicitly saved to `localStorage` or encoded in the URL. Refreshing without a share link may reset the plan.
*   **Hardcoded Data Updates**: Updating the timetable requires modifying `data.js` directly. There is no API integration; stale data will persist until the file is replaced and cached headers are cleared.
*   **Browser Compatibility**: Relies on modern ES6+ features (template literals, arrow functions, `const/let`). Ensure target browsers support these without transpilation.
