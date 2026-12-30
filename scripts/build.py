# -*- coding: utf-8 -*-
"""
Build script for the SHUTCM international-student timetable site.

Reads:
  input/2026-2027-1国际学生推荐课程表20260912.xls  weekly grid, one sheet per class group
  input/2026-2027-1国际学生教室安排.xls            course-section catalog (code/credits/teacher/room)
  data/plans.json                                  curated 5-year teaching plans (from PDFs)
  data/calendar.json                               academic calendar + period times (from official calendar image)

Writes:
  public/data.js   (window.DATA = {...})  and  public/data.json (same payload, for debugging)

Re-run after dropping in a new semester's xls files:  python scripts/build.py
"""
import json
import re
import sys
from datetime import date, datetime, timedelta
from pathlib import Path

import xlrd
import fitz  # PyMuPDF, for the semester-2 PDF inputs

ROOT = Path(__file__).resolve().parent.parent
INPUT = ROOT / "input"
DATA = ROOT / "data"
PUBLIC = ROOT / "public"

TIMETABLE_XLS = INPUT / "2026-2027-1国际学生推荐课程表20260912.xls"
CATALOG_XLS = INPUT / "2026-2027-1国际学生教室安排.xls"
TIMETABLE_PDF = INPUT / "2026-2027-2国际学生推荐课表（教室更新）.pdf"
CATALOG_PDF = INPUT / "2026-2027-2排课表（含课程容纳人数).pdf"
JWIEC_DIR = INPUT / "jwiec"   # authoritative 教务处 course-selection exports (SingleFile HTML)

DAY_KEYS = ["mon", "tue", "wed", "thu", "fri"]
DAY_CN = ["一", "二", "三", "四", "五"]
# body rows -> period numbers (row 10 is the morning/afternoon separator)
ROW2PERIOD = {5: 1, 6: 2, 7: 3, 8: 4, 9: 5, 11: 6, 12: 7, 13: 8, 14: 9, 15: 10, 16: 11, 17: 12}

UNITS = {"mon": "周一", "tue": "周二", "wed": "周三", "thu": "周四", "fri": "周五"}


def norm(s):
    """normalise a course name for matching"""
    if s is None:
        return ""
    s = str(s)
    s = s.replace("\n", "").replace("\r", "").replace(" ", "").replace("\u3000", "")
    s = s.replace("(", "（").replace(")", "）")
    return s


# ---------------------------------------------------------------- text tokens

RE_WEEKS = re.compile(r"(\d{1,2})\s*[-–—~～]\s*(\d{1,2})\s*周")
RE_WEEK1 = re.compile(r"(?<![\d])(\d{1,2})\s*周")
RE_FROM_WEEK = re.compile(r"从第\s*(\d{1,2})\s*周(?:开始)?")
RE_WEEK_ENUM = re.compile(r"(?:\d{1,2}\s*[、,，]\s*)+\d{1,2}(?:\s*[-–—~～]\s*\d{1,2})?\s*周")
RE_PARITY = re.compile(r"[（(]\s*([单双])\s*[)）]")
RE_PERIODS = re.compile(r"[（(]\s*(\d{1,2})\s*[-–]\s*(\d{1,2})\s*节\s*[)）]")
RE_JIE = re.compile(r"[（(]\s*(\d{1,2})\s*节\s*[)）]")
RE_TIME = re.compile(r"[（(]\s*(\d{1,2}[:：]\d{2})\s*[-–]\s*(\d{1,2}[:：]\d{2})\s*[)）]")
RE_START_TIME = re.compile(r"(?:[（(]\s*)?(\d{1,2}[:：]\d{2})\s*开始(?:\s*[)）])?")
RE_ROOM_CN = re.compile(
    r"(国教院\s*\d+|标\s*\d+(?:\s*/\s*\d+)*|\d+号楼\d+(?:\s*\d+楼[\u4e00-\u9fa5]{0,4})?"
    r"|解剖楼\s*\d+|[\u4e00-\u9fa5]{2,4}医院[\u4e00-\u9fa5\d]{0,14}"
    r"|全球合作伙伴中心报告厅|体育馆|博物馆|标准化|待定)")
RE_ROOM_NUM = re.compile(r"(?<![\d])(\d{4,5})(?![\d])")
RE_HOURS_PAREN = re.compile(r"[（(]\s*(\d{1,3})\s*[)）]")

# last teaching week number of the active semester; semesters use continuous
# academic-year numbering (S1 = 1-14, S2 = 16-29); set from calendar in main()
LAST_TEACH_WEEK = 14


def extract_tokens(line):
    """pull weeks/parity/periods/time/room tokens out of one line of a cell.
    returns (tokens_dict, leftover_text)"""
    t = {"weeks": [], "parity": None, "periods": None, "time": None, "rooms": [],
         "hours": None, "teacher": None}
    rest = line
    m = RE_FROM_WEEK.search(rest)
    if m:
        w = int(m.group(1))
        t["weeks"].append((w, max(w, LAST_TEACH_WEEK)))
        rest = RE_FROM_WEEK.sub("", rest)
    # week enumerations: '18、21、25、28周' / '16、18-29周' -> explicit week list
    m = RE_WEEK_ENUM.search(rest)
    if m:
        for part in re.split(r"[、,，]", m.group(0).rstrip()[:-1]):
            part = part.strip()
            if not part:
                continue
            mm = re.match(r"(\d{1,2})\s*[-–—~～]\s*(\d{1,2})$", part)
            if mm:
                t["weeks"].append((int(mm.group(1)), int(mm.group(2))))
            elif part.isdigit():
                t["weeks"].append((int(part), int(part)))
        rest = rest[:m.start()] + rest[m.end():]
    for m in RE_WEEKS.finditer(rest):
        t["weeks"].append((int(m.group(1)), int(m.group(2))))
    rest = RE_WEEKS.sub("", rest)
    for m in RE_WEEK1.finditer(rest):
        w = int(m.group(1))
        t["weeks"].append((w, w))
    rest = RE_WEEK1.sub("", rest)
    m = RE_PARITY.search(rest)
    if m:
        t["parity"] = m.group(1)
        rest = RE_PARITY.sub("", rest, count=1)
    m = RE_PERIODS.search(rest)
    if m:
        t["periods"] = (int(m.group(1)), int(m.group(2)))
        rest = RE_PERIODS.sub("", rest, count=1)
    rest = re.sub(r"([（(]\s*\d{1,2}\s*节)\s*[,，、]\s*", r"\1）", rest)
    rest = RE_JIE.sub("", rest)
    m = RE_TIME.search(rest)
    if m:
        t["time"] = m.group(1) + "-" + m.group(2)
        rest = RE_TIME.sub("", rest, count=1)
    m = RE_START_TIME.search(rest)
    if m and not t["time"]:
        t["time"] = m.group(1) + "开始"
        rest = RE_START_TIME.sub("", rest, count=1)
    for m in RE_ROOM_CN.finditer(rest):
        t["rooms"].append(re.sub(r"\s+", "", m.group(1)))
    rest = RE_ROOM_CN.sub("", rest)
    for m in RE_ROOM_NUM.finditer(rest):
        t["rooms"].append(m.group(1))
    rest = RE_ROOM_NUM.sub("", rest)
    # cells embed hours + teacher inline at line end: '中国医学史（35）杨奕望'
    m = re.search(r"[（(]\s*(\d{1,3})\s*[)）]\s*([\u4e00-\u9fa5]{2,4}等?)?\s*$", rest)
    if m and int(m.group(1)) <= 199:
        t["hours"] = int(m.group(1))
        t["teacher"] = m.group(2)
        rest = rest[:m.start()]
    rest = rest.replace("/", " ").replace("／", " ")
    rest = re.sub(r"[（(]\s*[)）]", "", rest)
    if rest.count("）") + rest.count(")") > rest.count("（") + rest.count("("):
        rest = re.sub(r"^[)）]+|[)）]+$", "", rest)
    rest = re.sub(r"\s+", " ", rest).strip(" 、,，.;；-")
    return t, rest


