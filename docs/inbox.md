# Inbox — pending questions for the owner

Questions deferred during the Rust `shutcm-ingest` build (2026-12-30).
Answer inline or in chat; the tool works with the stated defaults until then.

## 1. Stack substitutions vs the proposed architecture

The proposed stack named Obscura (V8 browser), `ddddocr-rs`,
`easyexcel_tabular` / `easyexcel_markdown`. Verified reality:

- **Obscura** exists (github.com/h4ckf0r0day/obscura) but is unnecessary: jwiec
  login is a plain form POST (`UserJson/loginAction.action`) — a pure
  `reqwest` HTTP session with cookie jar does it with **no browser, no CDP, no
  Chromium** at all, which satisfies the intent better.
- **ddddocr-rs**: used the ddddocr ONNX model directly via `ort`
  (load-dynamic + vendored `onnxruntime.dll`) — same model, exact preprocessing
  and CTC decode ported from the Python reference.
- **easyexcel_tabular / easyexcel_markdown**: no such published crates found.
  Substituted `calamine` (xls/xlsx) + `scraper` (HTML tables with
  rowspan/colspan grid expansion) + hand-rolled GFM writer.

**Q: OK to keep these substitutions, or do you want the named crates pursued?**
Default: keep substitutions.
A01: Approved. Keep these substitutions. 

## 2. Image OCR (Chinese + English) for input/ documents

Captcha OCR (ddddocr, 4-char alphanumeric) is done. General document OCR
(e.g. `input/2026年校历.png`) is **not** — ddddocr is captcha-specialized.
Options: PaddleOCR ONNX (best zh accuracy, heavier vendoring), RapidOCR
(same models, lighter runtime), or Tesseract (weakest zh). Currently image
inputs get a `pending-ocr` stub in `data/ingest/`.

**Q: which OCR engine for documents, and is the calendar PNG worth OCRing at
all (the calendar data is already in `data/calendar.json`)?**
Default: stub until answered; calendar already covered by existing data.
A02: If PaddleOCR ONNX is <500MB use it, otherwise use RapidOCR. Scan the entire D:\LLM_Models and if PaddleOCR or RapidOCR already available hard-link to it (NTFS junction) to save disk space. OCR calendar: future years will have new calendars, in similar format. 

## 3. "My Timetable" personal view scope

The selected-courses dump is personal (student name embedded; kept out of the
public repo). Should the site get a private/local "My Timetable" view built
from `data/jwiec/selected.json`, or do the dumps only serve as authoritative
corrections to the public catalog?

**Q: personal view in scope?** Default: dumps feed catalog corrections only.
A03: Yes, private My Timetable. If possible, use web methods that do not rely on any dynamic backend / processing, e.g. cookies only. The password is School ID, e.g. 2024511556 , and if wrong or cancel from prompt, no My Timetable is shown. User upload a json file of their selected courses. 

## 4. build.py → Rust port extent

`scripts/build.py` (PyMuPDF coordinate grid parser) stays Python for now; the
Rust tool overlays jwiec data as authoritative. Full port of the PDF grid
parser to Rust is a large effort with regression risk.

**Q: keep the hybrid (Python build + Rust ingest/overlay), or plan a full Rust
port later?** Default: hybrid.
A04: hybrid. 

## 5. Unattended `--llm` needs a pay-as-you-go key

The Bailian **Token Plan** key (`Qwen_Dec_2026`, `sk-sp-`) is licensed for
interactive agent use only. The tool's optional `--llm` assist runs
unattended, so it needs a pay-as-you-go `sk-` key in `BAILIAN_API_KEY`.
Model routing follows the pinned tiers (qwen3.8-flash worker default).

**Q: provide a pay-as-you-go key, or keep `--llm` disabled?**
Default: `--llm` off; everything works without any LLM.
A05: Default LLM off. I want you to build endpoints to connect to Bailian Token plan, Aliyun pay as you go, Deepseek endpoint, Xiaomi Mimo pay as you go, Xiaomi token plan, Zhipu Bigmodel.cn coding plan, Bigmodel.cn pay as you go. 

## 6. Subagent delegation mechanism

The original ask was to delegate to qwen-3.8-flash subagents. This harness's
Agent tool only exposes Browser/CodeReview/ComputerUse — no custom
`subagent_type` dispatch. The `~/.zcode/agents/` definitions exist but aren't
reachable from here.

**Q: run delegation from ZCode instead, or accept direct implementation here?**
Default: direct implementation (already underway).
A06: Subagents enabled by new skills. I have restarted Qoder IDE, pls try and see. No Zcode delegation. 

## 7. Scratch cleanup approval

`_scratch/ECC`, `_scratch/ruflo`, `_scratch/omc`, `_scratch/skill_stage`
(skill-import sources, ~6 MB incl. a GIF) plus probe artifacts are no longer
needed. Nothing is auto-deleted per policy.

**Q: approve deletion of the four skill-source dirs?** Default: keep.
Q07: Keep for now. 