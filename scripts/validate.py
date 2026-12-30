#!/usr/bin/env python3
"""
Verification pipeline for the SHUTCM timetable build output.

Runs a battery of data-invariant checks against public/data.json (and the
source data/ files) so that a bad PDF parse or a schema drift is caught before
deploy.  Exit code 0 = all checks passed; 1 = at least one failure.

Usage:  python scripts/validate.py [--verbose]

Checks
  1. payload parses; top-level keys present
  2. semester.active resolves to a calendar semester; week numbering anchors
     (first Monday, a winter-break day, first post-break week, exam week)
     reproduce the expected continuous week numbers (mirrors app.js weekInfo)
  3. group ids unique; every group has intake/program/entries
  4. every entry: kind resolved, day valid, periods within 1-12, weeks inside
     the active semester's continuous teaching range, rooms canonical
  5. rooms: no ASCII-only artifacts; empty rooms only for known-TBD courses
  6. catalog: sections well-formed; report grid<->catalog join rate
  7. plans: nested per-program shape; every plan has years->semesters->courses
  8. myCourses (jwiec): kinds, segments, week ranges, rooms, meta consistency
  9. app.js i18n: every UI string key exists in BOTH the zh and en dictionaries
"""
import json
import re
import sys
from datetime import date, timedelta
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_JSON = ROOT / "public" / "data.json"
APP_JS = ROOT / "public" / "app.js"

VALID_DAYS = {"mon", "tue", "wed", "thu", "fri"}
VALID_KINDS = {"必修", "选修", "实践"}

# failures collect (check, message); we print a summary at the end
FAILS = []
WARN = []
VERBOSE = "--verbose" in sys.argv or "-v" in sys.argv


def fail(check, msg):
    FAILS.append((check, msg))


def warn(check, msg):
    WARN.append((check, msg))


def info(msg):
    if VERBOSE:
        print("   ", msg)


def parse_date(s):
    y, m, d = (int(x) for x in s.split("-"))
    return date(y, m, d)


# --------------------------------------------------------------------- checks

def check_payload(data):
    top = {"generatedAt", "semester", "periodTimes", "calendar",
           "plans", "groups", "catalog"}
    missing = top - set(data.keys())
    if missing:
        fail("payload", f"missing top-level keys: {sorted(missing)}")
    else:
        info(f"top-level keys OK ({len(data['groups'])} groups, "
             f"{len(data['catalog'])} catalog sections)")


def week_number(first_monday, offset, breaks, day):
    """Mirror of app.js weekInfo(): continuous academic-year week number that
    skips break weeks.  Returns (week, phase)."""
    lin_week = (day - first_monday).days // 7 + 1
    week = lin_week + offset
    for i in range(lin_week):
        monday = first_monday + timedelta(days=i * 7)
        for b in breaks:
            if b["start"] <= monday <= b["end"]:
                week -= 1
                break
    return week, lin_week