def looks_like_name(text):
    """does a leftover line look like (part of) a course name?"""
    if not text:
        return False
    if text in ("见习", "上", "下", "晚"):
        return False
    if RE_WEEKS.search(text) and len(RE_WEEKS.sub("", text).strip()) < 2:
        return False
    return True


# ---------------------------------------------------------------- cell reader

def cell_text(sh, r, c, datemode):
    """return the text content of a cell, or ''. Handles xlrd date artifacts
    (a typed '1-14周' that Excel mangled into a date) and numeric rooms."""
    try:
        ct = sh.cell_type(r, c)
        v = sh.cell_value(r, c)
    except Exception:
        return ""
    if ct == xlrd.XL_CELL_EMPTY or ct == xlrd.XL_CELL_BLANK or v is None:
        return ""
    if ct == xlrd.XL_CELL_DATE:
        # two known mangle modes: a room number (e.g. 8202) typed into a
        # date-formatted cell, or a weeks token ('1-13') auto-converted to a date
        try:
            tup = xlrd.xldate.xldate_as_tuple(v, datemode)
        except Exception:
            return ""
        iv = int(v) if float(v).is_integer() else None
        if iv is not None and 1000 <= iv <= 99999:
            return str(iv)
        if tup[0] in (0, 1) and 1 <= tup[1] <= 12 and 1 <= tup[2] <= 20 and tup[3] == 0:
            return f"{tup[1]}-{tup[2]}周"
        return ""
    if ct == xlrd.XL_CELL_NUMBER:
        if float(v).is_integer():
            return str(int(v))
        return str(v)
    if ct == xlrd.XL_CELL_TEXT:
        return str(v).replace("\r\n", "\n").replace("\r", "\n")
    return str(v)


# ---------------------------------------------------------------- legend

def parse_legend(sh, datemode):
    """teacher rows: find '任课教师' row, collect ※/★/△ course entries until 注： row"""
    start = None
    end = None
    for r in range(sh.nrows):
        c0 = cell_text(sh, r, 0, datemode)
        if "任课教师" in c0:
            start = r
        if start is not None and "注：" in cell_text(sh, r, 1, datemode) + c0:
            end = r
            break
    if start is None:
        return {}
    end = end if end is not None else sh.nrows
    blob = []
    for r in range(start, end):
        for c in range(1, sh.ncols):
            blob.append(cell_text(sh, r, c, datemode))
    text = " ".join(blob)
    return parse_legend_text(text)


def parse_legend_text(text):
    entries = {}
    for m in re.finditer(r"([※★△])([^※★△]+)", text):
        seg = m.group(2)
        seg = re.sub(r"注：.*", "", seg)
        kind = {"※": "必修", "★": "选修", "△": "实践"}[m.group(1)]
        mm = re.match(r"\s*([^(※★△:：]+?)\s*[（(]([\d.]+)[)）]\s*(?:[:：]?\s*(.*))?$", seg.strip())
        if mm:
            name, hours, teachers = mm.group(1), float(mm.group(2)), mm.group(3) or ""
        else:
            mm = re.match(r"\s*([^(※★△:：]+?)\s*[:：]([^※★△]*)", seg)
            if not mm:
                continue
            name, hours, teachers = mm.group(1), None, mm.group(2)
        name = norm(name)
        teachers = [t.strip() for t in re.split(r"[/、,，\s]+", teachers or "") if t.strip()]
        teachers = [t for t in teachers if t not in ("任选一项", "任选其一", "任选")]
        pick_one = "任选一项" in seg or "任选其一" in seg
        if name and name not in entries:
            entries[name] = {
                "kind": kind, "hours": hours, "teachers": teachers, "pickOne": pick_one,
            }
        else:
            if name in entries:
                entries[name]["pickOne"] = entries[name]["pickOne"] or pick_one
    if not entries:
        # marker-less legends (prep classes): '普通心理学（35）封冰...' —
        # name+hours recoverable; teachers left to the catalog join
        for m in re.finditer(
                r"([\u4e00-\u9fa5][\u4e00-\u9fa5（）()一二三四五六七八九十]{1,15}?)"
                r"[（(](\d{1,3}(?:\.\d+)?)[)）][\u4e00-\u9fa5]{2,4}?", text):
            name = norm(m.group(1))
            if name and name not in entries:
                entries[name] = {
                    "kind": None, "hours": float(m.group(2)),
                    "teachers": [], "pickOne": False,
                }
    return entries


# ---------------------------------------------------------------- catalog

def parse_catalog_schedule(s):
    """parse a schedule string like '1-14周一6.7.8周三3.4.5,5-11周二6.7.8(单)'
    into a list of parts: {weekFrom,weekTo,day,periods,parity}.
    A weeks prefix binds to the day right after it; parts without their own
    weeks inherit from the previous part."""
    parts = []
    seg_re = re.compile(
        r"(?:(\d{1,2})\s*[-–]\s*(\d{1,2})|(?<![\d])(\d{1,2}))?\s*(?=周[一二三四五六日])"
        r"周([一二三四五六日])\s*([0-9.\s]+?)"
        r"(?=\s*周[一二三四五六日]|$|[,，;；]|[（(][单双][)）])"
        r"\s*(?:[（(]([单双])[)）])?")
    prev_wf, prev_wt = None, None
    for m in seg_re.finditer(s or ""):
        wf = wt = None
        if m.group(1):
            wf, wt = int(m.group(1)), int(m.group(2))
        elif m.group(3):
            wf = wt = int(m.group(3))
        if wf is None:
            wf, wt = prev_wf, prev_wt
        prev_wf, prev_wt = wf, wt
        daycn = m.group(4)
        if daycn not in DAY_CN:
            continue
        periods = []
        for p in re.findall(r"\d{1,2}", m.group(5) or ""):
            p = int(p)
            if 1 <= p <= 12:
                periods.append(p)
        parts.append({
            "weekFrom": wf, "weekTo": wt,
            "day": DAY_KEYS[DAY_CN.index(daycn)],
            "periods": sorted(set(periods)),
            "parity": m.group(6),
        })
    return parts


