# module 'docs'

## Purpose
The `docs` module serves as the primary knowledge base and operational reference for the SHUTCM International Student Timetable project. Its sole artifact, `20261230_HANDOVER.md`, is designed to be self-contained, enabling new contributors (human or AI) to understand, rebuild, verify, and deploy the application without external context. It documents the architecture of a fully static, zero-dependency website that provides recommended timetables, elective planning, course catalogues, and degree roadmaps for international students at Shanghai University of Traditional Chinese Medicine (SHUTCM).

## Key files
- `docs/20261230_HANDOVER.md`: The comprehensive handover document containing project status, deployment details, build pipeline explanations, and verification procedures. Last updated on 2026-12-30 at commit `b7da3c6`.

## Interfaces and data flow
The documentation describes the following system interactions:
- **Build Pipeline**: A Python script (`scripts/build.py`) parses official semester inputs (PDF/XLS files and course catalogs) to generate `public/data.js` and `public/data.json`.
- **Verification Pipeline**: A combination of `scripts/validate.py` and browser-based UI checks ensures output integrity before deployment.
- **Deployment Flow**: Pushing code to the GitHub `main` branch triggers Vercel to build the site server-side from the `public/` directory. There is no local `.vercel/` link directory; configuration is handled entirely via `vercel.json` in the repo root.
- **Runtime Data**: The frontend consumes generated JSON/JS data files. `vercel.json` enforces `Cache-Control: no-cache` headers on `/data.json` to ensure immediate visibility of data updates.

## Conventions
- **Self-Containment**: The handover document must remain sufficient for a fresh contributor to operate the project independently.
- **Static Architecture**: The project adheres to a "zero-build" static site convention with no runtime dependencies beyond plain HTML/CSS/JS.
- **Bilingual Support**: All user-facing content supports both Chinese (中) and English (EN).
- **Configuration Location**: `vercel.json` is the single source of truth for Vercel configuration, specifying `outputDirectory: public` and `cleanUrls: true`.
- **Branch Strategy**: Production deployments are triggered exclusively by pushes to the `main` branch.

## Pitfalls
- **Data Staleness**: Failure to update `public/data.js` or `public/data.json` after running `scripts/build.py` will result in outdated timetable information.
- **Cache Issues**: Although `no-cache` is set for `/data.json`, client-side caching mechanisms might still obscure updates if not properly cleared during testing.
- **Dependency Assumptions**: While the site is "zero-dependency," the build process requires Python and specific input formats (PDF/XLS). Deviations in input file structure may cause `scripts/build.py` to fail silently or produce invalid JSON.
- **Documentation Drift**: The handover document is tied to a specific commit (`b7da3c6`). Significant architectural changes post-dating this version may render parts of `docs/20261230_HANDOVER.md` obsolete if not manually updated.
