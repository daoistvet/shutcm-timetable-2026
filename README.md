# SHUTCM 国际学生课程表 · International Student Timetable

An interactive, fully static website showing the recommended timetables for
international students at Shanghai University of Traditional Chinese Medicine
(SHUTCM), organised by **intake year** (年级) and **class group**, with an
elective planner, a course catalogue, and the 5-year degree roadmap.
No backend, no build step on the server — plain HTML/CSS/JS + one data file.

**Default view — 我的课表 / My Timetable:** the owner's own selected courses for the active
semester, parsed from the official 教务处 (jwiec) *已选课程* export in `input/jwiec/`. Same
Mon–Fri × 12-period grid, with per-course week ranges, odd/even-week parity, rooms and a
click-for-detail modal. It is the landing view; the data is generated at build time.

**Views per intake year (tabs: 2026 / 2025 / 2024 / 2023):**

1. **周课表 Weekly timetable** — Mon–Fri × 12 periods grid for the selected
   class group, colour-coded 必修 / 选修 / 实践·见习 / 任选一项, with week
   ranges, rooms, and a "current week" highlight (dimmed cards are not running
   this week). Period clock times and semester weeks come from the official
   2026–2027 academic calendar.
2. **选课规划 Elective planner** — mandatory courses are fixed; electives are
   toggles and “任选一项” groups are single-choice (e.g. sports clubs).
   A credit counter compares the selection against the semester target from
   the guided teaching plan (8 elective credits for 2024-intake TCM, Year 3
   Sem 1). Choices persist in `localStorage` and can be shared via URL.
3. **课程总目录 All courses** — the full course-selection catalogue (course
   code, credits, schedule, teacher, room, notes), filterable by cohort /
   English-track / 泰国班 / IMU / 汉语言, with search.
4. **培养计划 Degree roadmap** — the complete 5-year guided teaching plan
   (currently the 2024 TCM-intake plan) with the current year/semester
   highlighted and credit requirements (280 = 163.5 必修 + 34.5 选修 + 82 实践).

Room labels: **named venues keep their source names** — `国教院208` → IEC 208,
`标712` → SRC 712 (标准化研究中心大楼), and 体育馆 / 博物馆 / 解剖楼 / 附属医院… /
全球合作伙伴中心报告厅 / 待定 are shown as-is. **Standard numeric rooms are written as
building+room digits**: `10号楼105` → `10105`, `8206` → `8206`, `11203` → `11203`, with the
full form as the explanatory line (`10号楼 105教室` / `Building 10, room 105`).

Bilingual (中/EN): the header toggle translates the **UI chrome only**. Text taken from the
university sources — course names, teachers, class labels (`中医 1 班`), venue names, the
`jwiec 已选课程` page name — keeps its original language in both modes. Every string has a
zh **and** an en entry; `scripts/validate.py` fails the build if the two dictionaries drift.

## Sources & precedence

| Source | Used for |
|---|---|
| `input/2026-2027-2国际学生推荐课表（教室更新）.pdf` | the 21 per-group **weekly grids** (`groups[].entries`) |
| `input/2026-2027-2排课表（含课程容纳人数).pdf` | the **course-selection catalogue** (140 sections) |
| `input/jwiec/*_jwiec_selected_courses.html` | **authoritative** `myCourses` (My Timetable) |
| `input/jwiec/*_jwiec_courses_available.html` | **authoritative** catalogue corrections: code, credits, teacher, room, 容量/已选 |
| `input/*.pdf` teaching plans + `2026年校历.png` | `data/plans.json`, `data/calendar.json` (curated) |

The 排课表/XLS documents can lag behind the university system, so where they disagree
with a jwiec export **jwiec wins** (`apply_jwiec()` in `scripts/build.py` overlays the
catalogue; the per-group grids stay as parsed from the timetable PDF, since jwiec exports
are per-student, not per-class).

> `input/jwiec/` files are saved **while logged in** and embed the student's name and
> portal URLs, so they are **gitignored** (this repo is public) — they stay local, and
> only their parsed output ships inside `public/data.js`.

## Project layout

```
docs/                  dated handover / reference notes (YYYYMMDD_ prefix)
  20261230_USER-GUIDE.md   end-user walkthroughs: course re-selection (Workflow A) and
                       new Excel/PDF/calendar ingestion (Workflow B) + troubleshooting
input/                 source files (timetable + catalogue PDFs/XLS, plan PDFs, calendar image)
  jwiec/               教务处 selected/available course exports — local only (gitignored)
data/
  calendar.json        academic calendar + period times (transcribed from the official calendar)
  semester.json        which semester is active (the deploy switch)
  plans.json           curated 5-year teaching plans (transcribed from the plan PDFs)
scripts/build.py       parser: PDFs/XLS + jwiec exports -> public/data.js / public/data.json
scripts/validate.py    data-invariant checks run before every deploy
public/                the deployable static site (index.html, styles.css, app.js, data.js)
vercel.json            static deployment config (output directory = public)
```

## Regenerating for a new semester

> Non-technical, step-by-step versions of everything below (with exact commands,
> expected output and an error table): **`docs/20261230_USER-GUIDE.md`**.

1. Drop the new semester's timetable + catalogue files into `input/` and update
   `TIMETABLE_PDF` / `CATALOG_PDF` (or the dormant `TIMETABLE_XLS` / `CATALOG_XLS`)
   at the top of `scripts/build.py`.
2. Update `data/semester.json` (active semester, labels, dates, `teachingWeeks`) and
   `data/calendar.json` if the academic calendar changed.
3. Re-export the 教务处 pages into `input/jwiec/`, named with a date prefix so the build
   picks the newest automatically:
   `YYYYMMDD_jwiec_selected_courses.html`, `YYYYMMDD_jwiec_courses_available.html`.
4. Run and verify:

   ```bash
   python scripts/build.py      # needs xlrd + PyMuPDF (pip install xlrd PyMuPDF)
   python scripts/validate.py   # must print RESULT: PASS
   ```

5. Commit the regenerated `public/data.js` (and `data.json`).

## Adding degree plans for other cohorts

`data/plans.json` currently holds the 2024 TCM (中医) intake plan transcribed
from `2024年中医学专业指导性教学计划.pdf`. To add e.g. the 针推 (Acupuncture &
Tuina) plan or another intake year, add a top-level key keyed by intake year in
the same shape — the roadmap tab and the planner's elective-credit target pick
it up automatically. The weekly timetable and elective planner already work for
every group without a plan.

## Deploying to Vercel

The site is fully static; `public/` is all that gets served.

**Option A — dashboard:** import the repository at vercel.com, framework
preset "Other". `vercel.json` already sets the output directory to `public`.

**Option B — CLI:**

```bash
npm i -g vercel
vercel           # from the repository root; accept the defaults
vercel --prod    # deploy to production
```

No environment variables, no serverless functions.

## Local preview

```bash
cd public
python -m http.server 8741
# open http://localhost:8741
```