def load_catalog():
    wb = xlrd.open_workbook(str(CATALOG_XLS))
    sh = wb.sheet_by_index(0)
    sections = []
    for r in range(1, sh.nrows):
        def g(c):
            return cell_text(sh, r, c, wb.datemode).strip()
        name = g(2)
        if not name:
            continue
        sched = g(4)
        room, room_note = g(6), ""
        remark = g(7)
        if room == "见备注" and remark:
            first = re.split(r"[，,；;]", remark)[0].strip()
            if "周" not in first and len(first) < 30:
                room_note = remark
        try:
            credits = float(g(3))
        except ValueError:
            credits = None
        sections.append({
            "id": int(float(g(0) or 0)),
            "code": g(1),
            "name": name,
            "credits": credits,
            "scheduleRaw": sched,
            "parts": parse_catalog_schedule(sched),
            "teacher": g(5),
            "room": room,
            "roomNote": room_note,
            "remark": remark,
            "track": classify_track(name, remark),
        })
    return sections


def classify_track(name, remark):
    if re.search(r"[A-Za-z]{3}", name):
        return "english"
    if "泰国班" in remark:
        return "thai"
    if "IMU" in remark:
        return "imu"
    if "汉语言" in remark:
        return "lang"
    return "chinese"


# ---------------------------------------------------------------- sheet grid

def build_entries_xls(sh, datemode):
    """gather body entries per day column, block by block (morning/afternoon/
    evening). Block boundaries reset the "current entry" so a repeated course
    header in a new block opens a fresh option instead of merging."""
    BLOCKS = [(5, 9), (11, 14), (15, 17)]
    entries = []
    for ci, day in enumerate(DAY_KEYS):
        col = ci + 2
        for blk, (r0, r1) in enumerate(BLOCKS):
            cur = None
            for r in range(r0, r1 + 1):
                txt = cell_text(sh, r, col, datemode).strip()
                if not txt:
                    continue
                cell_lines = [ln.strip() for ln in txt.split("\n") if ln.strip()]
                for li, ln in enumerate(cell_lines):
                    tokens, leftover = extract_tokens(ln)
                    structural = bool(tokens["weeks"] or tokens["rooms"] or tokens["time"])
                    name_like = looks_like_name(leftover)
                    if ln == "见习" or (leftover == "见习" and not name_like):
                        if cur is not None:
                            cur["jianxi"] = True
                            cur["rows"].append(r)
                        else:
                            cur = new_entry(day, blk)
                            entries.append(cur)
                        continue
                    first_of_cell = (li == 0)
                    # complete = has both weeks and rooms already
                    cur_complete = cur is not None and cur["weeks"] and cur["rooms"]
                    if (first_of_cell and name_like
                            and (not structural or cur is None or cur_complete)):
                        # repeated course header (same name again) -> ignore
                        if cur is not None and norm("".join(cur["nameParts"])) == norm(leftover):
                            cur["rows"].append(r)
                            continue
                        cur = new_entry(day, blk)
                        cur["nameParts"] = [leftover]
                        cur["rows"] = [r]
                        merge_tokens(cur, tokens)
                        entries.append(cur)
                    else:
                        if cur is None:
                            continue
                        # a cell that opens with week/room data right after a
                        # complete entry starts a parallel option of that course
                        if first_of_cell and structural and cur_complete:
                            cur = new_entry(day, blk)
                            entries.append(cur)
                        cur["rows"].append(r)
                        merge_tokens(cur, tokens)
                        if leftover:
                            if cur["weeks"] or cur["rooms"] or cur["time"]:
                                cur.setdefault("subtitles", []).append(leftover)
                            else:
                                cur["nameParts"].append(leftover)
    return entries


