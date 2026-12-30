# root

## Purpose
Repository root for the SHUTCM International Student Timetable, a fully static website displaying recommended timetables, elective planners, course catalogues, and degree roadmaps for international students at Shanghai University of Traditional Chinese Medicine. The project requires no backend or server-side build steps, relying on plain HTML/CSS/JS and generated data files. It is deployed via Vercel.

## Key files
- `README.md`: Project overview, feature descriptions (weekly timetable, elective planner, catalogue, roadmap), room code decoding logic, and directory layout summary.
- `vercel.json`: Vercel deployment configuration specifying `public` as the output directory, enabling clean URLs, and setting cache-control headers for `/data.json`.
- `AGENTS.md`: Indexes the project knowledge wiki located in `.qoder/wiki/`, listing pages for data, overview, public, root, and scripts modules.
- `_tmp_agents_append.md`: Temporary file containing owner-specific environment directives (ignored by git). Details China network mirrors, native Windows tooling (pwsh 7.6, pnpm, uv, winget), and strict disk space constraints.
- `.gitignore`: Excludes Python bytecode (`__pycache__/`, `*.pyc`), Node modules, Vercel artifacts, agent debug scripts (`scripts/_dbg_*`), and local `.qoder` settings while tracking shared wiki/rules. Also ignores `_tmp_agents_append.md`.

## Interfaces and data flow
- **Deployment**: Vercel serves content from the `public/` directory. The `/data.json` endpoint is configured with `Cache-Control: public, max-age=0, must-revalidate` to ensure immediate freshness of data updates.
- **Build Process**: Source inputs in `input/` (Excel timetables, PDF plans, calendar images) are processed by `scripts/build.py`. This parser generates `public/data.js` and `public/data.json`, which are consumed by the frontend.
- **Client State**: Elective planner selections persist in browser `localStorage` and can be shared via URL parameters.
- **Knowledge Base**: Agents access structured project documentation via `.qoder/wiki/INDEX.md`, referenced in `AGENTS.md`.

## Conventions
- **Tooling**: 
  - Package management uses `pnpm` for Node.js dependencies.
  - Python environments use `uv` for resolution/installation within a project-local `.venv`.
  - Shell operations use PowerShell 7.6 natively; Docker and VMs are prohibited.
  - System package installation on Windows uses `winget` exclusively.
- **Network**: All downloads and package sources must prefer China mirrors. Existing pip/pnpm/winget mirror configurations must not be overridden.
- **File Hygiene**: Agent scratch/debug artifacts must follow the pattern `scripts/_dbg_*` to be ignored. Temporary agent notes should not be committed (e.g., `_tmp_agents_append.md`).
- **Wiki Structure**: Shared knowledge resides in `.qoder/wiki/`; local settings in `.qoder/` are ignored except for `wiki/` and `rules/`.

## Pitfalls
- **Disk Space**: Disk space is critically limited. All write operations must occur strictly within the project directory. Writing outside the project root (especially to C:) requires prior discussion with the owner. Caches should be directed to `D:\cache`.
- **Environment Constraints**: Do not attempt to use Docker, virtual machines, or non-native installations. If a task lacks a native Windows option, stop and consult the owner.
- **Mirror Configuration**: Do not re-point pip, pnpm, or winget to upstream/default registries; they are pre-configured for China mirrors.
- **Ignored Files**: Ensure debug scripts match `scripts/_dbg_*` to avoid accidental commits. Note that `_tmp_agents_append.md` is explicitly ignored but contains critical owner directives; its absence in version control means these rules must be sourced from external context or maintained separately if needed for long-term reference.
