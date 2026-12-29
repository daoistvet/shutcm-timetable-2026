# module 'root'

## Purpose
The root directory of the SHUTCM International Student Timetable project, a fully static website displaying recommended timetables for international students at Shanghai University of Traditional Chinese Medicine. It contains configuration files for deployment (Vercel), version control exclusions, and owner-specific environment/tooling directives that apply globally to projects on this machine. The site itself is built from plain HTML/CSS/JS and data files, with no server-side backend or build step required on the host.

## Key files
- `vercel.json`: Vercel deployment configuration. Sets `outputDirectory` to `public`, enables `cleanUrls`, and defines cache headers for `/data.json`.
- `.gitignore`: Excludes Python artifacts (`__pycache__/`, `*.pyc`), Vercel local config (`.vercel`), Node modules (`node_modules/`), agent debug scripts (`scripts/_dbg_*`), Qoder config (`.qoder/`), and temporary agent notes (`_tmp_agents_append.md`).
- `_tmp_agents_append.md`: Owner directive document (dated 2026-12-30) specifying global environment rules for China-based network mirrors, native Windows tooling (pwsh 7.6, pnpm, uv, winget), and strict disk space management.
- `README.md`: Project overview, describing four main views (Weekly timetable, Elective planner, All courses, Degree roadmap), room code decoding logic, and the high-level project layout involving `input/`, `data/`, and `scripts/build.py`.

## Interfaces and data flow
- **Deployment Interface**: `vercel.json` dictates how the static assets in `public/` are served. Specifically, it enforces `must-revalidate` caching for `/data.json`, ensuring clients always fetch the latest course/timetable data while allowing other static assets to be cached normally.
- **Build Input/Output**: Although not present in this specific file listing, the `README.md` references a build pipeline where `scripts/build.py` parses source files from `input/` (xls/PDFs) into `public/data.js` and `public/data.json`. The root configuration supports this by ignoring intermediate artifacts like `.vercel` and `node_modules/`.
- **Environment Constraints**: `_tmp_agents_append.md` acts as a meta-interface for any automated agents or developers working in this repo, enforcing that all package managers (pip, pnpm, winget) must use pre-configured China mirrors and that all writes must remain within the project directory due to tight disk space constraints.

## Conventions
- **Static Architecture**: No backend logic; all interactivity (timetable filtering, elective planning, localStorage persistence) is handled client-side via JavaScript.
- **Data Decoding**: Room codes follow specific mapping conventions defined in `README.md` (e.g., `国教院208` → IEC 208, 4-digit codes → `x楼 yyy`, 5-digit codes → `xx楼 yyy`).
- **Tooling Priority**: 
  - Node.js dependencies managed exclusively via `pnpm`.
  - Python environments managed via `uv` + `venv`.
  - Shell operations performed using PowerShell 7.6 natively (no Docker/VMs).
  - Windows packages installed via `winget`.
- **Cache Control**: Dynamic data files (`/data.json`) must have `max-age=0, must-revalidate` headers to prevent stale timetable information.

## Pitfalls
- **Disk Space**: Writing outside the project directory is prohibited without explicit owner discussion. Caches must be directed to `D:\cache` (as noted for Rust/sccache), not default system locations.
- **Network Mirrors**: Do not re-point pip, pnpm, or winget to upstream/default registries; they are already configured for China mirrors. Using standard npm/yarn instead of pnpm violates the owner directive.
- **Ignored Files**: `_tmp_agents_append.md` is explicitly ignored by Git. Changes to this file will not be tracked or shared with collaborators via the repository.
- **Build Artifacts**: Ensure `scripts/_dbg_*` and `.qoder/` directories are never committed, as they contain transient agent/debug state that can bloat the repository or leak sensitive local paths.