def finalize_entries(entries, legend, catalog_by_name, plan_kinds, row2period=None,
                     default_weeks=(1, 14)):
    """normalize names, merge segments, join catalog, compute periods/weeks.
    row2period maps an entry's stored row index to a period number
    (xls body rows use ROW2PERIOD; pdf rows are already period numbers)."""
    if row2period is None:
        row2period = lambda r: ROW2PERIOD.get(r)  # noqa: E731

    # --- normalize course names before post-processing
    for e in entries:
        e["course"] = re.sub(r"\s+", "", "".join(e["nameParts"])).strip().rstrip("：:")
        if e["course"].endswith("见习"):
            e["course"] = e["course"][:-2]
            e["jianxi"] = True

    # --- post-process: nameless parallel options inherit the preceding named
    # entry's course; entries that never got weeks/room/time fold into the
    # previous entry as variant subtitles (same day + block only)
    cleaned = []
    for e in entries:
        if not e["nameParts"] and cleaned:
            prev = cleaned[-1]
            if prev["course"] and prev["day"] == e["day"] and prev["blk"] == e["blk"]:
                e["nameParts"] = list(prev["nameParts"])
        if (not e["nameParts"]) or (
                not e["weeks"] and not e["rooms"] and not e["time"] and not e["periodNote"]
                and cleaned and cleaned[-1]["day"] == e["day"]
                and cleaned[-1]["blk"] == e["blk"]
                and (cleaned[-1]["weeks"] or cleaned[-1]["rooms"])):
            if (cleaned and cleaned[-1]["day"] == e["day"]
                    and cleaned[-1]["blk"] == e["blk"]):
                cleaned[-1].setdefault("subtitles", []).extend(
                    e["nameParts"] or ["（未注明）"])
                cleaned[-1]["jianxi"] = cleaned[-1]["jianxi"] or e["jianxi"]
                continue
        cleaned.append(e)
    entries = cleaned

    # --- recompute names after inheritance, then merge consecutive entries of
    # the same course in the same day+block with disjoint weeks into segments
    # (e.g. 中医导引学 wk1-7 @国教院216 + wk8-12 @11103)
    for e in entries:
        e["course"] = re.sub(r"\s+", "", "".join(e["nameParts"])).strip().rstrip("：:")
        if e["course"].endswith("见习"):
            e["course"] = e["course"][:-2]
            e["jianxi"] = True
    merged = []
    for e in entries:
        if merged:
            p = merged[-1]
            if (p["course"] and p["course"] == e["course"] and p["day"] == e["day"]
                    and p["blk"] == e["blk"] and not e["jianxi"]
                    and p["weeks"] and e["weeks"]
                    and max(w[1] for w in p["weeks"]) < min(w[0] for w in e["weeks"])):
                p["weeks"].extend(e["weeks"])
                for (a, b) in e["weeks"]:
                    p["segmentRooms"][(a, b)] = e["rooms"][0] if e["rooms"] else None
                p["rows"].extend(e["rows"])
                continue
        merged.append(e)
    entries = merged

    # --- finalize each entry: type, teachers, credits, periods, weeks
    for e in entries:
        lg = match_legend(legend, e["course"])
        pc = plan_kinds.get(norm(e["course"]))
        e["kind"] = lg["kind"] if lg else (pc["kind"] if pc else ("实践" if e["jianxi"] else None))
        e["teachers"] = lg["teachers"] if lg else list(e.get("cellTeachers", []))
        e["hours"] = lg["hours"] if lg else e.get("cellHours")
        e["pickOne"] = lg["pickOne"] if lg else False
        e["credits"] = round(e["hours"] / 14.0, 1) if e["hours"] else None
        if pc and pc.get("credits"):
            e["credits"] = pc["credits"]

        # join with catalog section
        sec, part = join_catalog(catalog_by_name, e, day=e["day"])
        if sec:
            e["sectionId"] = sec["id"]
            e["code"] = sec["code"]
            if sec["credits"] is not None:
                e["credits"] = sec["credits"]
            if not e["teachers"] and sec["teacher"]:
                e["teachers"] = [t for t in re.split(r"[、,，/]", sec["teacher"]) if t.strip()]
            if part:
                if part["periods"]:
                    e["periods"] = list(part["periods"])
                if not e["weeks"] and part["weekFrom"]:
                    e["weeks"] = [(part["weekFrom"], part["weekTo"])]
                if part["parity"] and not e["parity"]:
                    e["parity"] = part["parity"]
            if (not e["rooms"]) and sec["room"] and sec["room"] not in ("见备注", "待定"):
                e["rooms"] = [sec["room"]]

        # periods still unknown -> row span; weeks unknown -> course-level default
        if not e["periods"] and e["periodNote"]:
            e["periods"] = list(range(e["periodNote"][0], e["periodNote"][1] + 1))
        if not e["periods"] and e["rows"]:
            ps = [row2period(r) for r in e["rows"]]
            ps = [p for p in ps if p]
            if ps:
                e["periods"] = list(range(min(ps), max(ps) + 1))
        if not e["weeks"] and e["course"]:
            same = [x for x in entries if x.get("course") == e["course"] and x["weeks"]]
            if same:
                e["weeks"] = same[0]["weeks"]
        if not e["weeks"]:
            e["weeks"] = [default_weeks]
        e["weekFrom"] = min(w[0] for w in e["weeks"])
        e["weekTo"] = max(w[1] for w in e["weeks"])
        if not e["periods"]:
            e["periods"] = [1]
        e["segments"] = [
            {"weekFrom": a, "weekTo": b, "room": e["segmentRooms"].get((a, b))}
            for (a, b) in e["weeks"]
        ]
        for sgm in e["segments"]:
            if sgm["room"] is None and e["rooms"]:
                sgm["room"] = e["rooms"][0]

    out = []
    for e in entries:
        out.append({
            "course": e["course"],
            "kind": e["kind"],
            "code": e.get("code"),
            "credits": e["credits"],
            "hours": e["hours"],
            "teachers": e["teachers"],
            "day": e["day"],
            "periods": e["periods"],
            "weekFrom": e["weekFrom"],
            "weekTo": e["weekTo"],
            "parity": e["parity"],
            "rooms": e["rooms"],
            "segments": e["segments"],
            "time": e["time"],
            "subtitle": "；".join(e.get("subtitles", [])) or None,
            "jianxi": e["jianxi"],
            "pickOne": e["pickOne"],
            "sectionId": e.get("sectionId"),
        })
    return out


def parse_sheet(wb, sheet_name, catalog_by_name, plan_kinds):
    sh = wb.sheet_by_name(sheet_name)
    datemode = wb.datemode
    title = cell_text(sh, 2, 0, datemode)
    legend = parse_legend(sh, datemode)
    entries = finalize_entries(build_entries_xls(sh, datemode), legend,
                               catalog_by_name, plan_kinds)
    return {"sheet": sheet_name, "title": title.strip(), "legend": legend, "entries": entries}


# ---------------------------------------------------------------- pdf input

PERIOD_CN = {"一": 1, "二": 2, "三": 3, "四": 4, "五": 5, "六": 6, "七": 7,
             "八": 8, "九": 9, "十": 10, "十一": 11, "十二": 12}


def norm_room(r):
    """canonicalise the mixed room spellings used by the S2 PDFs
    (IEC216 / GYM / TBD / 6号楼301 / bare 713) to the internal tokens."""
    r = re.sub(r"\s+", "", r or "")
    if not r:
        return r
    m = re.match(r"^IEC(\d+(?:/\d+)*)$", r, re.I)
    if m:
        return "国教院" + m.group(1)
    u = r.upper()
    if u == "GYM":
        return "体育馆"
    if u == "TBD":
        return "待定"
    if re.fullmatch(r"[A-Za-z]+", r):   # stray header text from merged cells
        return ""
    if re.match(r"^\d+号楼\d+$", r):
        return r
    if re.match(r"^\d{3}$", r):          # bare 3-digit => 标准化研究中心 (标)
        return "标" + r
    return r


def prenorm_line(line):
    """rewrite english/short room spellings in a grid line to CN tokens so the
    shared token regexes pick them up."""
    line = re.sub(r"IEC(\d+(?:/\d+)*)", r"国教院\1", line, flags=re.I)
    line = line.replace("GYM", "体育馆").replace("Gym", "体育馆")
    line = line.replace("TBD", "待定").replace("tbd", "待定")
    line = line.replace("（体育部）", "").replace("(体育部)", "")
    # '10-301' shorthand => '10号楼301'
    line = re.sub(r"(?<![\d:])(\d{1,2})\s*-\s*(\d{3})(?![\d])", r"\1号楼\2", line)
    line = re.sub(r"(?<![\d号楼院标])(\d{3})(?![\d])", r"标\1", line)
    return line