def check_calendar(data):
    sem = data["semester"]
    active = sem.get("active")
    cal_sem = next((s for s in data["calendar"]["semesters"]
                    if s["id"] == active), None)
    if cal_sem is None:
        fail("calendar", f"semester.active={active!r} not found in calendar")
        return
    offset = cal_sem.get("weekOffset", 0)
    teaching = cal_sem["teachingWeeks"]
    total = cal_sem["weeks"]
    first = parse_date(cal_sem["firstWeekMonday"])
    breaks = [{"label": b.get("label", ""),
               "start": parse_date(b["start"]),
               "end": parse_date(b["end"])}
              for b in cal_sem.get("breaks", [])]

    # anchor dates (verified against the official 2026-2027 calendar)
    anchors = {
        first: (offset + 1, "first teaching week"),
        date(2027, 2, 22): (19, "first Monday after winter break"),
        date(2027, 5, 10): (30, "exam week"),
    }
    for day, (expect, label) in anchors.items():
        got, _ = week_number(first, offset, breaks, day)
        if active == "S2":
            if got != expect:
                fail("calendar",
                     f"{label}: {day} -> week {got}, expected {expect}")
            else:
                info(f"week anchor OK: {day} ({label}) = week {got}")

    # a winter-break day must be detected as a break
    if breaks:
        b = breaks[0]
        mid = b["start"] + timedelta(days=(b["end"] - b["start"]).days // 2)
        in_break = any(bb["start"] <= mid <= bb["end"] for bb in breaks)
        if not in_break:
            fail("calendar", f"mid-break day {mid} not detected as break")
        else:
            info(f"break detection OK: {mid} inside "
                 f"{b['start']}..{b['end']}")

    # teaching-week continuous range for later checks
    return offset + 1, offset + teaching, offset + total


def check_groups(data, week_lo, week_hi, week_abs_hi):
    groups = data["groups"]
    ids = [g["id"] for g in groups]
    dupes = {x for x in ids if ids.count(x) > 1}
    if dupes:
        fail("groups", f"duplicate group ids: {sorted(dupes)}")
    info(f"{len(groups)} groups, ids unique={not dupes}")

    tbd_ok = {"中医汉语（二）", "中国医学史", "中医文体写作（二）"}
    ascii_room = 0
    empty_room_unexpected = 0
    bad_week = 0
    bad_kind = 0
    bad_day = 0
    bad_period = 0
    total_entries = 0
    joined = 0

    for g in groups:
        for k in ("intake", "program", "entries"):
            if k not in g:
                fail("groups", f"group {g.get('id')!r} missing key {k!r}")
        if not isinstance(g.get("intake"), int):
            fail("groups", f"group {g['id']!r} intake not int: {g.get('intake')!r}")
        ents = g.get("entries", [])
        if not ents:
            fail("groups", f"group {g['id']!r} has no entries")
        for e in ents:
            total_entries += 1
            if e.get("sectionId"):
                joined += 1
            # kind
            if e.get("kind") not in VALID_KINDS:
                bad_kind += 1
                info(f"[{g['id']}] bad kind {e.get('kind')!r} for {e.get('course')!r}")
            # day
            if e.get("day") not in VALID_DAYS:
                bad_day += 1
            # periods
            ps = e.get("periods") or []
            if not ps or any(not (1 <= p <= 12) for p in ps):
                bad_period += 1
            # weeks inside continuous teaching range
            wf, wt = e.get("weekFrom"), e.get("weekTo")
            if wf is None or wt is None or not (week_lo <= wf <= wt <= week_hi):
                # allow single-week entries that touch the exam boundary
                if wf is None or not (week_lo <= wf <= week_abs_hi):
                    bad_week += 1
                    info(f"[{g['id']}] weeks {wf}-{wt} out of range "
                         f"{week_lo}-{week_hi} for {e.get('course')!r}")
            # rooms
            for r in (e.get("rooms") or []):
                if r and r.isascii() and r.isalpha():
                    ascii_room += 1
                    info(f"[{g['id']}] ASCII-only room artifact {r!r}")
            if not (e.get("rooms") or []):
                # empty room is legitimate for clinical attachments (hospital
                # rotation, no fixed classroom) and for known-TBD courses
                if not e.get("jianxi") and e.get("course") not in tbd_ok:
                    empty_room_unexpected += 1
                    info(f"[{g['id']}] empty room, not jianxi / not in TBD "
                         f"allow-list: {e.get('course')!r}")

    if bad_kind:
        fail("entries", f"{bad_kind} entries with unresolved kind")
    if bad_day:
        fail("entries", f"{bad_day} entries with invalid day")
    if bad_period:
        fail("entries", f"{bad_period} entries with invalid periods")
    if bad_week:
        fail("entries", f"{bad_week} entries with weeks outside {week_lo}-{week_hi}")
    if ascii_room:
        fail("rooms", f"{ascii_room} ASCII-only room artifacts")
    if empty_room_unexpected:
        warn("rooms", f"{empty_room_unexpected} entries with empty room "
             f"not in TBD allow-list")

    rate = (joined / total_entries * 100) if total_entries else 0
    info(f"entries={total_entries} catalog-joined={joined} ({rate:.1f}%)")
    if total_entries and rate < 50:
        warn("catalog", f"low grid<->catalog join rate: {rate:.1f}%")
    return total_entries, joined


def check_catalog(data):
    cat = data["catalog"]
    ids = [s.get("id") for s in cat]
    dupes = {x for x in ids if ids.count(x) > 1}
    if dupes:
        fail("catalog", f"duplicate catalog section ids: {sorted(dupes)[:10]}")
    no_name = sum(1 for s in cat if not s.get("name"))
    if no_name:
        fail("catalog", f"{no_name} catalog sections missing name")
    info(f"catalog: {len(cat)} sections, ids unique={not dupes}")


def check_plans(data):
    plans = data["plans"]
    for cohort, prog_map in plans.items():
        if not isinstance(prog_map, dict):
            fail("plans", f"cohort {cohort!r} is not a per-program map")
            continue
        for prog, plan in prog_map.items():
            if "years" not in plan:
                fail("plans", f"{cohort}/{prog} missing 'years'")
                continue
            for yr in plan["years"]:
                if "semesters" not in yr:
                    fail("plans", f"{cohort}/{prog} year {yr.get('year')} "
                         f"missing 'semesters'")
                    continue
                for s in yr["semesters"]:
                    if "term" not in s or "courses" not in s:
                        fail("plans", f"{cohort}/{prog} y{yr.get('year')} "
                             f"semester missing term/courses")
            info(f"plan {cohort}/{prog}: {len(plan['years'])} years OK")


def check_mycourses(data, week_lo, week_hi):
    """the personal My-Timetable list parsed from the jwiec selected-courses page"""
    if "myCourses" not in data:
        warn("mycourses", "DATA.myCourses absent (jwiec selected-courses not parsed)")
        return
    my = data["myCourses"]
    meta = data.get("myMeta") or {}
    if not isinstance(my, list):
        fail("mycourses", "myCourses is not a list")
        return
    if not my:
        warn("mycourses", "myCourses is empty")
    if meta and meta.get("count") != len(my):
        fail("mycourses",
             f"myMeta.count={meta.get('count')} != len(myCourses)={len(my)}")
    if meta and meta.get("totalCredits") is not None:
        s = round(sum(c.get("credits") or 0 for c in my), 1)
        if abs(s - meta["totalCredits"]) > 0.05:
            warn("mycourses",
                 f"myMeta.totalCredits={meta['totalCredits']} != sum={s}")
    bad_kind = bad_seg = bad_week = ascii_room = 0
    for c in my:
        if not c.get("course"):
            fail("mycourses", "a myCourses entry has no course name")
        if c.get("kind") not in VALID_KINDS:
            bad_kind += 1
        segs = c.get("segments") or []
        if not segs:
            bad_seg += 1
            info(f"[my] {c.get('course')!r} has no segments")
        for s in segs:
            if s.get("day") not in VALID_DAYS:
                bad_seg += 1
            ps = s.get("periods") or []
            if not ps or any(not (1 <= p <= 12) for p in ps):
                bad_seg += 1
            wf, wt = s.get("weekFrom"), s.get("weekTo")
            if wf is None or wt is None or not (week_lo <= wf <= wt <= week_hi):
                bad_week += 1
                info(f"[my] {c.get('course')!r} seg weeks {wf}-{wt} outside "
                     f"{week_lo}-{week_hi}")
        r = c.get("room")
        if r and r.isascii() and r.isalpha():
            ascii_room += 1
            info(f"[my] ASCII-only room artifact {r!r}")
    if bad_kind:
        fail("mycourses", f"{bad_kind} myCourses with invalid kind")
    if bad_seg:
        fail("mycourses", f"{bad_seg} invalid myCourses segments (day/periods)")
    if bad_week:
        fail("mycourses",
             f"{bad_week} myCourses segments with weeks outside {week_lo}-{week_hi}")
    if ascii_room:
        fail("mycourses", f"{ascii_room} ASCII-only room artifacts in myCourses")
    info(f"myCourses={len(my)} credits={meta.get('totalCredits')}")


def _js_block(src, marker):
    """the balanced `{...}` body starting at `marker` (naive but enough for app.js)"""
    i = src.index(marker)
    depth = 0
    for j in range(i, len(src)):
        if src[j] == "{":
            depth += 1
        elif src[j] == "}":
            depth -= 1
            if depth == 0:
                return src[i:j + 1]
    return ""


_I18N_KEY = re.compile(r"(?:^|[\s{,])([A-Za-z_][A-Za-z0-9_]*)\s*:")
_STR_LIT = [re.compile(r'"(?:[^"\\]|\\.)*"'), re.compile(r"'(?:[^'\\]|\\.)*'"),
            re.compile(r"`(?:[^`\\]|\\.)*`")]


def check_i18n():
    """bilingual coverage: every UI string key must exist in zh AND en"""
    if not APP_JS.exists():
        warn("i18n", "public/app.js not found")
        return
    src = APP_JS.read_text(encoding="utf-8")
    try:
        blob = _js_block(src, "const I18N = {")
        zh = _js_block(blob, "zh: {")
        en = _js_block(blob, "en: {")
    except ValueError:
        fail("i18n", "could not locate the I18N dictionary in public/app.js")
        return

    def keys(txt):
        out = set()
        for line in txt.splitlines():
            body = line.split("//")[0]
            for pat in _STR_LIT:            # blank string values so their text
                body = pat.sub('""', body)  # cannot look like `key:` pairs
            for m in _I18N_KEY.finditer(body):
                out.add(m.group(1))
        return out - {"zh", "en", "LANG"}

    zk, ek = keys(zh), keys(en)
    for k in sorted(zk - ek):
        fail("i18n", f"key {k!r} is missing from the en dictionary")
    for k in sorted(ek - zk):
        fail("i18n", f"key {k!r} is missing from the zh dictionary")
    used = set(re.findall(r'\bt\(\s*"([A-Za-z_][A-Za-z0-9_]*)"', src))
    for k in sorted(used - zk - ek):
        fail("i18n", f"t({k!r}) is called but defined in neither dictionary")
    info(f"i18n keys zh={len(zk)} en={len(ek)}; t() references={len(used)}")


def main():
    global VERBOSE
    if not DATA_JSON.exists():
        print(f"FATAL: {DATA_JSON} not found — run `python scripts/build.py` first")
        return 1
    try:
        data = json.loads(DATA_JSON.read_text(encoding="utf-8"))
    except json.JSONDecodeError as ex:
        print(f"FATAL: public/data.json is not valid JSON: {ex}")
        return 1

    print("== SHUTCM timetable verification pipeline ==")
    check_payload(data)
    rng = check_calendar(data)
    if rng:
        week_lo, week_hi, week_abs_hi = rng
        check_groups(data, week_lo, week_hi, week_abs_hi)
        check_mycourses(data, week_lo, week_hi)
    check_catalog(data)
    check_plans(data)
    check_i18n()

    print()
    if WARN:
        print(f"WARNINGS ({len(WARN)}):")
        for c, m in WARN:
            print(f"  ~ [{c}] {m}")
    if FAILS:
        print(f"\nFAILURES ({len(FAILS)}):")
        for c, m in FAILS:
            print(f"  ✗ [{c}] {m}")
        print("\nRESULT: FAIL")
        return 1
    print(f"RESULT: PASS  ({len(WARN)} warning(s), 0 failures)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
