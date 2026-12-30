# User Guide — Keeping the Timetable Site Up to Date

Written for everyday use, no programming experience needed.
Everything runs **on this computer only** — no cloud services, no LLM/AI calls.

There are exactly two situations where you update the site:

| Situation | Go to |
|---|---|
| You (re-)selected courses on the 教务处 jwiec portal | [Workflow A](#workflow-a--i-changed-my-course-selection-on-jwiec) |
| The school published a new timetable/catalog Excel or PDF, a new calendar, or a new teaching plan | [Workflow B](#workflow-b--a-new-excel--pdf--calendar-document-arrived) |

Both workflows end the same way: rebuild → check → publish to GitHub (the website
redeploys itself within a minute or two).

---

## 0. Read this first (the five rules)

1. **Never edit files under `public/` by hand.** They are generated. Your edits get
   erased on the next build. The tool edits them for you.
2. **Never delete files** the tool created (`data/`, `input/`, `_scratch/`) unless you
   are 100% sure — ask first.
3. **This GitHub repo is public.** The folder `input/jwiec/` (your personal exports,
   with your name) and `data/jwiec/` are already excluded from publishing by a
   `.gitignore` rule. Never add them manually (`git add -f`), never paste
   `.qoder/wiki/credentials.md` anywhere.
4. **Only one jwiec run at a time, and be patient.** The university server blocks
   clients that request pages faster than once every 11 seconds. The tool waits
   automatically — a full fetch takes about 2 minutes. Seeing lines like
   `[throttle] jwiec 11s rule: waiting 9.6s` is **normal and correct**.
5. Open **PowerShell** (press the Windows key, type `powershell`) and paste commands
   with the right mouse button. Always start with this line so the tool can find the
   project:

   ```powershell
   cd d:\LLM_models\Zhipu\shutcm-timetable-2026
   ```

### Optional: custom browser identity (User-Agent)

By default the tool identifies itself to jwiec as **Chrome 131 on Windows 11**
(the site blocks non-browser signatures). To use a different browser string —
called a User-Agent — pick ANY of these, highest priority first:

```powershell
# 1) one-off, on the command line:
D:\cache\cargo-target\shutcm-ingest\debug\shutcm-ingest.exe --user-agent "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:162.0) Gecko/20100101 Firefox/162.0" jwiec

# 2) for this PowerShell window only:
$env:SHUTCM_USER_AGENT = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:162.0) Gecko/20100101 Firefox/162.0"

# 3) permanently: edit the file  shutcm-ingest.conf  in the project folder and
#    uncomment one example line, e.g.
#    user_agent = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:162.0) Gecko/20100101 Firefox/162.0"
```

Every run prints `[ua] using User-Agent: …` so you can see which one is active.
Keep a real browser string — if the fetch then reports “parsed 0 courses”, the
site did not like that signature; switch back to the default.

### One-time health check (run this once; fix reported problems before workflows)

```powershell
cd d:\LLM_models\Zhipu\shutcm-timetable-2026
Test-Path "D:\cache\cargo-target\shutcm-ingest\debug\shutcm-ingest.exe"   # expect True
Test-Path "vendor\onnxruntime\onnxruntime.dll"                            # expect True
Test-Path "models\ddddocr_common_old.onnx"                                # expect True
Test-Path "models\rapidocr\ch_PP-OCRv4_det_infer.onnx"                    # expect True
Test-Path ".qoder\wiki\credentials.md"                                    # expect True
python --version                                                          # expect "Python 3.x"
```

If the first line says `False`, rebuild the tool:

```powershell
pwsh -NoProfile -File scripts\cargo_build.ps1 build
```

If a `models` or `vendor` line says `False`, re-create the OCR helper files:

```powershell
python scripts\setup_ocr_vendor.py
```

(If `models\rapidocr` is missing — the document-OCR models live on a link into
`D:\LLM_Models\Qwen\PopTrans` — re-make the link:)

```powershell
New-Item -ItemType Junction -Path "models\rapidocr" -Target "D:\LLM_Models\Qwen\PopTrans\dist-go\models\rapidocr"
```

---

## Workflow A — I changed my course selection on jwiec

Do this **after** you have finished selecting/dropping courses on the jwiec website.

Copy the whole block into PowerShell, one line at a time:

```powershell
cd d:\LLM_models\Zhipu\shutcm-timetable-2026
D:\cache\cargo-target\shutcm-ingest\debug\shutcm-ingest.exe jwiec
python scripts\build.py
python scripts\validate.py
```

### What you should see

Step 1 (`shutcm-ingest.exe jwiec`) — takes ~2 minutes:

```
[login] reusing persisted session            (or, if expired:)
[login] attempt 1: captcha OCR = "4622"      ← the tool reads the picture itself
[login] success ...
[throttle] jwiec 11s rule: waiting 7.3s      ← normal, do not close the window
[dump] selected: 7 courses
[available] list loaded via POST searchCourseViewAction: 57 courses
```

Step 2 (`build.py`) — should print a line like:

```
[jwiec] myCourses=7 catalogCorrected=56
wrote public/data.js (213 KB) and public/data.json; groups=21 catalog=140
```

`myCourses` must equal the number of courses you actually selected. If it doesn't,
stop and see the error table below.

Step 3 (`validate.py`) — **must** print:

```
RESULT: PASS  (0 warning(s), 0 failures)
```

### Optional but recommended: look at the result first

```powershell
cd public
python -m http.server 8741
```

Open **http://localhost:8741** in your browser, check 我的课表 / the groups, then
press `Ctrl+C` in PowerShell to stop the preview. (Your own course list is *not*
built into the site — on the public site, "My Timetable" is unlocked by uploading
`data\jwiec\selected.json` and entering your School ID.)

### Publish

```powershell
cd d:\LLM_models\Zhipu\shutcm-timetable-2026
git add public/data.js public/data.json
git commit -m "data: updated course selection"
git push origin dev
git checkout main
git merge --ff-only dev
git push origin main
git checkout dev
```

The website (Vercel) rebuilds itself from `main` within ~1–2 minutes. Check your
live URL — if it still shows old data, press `Ctrl+F5` (a hard refresh).

---

## Workflow B — A new Excel / PDF / calendar document arrived

### B1. Put the file where the tools can find it

Copy the new file(s) into the **`input\`** folder
(`d:\LLM_models\Zhipu\shutcm-timetable-2026\input`). Keep the school's original
filename; if two versions arrive, keep both (the tools pick the newest date-prefixed
jwiec file, and you choose PDFs in step B3).

Typical files and what they are:

| File you got | What it updates |
|---|---|
| `…国际学生推荐课表….pdf` (per-class grids) | the weekly timetable grids for all groups |
| `…排课表（含课程容纳人数)….pdf` or `…教室安排.xls` | the course catalogue (rooms, capacity, teachers) |
| `20XX-20XX学年校历.pdf` / `.png` | school-term dates (→ `data\calendar.json`) |
| `…指导性教学计划.pdf` | the 5-year degree roadmap (→ `data\plans.json`) |

### B2. Let the tool read the documents (this is the "ingest" step)

```powershell
cd d:\LLM_models\Zhipu\shutcm-timetable-2026
D:\cache\cargo-target\shutcm-ingest\debug\shutcm-ingest.exe ingest
```

It converts every file under `input\` into readable markdown inside `data\ingest\`
(one `.md` per source file, plus a `_manifest.json` status list).

- Tables from Excel/HTML come out exact.
- Scanned images (PNG/JPG, e.g. a calendar) are read by the built-in Chinese OCR.
  You can check any image yourself:

  ```powershell
  D:\cache\cargo-target\shutcm-ingest\debug\shutcm-ingest.exe dococr "input\2026年校历.png"
  ```

- A few PDFs print `pdf (error) … pdf-extract panicked (unsupported CMap)`.
  **This is expected** — those fancy Chinese PDFs are handled by `build.py` directly
  instead. Do not worry about them.

Open `data\ingest\` and skim the new `.md` files — that is your proof the school's
document was read correctly.

### B3. Tell the builder which files are the current authorities

Open `scripts\build.py` in any text editor (Notepad is fine). Lines 30–33 name the
source files actually used:

```python
TIMETABLE_XLS = INPUT / "2026-2027-1国际学生推荐课程表20260912.xls"
CATALOG_XLS   = INPUT / "2026-2027-1国际学生教室安排.xls"
TIMETABLE_PDF = INPUT / "2026-2027-2国际学生推荐课表（教室更新）.pdf"
CATALOG_PDF   = INPUT / "2026-2027-2排课表（含课程容纳人数).pdf"
```

Change the file names in quotes to match the **new** files you placed in `input\`
(exact spelling, including （）brackets). Save the file.

**New semester only:** also open `data\semester.json` and update the active semester
name, dates and `teachingWeeks`; open `data\calendar.json` if the bell schedule or
term dates changed (these two files decide "current week" highlighting).

**New teaching plan PDF:** `data\plans.json` is transcribed by hand — ask for a
senior-engineer pass, or add a new top-level key by intake year following the
existing shape. The site picks it up automatically.

### B4. Re-run the jwiec fetch (the live system always wins)

```powershell
D:\cache\cargo-target\shutcm-ingest\debug\shutcm-ingest.exe jwiec
```

(Workflow A above explains the output. Where the PDFs and jwiec disagree, the build
applies **jwiec corrections** — that is by design.)

### B5. Build, check, publish

Same as Workflow A:

```powershell
python scripts\build.py      # expect: [jwiec] myCourses=… catalogCorrected=… then "wrote public/data.js …"
python scripts\validate.py   # expect: RESULT: PASS
```

…then the Publish block from Workflow A.

---

## When something goes wrong

Read the **last 3–5 lines** PowerShell printed, and find them below.
Nothing destructive happens on errors: your previous data files are kept until a
run succeeds.

| Message you see | What it means | What to do |
|---|---|---|
| `no username (.qoder/wiki/credentials.md …)` | login info not found | Make sure `.qoder\wiki\credentials.md` exists with lines starting `Username:` and `Password:` |
| `login failed: captcha not solved in 8 attempts` | the picture code was misread 8 times | Just re-run the command. If it repeats, open the newest `_scratch\_captcha_attempt8.png` — if you can read the code, run `…\shutcm-ingest.exe ocr _scratch\_captcha_attempt8.png` and report what it prints |
| `selected-courses page parsed 0 courses … keeping previous snapshots` | server sent an empty page (session or anti-bot) | Re-run. If it repeats, wait 5 minutes (the server may have paused you for fast requests) and try again. Never run two copies at once |
| `searchCourseViewAction success=false` / `无选课课程` note | the current selection round offers no courses to pick right now (server-side state — common between round phases) | Nothing is broken: your **selected** courses were still fetched and saved. Re-run `jwiec` when the round's course pool opens; meanwhile `build.py` uses the previous available snapshot |
| `[available] attempt 1 failed … re-seeding` (then succeeds) | transient server hiccup | The tool retries by itself — just wait |
| `missing …vendor/onnxruntime/onnxruntime.dll: run scripts/setup_ocr_vendor.py` | OCR helper was cleaned away | Run `python scripts\setup_ocr_vendor.py` then re-run |
| `det or rec model missing` / dococr says unavailable | the `models\rapidocr` link is broken (PopTrans folder moved) | Re-create the junction (see One-time health check) |
| `pdf-extract panicked (unsupported CMap/font)` during `ingest` | pretty Chinese PDF the fast reader can't open | **Ignore** — `build.py` reads these PDFs with its own engine |
| `ModuleNotFoundError: xlrd` or `fitz` | Python helper packages missing | `pip install xlrd PyMuPDF` (mirror is already configured) |
| `python: The term 'python' is not recognized…` | PATH issue, not a project issue | Close PowerShell, open a fresh one, retry; if still broken: `winget install Python.Python.3.12` |
| `RESULT: FAIL` in validate.py | generated data broke a rule | Read each `FAIL:` line — it says the group/course and the reason. Usual fix: re-run `python scripts\build.py` with the right file names in step B3. **Never** hand-edit `public\data.js` to "fix" a FAIL |
| `warn: … noRoom=[…]` (warnings only, still PASS) | a course has no room assigned in the source PDF | Nothing to do — the site shows 待定. It disappears when the school publishes the room |
| `git push` hangs or fails | HTTPS is slow/blocked on this network; we use SSH | Check the remote shows `git@github.com-daoistvet:…` with `git remote -v`; retry once; test with `ssh -T git@github.com-daoistvet` (expect "Hi daoistvet!") |
| `git merge --ff-only dev` refuses | main has other changes | Don't force it — ask for help; nothing is lost |
| Website still shows old data | deploy in progress or cached page | Wait 2 minutes, open the Vercel deployment log, then `Ctrl+F5` on the site |
| `unknown provider` / LLM errors | only if you used `--llm` | Normal runs never need `--llm`. Drop the flag and everything works |

**Still stuck?** Every run leaves readable evidence:
`data\jwiec\*.md` (what was fetched, in English-table form), `data\ingest\*.md`
(what each document contained), and `_scratch\_captcha_attempt*.png`. Copy the exact
error text when asking for help — it's enough to diagnose.

---

## Glossary (plain words)

- **jwiec** — the university's course-selection portal (教务处系统).
- **snapshot** — the raw web page saved to `input\jwiec\` as proof of what the
  portal showed on that date. Local only.
- **dump** — the clean table (`data\jwiec\selected.md/.json`, `available.md/.json`)
  produced from a snapshot. This is the *authoritative* data.
- **catalogue corrections** — when a PDF says teacher X but jwiec says Y, the build
  uses Y (jwiec is live) and reports how many were corrected.
- **group grid** — the per-class weekly timetable (21 groups like `26中医-1`).
- **junction** — a Windows shortcut-folder that costs no disk space;
  `models\rapidocr` points at already-downloaded OCR models elsewhere on D:.
- **validate.py** — the referee. It checks 20+ rules (dates, credits, i18n parity,
  room labels) before anything is allowed online. `RESULT: PASS` = safe to publish.
- **Vercel** — the free host that turns a `git push` to `main` into the live website.