def pdf_page_geometry(page):
    """return (yhead, colx[5], period_y{1..12}, legend_y, meta_lines)"""
    words = page.get_text("words")
    yhead = None
    colx = []
    for w in words:
        if w[4] == "星期":
            yhead = w[1]
    for w in words:
        if yhead is not None and abs(w[1] - yhead) < 4 and w[4] in "一二三四五" and len(w[4]) == 1:
            colx.append(w[0])
    colx = sorted(colx)[:5]
    period_y = {}
    legend_y = None
    meta = []
    for w in words:
        if w[0] < 115 and w[4] in PERIOD_CN and w[1] > (yhead or 0):
            period_y.setdefault(PERIOD_CN[w[4]], w[1])
        if w[4] == "任课教师":
            legend_y = w[1] if legend_y is None else min(legend_y, w[1])
        if w[4][:1] in ("※", "★", "△") and w[1] > (yhead or 0):
            legend_y = w[1] if legend_y is None else min(legend_y, w[1])
        if yhead is not None and w[1] < yhead - 5:
            meta.append(w)
    return yhead, colx, period_y, legend_y, meta


def pdf_day_of(xc, colx):
    if not colx:
        return None
    bounds = [(colx[i] + colx[i + 1]) / 2 for i in range(len(colx) - 1)]
    for i, b in enumerate(bounds):
        if xc < b:
            return i
    return len(colx) - 1


def pdf_page_lines(page):
    """rebuild per-day ordered line lists + legend text + title from a grid page"""
    yhead, colx, period_y, legend_y, meta = pdf_page_geometry(page)
    words = page.get_text("words")
    pys = sorted(period_y.values())

    def period_of(y):
        return min(period_y, key=lambda p: abs(period_y[p] - y))

    # group content words into visual lines (same y band), tag (period, day)
    content = [w for w in words
               if yhead is not None and w[1] > yhead + 5
               and (legend_y is None or w[1] < legend_y - 5)
               and (w[0] + w[2]) / 2 >= 118]
    lines = {}
    for w in sorted(content, key=lambda w: (round(w[1] / 4), w[0])):
        key = round(w[1] / 4)
        lines.setdefault(key, []).append(w)
    day_lines = {d: [] for d in DAY_KEYS}
    ordered = []
    for key in sorted(lines):
        ws = lines[key]
        y = sum(w[1] for w in ws) / len(ws)
        per_day = {}
        for w in ws:
            d = pdf_day_of((w[0] + w[2]) / 2, colx)
            if d is None:
                continue
            per_day.setdefault(d, []).append(w)
        for d, dws in per_day.items():
            text = "".join(x[4] for x in sorted(dws, key=lambda w: w[0]))
            ordered.append((y, d, period_of(y), prenorm_line(text)))
    for y, day, period, text in sorted(ordered):
        day_lines[DAY_KEYS[day]].append((period, text))

    legend_words = [w for w in words if legend_y is not None and w[1] >= legend_y - 5]
    llines = {}
    for w in legend_words:
        llines.setdefault(round(w[1] / 4), []).append(w)
    legend_text = " ".join("".join(x[4] for x in sorted(llines[k], key=lambda w: w[0]))
                           for k in sorted(llines))
    mlines = {}
    for w in meta:
        mlines.setdefault(round(w[1] / 4), []).append(w)
    title = " ".join("".join(x[4] for x in sorted(mlines[k], key=lambda w: w[0]))
                     for k in sorted(mlines))
    return day_lines, legend_text, title


def join_split_lines(lines):
    """re-join cell lines that the PDF wrapped mid-token: unbalanced open
    parens ('西医外科学总论（' + '光华医院2号楼' + '5楼示教室）') or a week
    range split before 周 ('...26-27' + '周（标准化712）')."""
    out = []
    for period, text in lines:
        if out:
            pprev, tprev = out[-1]
            opens = (tprev.count("（") + tprev.count("(")) - (tprev.count("）") + tprev.count(")"))
            tail_open = bool(re.search(r"[-–—~～、,，(\d]$", tprev))
            frag_start = bool(re.match(r"^[)）周\d楼教室标]", text)) and len(text) <= 25
            if (opens > 0 and len(tprev) <= 40) or (tail_open and frag_start):
                out[-1] = (pprev, tprev + text)
                continue
        out.append((period, text))
    return out


def build_entries_pdf(day_lines):
    """assemble entries from per-day ordered (period, line) lists. The S2 grid
    puts a course name on its own line(s) followed by week/room line(s)."""
    entries = []
    for day in DAY_KEYS:
        cur = None
        last_name = False
        for period, ln in join_split_lines(day_lines[day]):
            blk = 0 if period <= 5 else (1 if period <= 9 else 2)
            tokens, leftover = extract_tokens(ln)
            structural = bool(tokens["weeks"] or tokens["rooms"] or tokens["time"]
                              or tokens.get("hours") or tokens.get("teacher"))
            name_like = looks_like_name(leftover)
            if ln == "见习" or (leftover == "见习" and not name_like):
                if cur is not None:
                    cur["jianxi"] = True
                    cur["rows"].append(period)
                else:
                    cur = new_entry(day, blk)
                    entries.append(cur)
                last_name = False
                continue
            if name_like and not structural:
                if cur is not None and last_name and not cur["weeks"] and not cur["rooms"]:
                    cur["nameParts"].append(leftover)
                    cur["rows"].append(period)
                else:
                    cur = new_entry(day, blk)
                    cur["nameParts"] = [leftover]
                    cur["rows"] = [period]
                    entries.append(cur)
                last_name = True
                continue
            if cur is None:
                continue
            if name_like and structural:
                if last_name and not cur["weeks"] and not cur["rooms"]:
                    cur["nameParts"].append(leftover)
                    cur["rows"].append(period)
                    merge_tokens(cur, tokens)
                else:
                    cur = new_entry(day, blk)
                    cur["nameParts"] = [leftover]
                    cur["rows"] = [period]
                    merge_tokens(cur, tokens)
                    entries.append(cur)
                last_name = True
                continue
            cur["rows"].append(period)
            merge_tokens(cur, tokens)
            if leftover:
                if cur["weeks"] or cur["rooms"] or cur["time"]:
                    cur.setdefault("subtitles", []).append(leftover)
                else:
                    cur["nameParts"].append(leftover)
            last_name = False
    return entries


def pdf_group_meta(title):
    """'26级中医专业国际学生（1）班 ...' / '26级中医学（针灸）专业（英语授课...）'
    / '26级中医预科班（秋季班）' -> meta"""
    m = re.search(r"(\d{2})级", title)
    intake = 2000 + int(m.group(1)) if m else None
    english = "英语授课" in title
    prep = "预科" in title
    if prep:
        prog_key, label, label_en = "预科", "预科", "Preparatory"
    elif "针灸" in title or "针推" in title:
        prog_key, label, label_en = "针推", "针推", "Acupuncture & Tuina"
    else:
        prog_key, label, label_en = "中医", "中医", "TCM"
    g = re.search(r"（(\d+)）班", title)
    group = g.group(1) if g else None
    if english:
        group = "EN"
        label_en += " (English)"
    if prep:
        term = "秋" if "秋季" in title else ("春" if "春季" in title else None)
        group = term
        gid = f"{intake % 100:02d}预科" + (f"-{term}" if term else "")
    else:
        gid = f"{intake % 100:02d}{prog_key}-{group or 1}"
    return {"id": gid, "intake": intake, "program": prog_key,
            "programLabel": label, "programEn": label_en, "group": group,
            "title": title.strip(), "english": english}


def parse_pdf_sheet(doc, pi, catalog_by_name, plan_kinds, default_weeks=(1, 14)):
    page = doc[pi]
    day_lines, legend_text, title = pdf_page_lines(page)
    legend = parse_legend_text(legend_text)
    entries = finalize_entries(build_entries_pdf(day_lines), legend,
                               catalog_by_name, plan_kinds, row2period=lambda r: r,
                               default_weeks=default_weeks)
    if legend and not any(v["kind"] for v in legend.values()):
        # marker-less legend (prep classes): the whole curriculum is core
        for e in entries:
            if not e["kind"]:
                e["kind"] = "必修"
    meta = pdf_group_meta(title)
    return {**meta, "legend": legend, "entries": entries}


def load_catalog_pdf():
    import fitz
    doc = fitz.open(str(CATALOG_PDF))
    sections = []
    for page in doc:
        for t in page.find_tables().tables:
            rows = t.extract()
            if not rows or not rows[0] or "课程名称" not in "".join(rows[0]):
                continue
            idx = {name: i for i, name in enumerate(rows[0]) if name}
            for r in rows[1:]:
                def g(name):
                    i = idx.get(name)
                    return (r[i] or "").replace("\n", "").strip() if i is not None and i < len(r) else ""
                name = g("课程名称")
                if not name:
                    continue
                sched = g("上课时间")
                room = norm_room(g("教室号"))
                try:
                    credits = float(g("学分"))
                except ValueError:
                    credits = None
                try:
                    cap = int(float(g("容量")))
                except ValueError:
                    cap = None
                remark = g("备注")
                sections.append({
                    "id": int(float(g("序号") or 0)),
                    "code": g("课程编码"),
                    "name": name,
                    "credits": credits,
                    "scheduleRaw": sched,
                    "parts": parse_catalog_schedule(sched),
                    "teacher": g("教师名"),
                    "room": room,
                    "roomNote": "",
                    "remark": remark,
                    "capacity": cap,
                    "track": classify_track(name, remark),
                })
    doc.close()
    return sections


def new_entry(day, blk=0):
    return {
        "day": day, "blk": blk, "nameParts": [], "weeks": [], "parity": None, "periods": [],
        "periodNote": None, "time": None, "rooms": [], "rows": [], "jianxi": False,
        "subtitles": [], "segmentRooms": {},
    }


def merge_tokens(e, t):
    for (a, b) in t["weeks"]:
        if 1 <= a <= b <= 60:
            e["weeks"].append((a, b))
    if t["parity"] and not e["parity"]:
        e["parity"] = t["parity"]
    if t["periods"] and not e["periodNote"]:
        e["periodNote"] = t["periods"]
    if t["time"] and not e["time"]:
        e["time"] = t["time"]
    for r in t["rooms"]:
        if r not in e["rooms"]:
            e["rooms"].append(r)
    if t.get("hours") and not e.get("cellHours"):
        e["cellHours"] = t["hours"]
    if t.get("teacher") and t["teacher"] not in e.setdefault("cellTeachers", []):
        e["cellTeachers"].append(t["teacher"])


def match_legend(legend, course):
    n = norm(course)
    if not n:
        return None
    if n in legend:
        return legend[n]
    # tolerate trailing-character variants, e.g. 微生物与免疫学 vs 微生物与免疫,
    # or a dropped 喉 as in 中医耳鼻科学 vs 中医耳鼻喉科学
    for name, v in legend.items():
        if n.startswith(name) or name.startswith(n):
            return v
        if n.replace("喉", "") == name.replace("喉", ""):
            return v
    for name, v in legend.items():
        if len(n) >= 3 and len(name) >= 3 and (n in name or name in n):
            return v
    return None


def build_plan_kind_map(plans):
    """course name -> {kind, credits}, from all curated plans (fallback for
    courses that the sheet legend / catalog do not cover)"""
    m = {}
    for cohort in plans.values():
        # cohort is either a flat plan ({... "years": [...]}) or a per-program
        # map ({"中医": {...}, "针推": {...}})
        plans_iter = [cohort] if "years" in cohort else list(cohort.values())
        for y in plans_iter:
            for yr in y.get("years", []):
                for sem in yr.get("semesters", []):
                    for c in sem.get("courses", []):
                        m.setdefault(norm(c["name"]), {"kind": c["kind"], "credits": c.get("credits")})
    return m


def join_catalog(catalog_by_name, e, day):
    """find the catalog section + schedule part matching this grid entry"""
    n = norm(e["course"])
    if not n or e["jianxi"]:
        return None, None
    cands = []
    for name, secs in catalog_by_name.items():
        if name == n or (len(n) >= 3 and (n.startswith(name) or name.startswith(n))):
            cands.extend(secs)
    if not cands:
        return None, None
    if e["teachers"]:
        tset = set(e["teachers"])
        pref = [s for s in cands if tset & set(re.split(r"[、,，/]", s["teacher"]))]
        if pref:
            cands = pref
    # single candidate: use only if its schedule covers this weekday
    if len(cands) == 1:
        parts = [p for p in cands[0]["parts"] if p["day"] == day]
        return (cands[0], parts[0]) if parts else (None, None)
    # multiple: pick one whose schedule matches the entry's weeks/periods best
    best, best_part, best_score = None, None, -1
    for s in cands:
        for p in s["parts"]:
            if p["day"] != day:
                continue
            score = 0
            if e["weeks"] and p["weekFrom"] is not None:
                if (p["weekFrom"], p["weekTo"]) in [(a, b) for a, b in e["weeks"]]:
                    score += 2
                elif e["weeks"] and p["weekFrom"] == min(w[0] for w in e["weeks"]):
                    score += 1
            if p["parity"] and p["parity"] == e["parity"]:
                score += 1
            if e["periodNote"] and p["periods"]:
                if (p["periods"][0], p["periods"][-1]) == e["periodNote"]:
                    score += 2
            if score > best_score:
                best, best_part, best_score = s, p, score
    if best is None:
        return None, None
    parts = [p for p in best["parts"] if p["day"] == day]
    return best, (parts[0] if parts else None)


# ---------------------------------------------------------------- assembly

PROGRAMS = {"中医": ("中医", "TCM"), "针推": ("针推", "Acupuncture & Tuina"),
            "预科": ("中医预科", "Preparatory")}


def group_meta(sheet_name, title):
    m = re.match(r"(\d{2})(中医|针推|中医预科)?-?(\d+)?$", sheet_name)
    year = 2000 + int(m.group(1))
    prog = m.group(2) or "中医"
    grp = m.group(3)
    if "预科" in prog:
        prog_key, label, label_en = "预科", "中医预科班", "TCM Preparatory"
        grp = None
    else:
        cn, en = PROGRAMS[prog]
        prog_key = prog
        label, label_en = cn, en
    return {
        "id": sheet_name,
        "intake": year,
        "program": prog_key,
        "programLabel": label,
        "programEn": label_en,
        "group": grp,
        "title": title,
    }


# ---------------------------------------------------------------- jwiec HTML
# The 教务处 (jwiec) course-selection exports are SingleFile-saved rendered DOM:
# every course is a <div class=cS_item> whose <li class=c_*> children hold the
# fields.  These pages are the AUTHORITATIVE source (the 排课表 xls/pdf can lag or
# contain errors), so they correct the catalog and drive the "My Timetable" view.

JW_DAYMAP = {"一": "mon", "二": "tue", "三": "wed", "四": "thu", "五": "fri",
             "六": "sat", "日": "sun", "天": "sun"}
_JW_PER = r"(?:1[0-2]|[1-9])"                          # a period number is 1..12
_JW_WEEK = re.compile(r"(\d{1,2})\s*-\s*(\d{1,2})")     # '-' occurs only in week ranges
_JW_DAYGRP = re.compile(r"周([一二三四五六日天])\s*(" + _JW_PER +
                        r"(?:\s*\.\s*" + _JW_PER + r")*)\s*(?:[（(]\s*([单双])\s*[)）])?")
_JW_ROOM = re.compile(r"[（(]\s*教室\s*([^)）]+?)\s*[)）]")


def _jw_clean(x):
    x = re.sub(r"<[^>]+>", " ", x or "")
    return re.sub(r"\s+", " ", x.replace("&nbsp;", " ")).strip()


def jwiec_parse_time(t):
    """'16-29周一6.7.8周三3.4.520-28周二6.7.8(双) (教室 IEC208)' ->
    ([{weekFrom,weekTo,day,periods,parity}], room).  A week range governs every
    day-group after it until the next range; periods are 1-12 so '3.4.5'+'20-28'
    splits correctly."""
    t = t or ""
    mr = _JW_ROOM.search(t)
    room = mr.group(1).strip() if mr else None
    weeks = [(m.start(), int(m.group(1)), int(m.group(2))) for m in _JW_WEEK.finditer(t)]
    parts = []
    for m in _JW_DAYGRP.finditer(t):
        wf = wt = None
        for (wp, a, b) in weeks:
            if wp < m.start():
                wf, wt = a, b
        day = JW_DAYMAP.get(m.group(1))
        if not day:
            continue
        periods = [int(x) for x in re.findall(r"\d{1,2}", m.group(2)) if 1 <= int(x) <= 12]
        parts.append({"weekFrom": wf, "weekTo": wt, "day": day,
                      "periods": periods, "parity": m.group(3)})
    return parts, room


def jwiec_latest(kind):
    """most recent input/jwiec/*_jwiec_<kind>.html by filename date prefix."""
    if not JWIEC_DIR.exists():
        return None
    cands = sorted(JWIEC_DIR.glob("*_jwiec_%s.html" % kind))
    return cands[-1] if cands else None


def jwiec_rust_dump(stem):
    """Definitive record: the Rust shutcm-ingest markdown/JSON dumps under
    data/jwiec/ (from `shutcm-ingest jwiec` or `dump`). Used when present and
    at least as new as the HTML snapshot; otherwise fall back to HTML parsing.
    Returns records in the same shape as parse_jwiec_html."""
    jp = DATA / "jwiec" / ("available.json" if stem == "available" else "selected.json")
    if not jp.exists():
        return None
    kind = "courses_available" if stem == "available" else "selected_courses"
    hp = jwiec_latest(kind)
    if hp and hp.stat().st_mtime > jp.stat().st_mtime:
        return None
    out = []
    for c in json.loads(jp.read_text(encoding="utf-8")):
        raw_room = c.get("room") or ""
        room = norm_room(raw_room) if raw_room else ""
        if not room and raw_room:
            room = "待定"
        sub = None
        if c.get("capacity") is not None and c.get("enrolled") is not None:
            sub = "%s/%s" % (c["capacity"], c["enrolled"])
        out.append({"num": c.get("num"), "name": c["name"], "code": c.get("code"),
                    "cat": c.get("cat"), "credit": c.get("credit"),
                    "teacher": c.get("teacher"), "time": c.get("timeRaw") or "",
                    "room": room, "parts": c.get("segs") or [],
                    "remark": c.get("remark"), "exam": c.get("examTime"),
                    "selectCount": c.get("selectCount"),
                    "college": c.get("remark"), "subscribe": sub})
    return out


def parse_jwiec_html(path, namec, teacherc, timec, extrac=None):
    s = Path(path).read_text(encoding="utf-8", errors="replace")
    out = []
    for blk in re.split(r'<div\s+class="?cS_item', s)[1:]:
        blk = blk.split("</ul>")[0]

        def fld(cls):
            m = re.search(r'<li\s+class=?' + cls + r'[^>]*>(.*?)</li>', blk, re.S)
            return _jw_clean(m.group(1)) if m else None

        nm = fld(namec)
        if not nm:
            continue
        m2 = re.match(r"\s*(.*?)\s*[（(]([^)）]*)[)）]\s*$", nm)
        name, code = (m2.group(1), m2.group(2)) if m2 else (nm, None)
        t2 = fld(timec) or ""
        parts, raw_room = jwiec_parse_time(t2)
        room = norm_room(raw_room) if raw_room else ""
        if not room and raw_room:            # 'Remark' placeholder -> varies, see 备注
            room = "待定"
        rec = {"num": fld("c_num"), "name": name, "code": code, "cat": fld("c_cat"),
               "credit": fld("c_credit"), "teacher": fld(teacherc), "time": t2,
               "room": room, "parts": parts}
        for k, cls in (extrac or {}).items():
            rec[k] = fld(cls)
        out.append(rec)
    return out


def jwiec_kind(cat):
    cat = cat or ""
    if "必修" in cat:
        return "必修"
    if "实践" in cat or "见习" in cat:
        return "实践"
    return "选修"        # 选修课 / 任意选修课


def apply_jwiec(catalog):
    """Correct `catalog` in place from the jwiec available-courses page and build
    the personal My-Timetable list from the selected-courses page.
    Returns (my_courses, my_meta)."""
    my_courses, my_meta = [], None
    sel_path = jwiec_latest("selected_courses")
    sel_recs = jwiec_rust_dump("selected")
    if sel_recs is None and sel_path:
        sel_recs = parse_jwiec_html(sel_path, "c_name4", "c_teacher3", "c_time2",
                                    extrac={"remark": "c_remark", "exam": "c_examTime",
                                            "selectCount": "c_selectCount"})
    if sel_recs:
        for c in sel_recs:
            try:
                credits = float(c["credit"]) if c["credit"] else None
            except ValueError:
                credits = None
            my_courses.append({
                "num": c["num"], "course": c["name"], "code": c["code"],
                "kind": jwiec_kind(c["cat"]), "cat": c["cat"], "credits": credits,
                "teachers": [x for x in re.split(r"[、,，/]", c["teacher"] or "") if x.strip()],
                "room": c["room"], "remark": c.get("remark"), "examTime": c.get("exam"),
                "selectCount": c.get("selectCount"),
                "segments": [{"day": p["day"], "periods": p["periods"],
                              "weekFrom": p["weekFrom"], "weekTo": p["weekTo"],
                              "parity": p["parity"], "room": c["room"]} for p in c["parts"]],
            })
        sv = sel_path.name[:8] if sel_path else datetime.fromtimestamp(
            (DATA / "jwiec" / "selected.json").stat().st_mtime).strftime("%Y%m%d")
        my_meta = {"source": "jwiec 已选课程",
                   "count": len(my_courses),
                   "totalCredits": round(sum(x["credits"] or 0 for x in my_courses), 1),
                   "intake": 2024, "program": "中医",
                   "savedAt": f"{sv[:4]}-{sv[4:6]}-{sv[6:8]}" if sv.isdigit() else None}

    corrected = 0
    avail_path = jwiec_latest("courses_available")
    avail_recs = jwiec_rust_dump("available")
    if avail_recs is None and avail_path:
        avail_recs = parse_jwiec_html(avail_path, "c_name", "c_teacher", "c_time",
                                      extrac={"college": "c_college", "subscribe": "c_subscribe"})
    if avail_recs:
        jw_by_code = {}
        for a in avail_recs:
            if a["code"]:
                jw_by_code.setdefault(a["code"], []).append(a)
        for sec in catalog:
            cands = jw_by_code.get(sec.get("code"))
            if not cands:
                continue
            pick = cands[0] if len(cands) == 1 else None
            if pick is None:                 # a code with several 教学班: match by teacher
                st = (sec.get("teacher") or "").strip()
                for a in cands:
                    at = (a.get("teacher") or "").strip()
                    if st and at and (st in at or at in st):
                        pick = a
                        break
            if not pick:
                continue
            try:
                if pick.get("credit"):
                    sec["credits"] = float(pick["credit"])
            except ValueError:
                pass
            if pick.get("room") and pick["room"] != "待定":   # only concrete rooms override
                sec["room"] = pick["room"]
            if pick.get("teacher"):
                sec["teacher"] = pick["teacher"]
            if pick.get("college"):
                sec["remark"] = pick["college"]
            mm = re.match(r"\s*(\d+)\s*/\s*(\d+)", pick.get("subscribe") or "")
            if mm:
                sec["capacity"] = int(mm.group(1))
                sec["enrolled"] = int(mm.group(2))
            sec["jwiec"] = True
            corrected += 1
    print(f"[jwiec] myCourses={len(my_courses)} catalogCorrected={corrected}")
    return my_courses, my_meta


def main():
    calendar = json.loads((DATA / "calendar.json").read_text(encoding="utf-8"))
    plans = json.loads((DATA / "plans.json").read_text(encoding="utf-8"))
    semester = json.loads((DATA / "semester.json").read_text(encoding="utf-8"))
    cal_sem = next((s for s in calendar["semesters"] if s["id"] == semester["active"]), None)
    week_offset = (cal_sem or {}).get("weekOffset", 0)
    teaching_weeks = semester.get("teachingWeeks") or (cal_sem or {}).get("teachingWeeks", 14)
    global LAST_TEACH_WEEK
    LAST_TEACH_WEEK = week_offset + teaching_weeks
    default_weeks = (week_offset + 1, LAST_TEACH_WEEK)
    catalog = load_catalog_pdf()
    my_courses, my_meta = apply_jwiec(catalog)   # authoritative jwiec overlay + My Timetable
    catalog_by_name = {}
    for s in catalog:
        catalog_by_name.setdefault(norm(s["name"]), []).append(s)

    doc = fitz.open(str(TIMETABLE_PDF))
    plan_kinds = build_plan_kind_map(plans)
    groups = []
    for pi in range(doc.page_count):
        page = doc[pi]
        yhead, colx, period_y, legend_y, _ = pdf_page_geometry(page)
        if yhead is None or not colx or not period_y or legend_y is None:
            continue  # not a weekly-grid page
        g = parse_pdf_sheet(doc, pi, catalog_by_name, plan_kinds, default_weeks)
        groups.append(g)
        kinds = {}
        for e in g["entries"]:
            kinds[e["kind"] or "?"] = kinds.get(e["kind"] or "?", 0) + 1
        no_kind = [e["course"] for e in g["entries"] if not e["kind"]]
        no_room = [e["course"] for e in g["entries"] if not e["rooms"] and not e["jianxi"]]
        print(f"[{g['id']}] entries={len(g['entries'])} kinds={kicks_str(kinds)} "
              f"noKind={no_kind} noRoom={no_room}")
    doc.close()

    # per-group elective catalogue info (used by planner) and cohort section ids
    for g in groups:
        ids = sorted({e["sectionId"] for e in g["entries"] if e.get("sectionId")})
        names = {norm(e["course"]) for e in g["entries"]}
        for n, secs in catalog_by_name.items():
            if n in names:
                ids.extend(s["id"] for s in secs)
        g["cohortSectionIds"] = sorted(set(ids))

    data = {
        "generatedAt": datetime.now().strftime("%Y-%m-%d %H:%M"),
        "semester": semester,
        "periodTimes": calendar["periodTimes"],
        "calendar": calendar,
        "plans": plans,
        "myCourses": my_courses,
        "myMeta": my_meta,
        "groups": groups,
        "catalog": catalog,
    }

    PUBLIC.mkdir(exist_ok=True)
    (PUBLIC / "data.json").write_text(
        json.dumps(data, ensure_ascii=False, indent=1), encoding="utf-8")
    js = "window.DATA = " + json.dumps(data, ensure_ascii=False) + ";\n"
    (PUBLIC / "data.js").write_text(js, encoding="utf-8")
    print(f"\nwrote public/data.js ({(PUBLIC / 'data.js').stat().st_size // 1024} KB) "
          f"and public/data.json; groups={len(groups)} catalog={len(catalog)}")


def kicks_str(kinds):
    return "/".join(f"{k}:{v}" for k, v in sorted(kinds.items()))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
