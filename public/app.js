/* SHUTCM international-student timetable — static front-end (no dependencies) */
"use strict";

const DATA = window.DATA;

/* ------------------------------------------------ i18n */
const I18N = {
  zh: {
    siteTitle: "国际学生课程表",
    weekBadge: (w, range) => `第${w}周 · ${range}`,
    examBadge: "考试周",
    breakBadge: "寒假",
    holidayBadge: "假期",
    intakeTab: (y) => `${y} 级`,
    intakeSub: (n) => `第${n}学年`,
    viewMine: "我的课表", viewWeek: "周课表", viewPlan: "选课规划", viewCourses: "课程总目录", viewRoadmap: "培养计划",
    myttUpload: "上传已选课程 JSON",
    myttUploadHint: "上传从教务系统（jwiec）导出的已选课程 JSON 文件。数据仅保存在本机浏览器（localStorage），不会发送到任何服务器；查看时需输入学号验证。",
    myttNoData: "尚无个人课表数据",
    myttLocked: "个人课表已锁定",
    myttUnlock: "输入学号解锁",
    myttPromptSet: "首次上传：请设置你的学号（用作查看密码，例如 2024511556）",
    myttPromptUnlock: "请输入学号以查看我的课表",
    myttWrongId: "学号不正确 — 未显示任何个人数据",
    myttInvalid: "文件无效：应为已选课程 JSON 数组，且每项需包含 name 与 segs 字段",
    myttParseError: "无法解析该 JSON 文件",
    myttSaveError: "无法在本机保存数据（localStorage 不可用）",
    myttNoCrypto: "当前环境不支持 Web Crypto（需通过 localhost 或 https 访问）",
    myttClear: "清除我的数据",
    myttClearConfirm: "确定删除本机保存的课表数据与学号验证信息吗？此操作不可恢复。",
    myttReplace: "重新上传",
    myttWeek: "教学周",
    myttWeekOpt: (w) => `第${w}周`,
    myttGridView: "周课表",
    myttListView: "列表",
    myttNote: (n, cr, w) => `我的课表 · 共${n}门 / ${fmtCredits(cr)}学分 · 第${w}周`,
    myttGridHint: "仅显示所选教学周内上课的课程段（含单/双周过滤）",
    myttListHint: "列表显示全部课程与原始字段，不受教学周筛选影响",
    thisWeekOnly: "只看本周上课课程",
    print: "打印 / Print",
    planTitleMandatory: "必修课（固定）",
    planTitleElective: "选修课（点击勾选/取消）",
    planTitlePickOne: "任选一项（单选）",
    planTitlePractice: "实践 / 见习（固定）",
    planHintElective: "按指导性计划，本学期建议修读",
    planHintPickOne: "选择其中一项，其余将隐藏",
    planHintPractice: "随班安排，无需选择",
    planNonGrid: "本学期其他开设课程（不在周课表内）",
    creditsUnit: "学分",
    creditNow: "已选选修",
    creditTarget: "本学期建议目标",
    creditNoTarget: "选修学分要求以本专业指导性计划为准",
    pickSports: "体育俱乐部未选择",
    goWeek: "查看我的周课表",
    share: "复制分享链接",
    copied: "已复制",
    reset: "恢复推荐课表",
    scopeCohort: "本年级相关课程",
    scopeAll: "全部项目",
    trackChinese: "中文授课", trackEnglish: "English", trackThai: "泰国班", trackImu: "IMU", trackLang: "汉语言",
    searchPh: "搜索课程 / 教师 / 教室…",
    thCode: "课程编号", thName: "课程名称", thCredits: "学分", thTime: "上课时间", thTeacher: "教师", thRoom: "教室", thNote: "备注", thExam: "考试时间",
    roadmapPending: "该年级 / 专业的指导性教学计划（PDF）暂未提供，周课表与选课规划功能已可用。计划文本提供后将在此展示五年课程路线图。",
    roadmapCurrent: "本学期",
    mKind: "类型", mCode: "课程编号", mCredits: "学分", mHours: "学时", mTeacher: "任课教师",
    mWhen: "时间", mWeeks: "周次", mRoom: "教室", mSection: "选课序号", mNote: "备注",
    jianxiName: "（临床见习）",
    mandatory: "必修", elective: "选修", practice: "实践",
    oddWeeks: "单周", evenWeeks: "双周",
    noCourses: "没有符合条件的课程",
    legendMandatory: "必修", legendElective: "选修", legendPractice: "实践 / 见习", legendPickOne: "任选一项",
    legendDim: "淡色 = 本周无课",
    footerLegend: "图例：※ 必修课　★ 选修课　△ 实践课　·　节次时间与学期周次依据校历",
    footerSource: "数据来源：2026-2027-1国际学生推荐课程表（20260912）、国际学生教室安排（选课目录）、2024年中医学专业指导性教学计划、2026–2027学年校历；我的课表来自教务处（jwiec）已选课程。",
    weekRangeLabel: (a, b) => `第${a}–${b}周`,
    everyWeek: "每周",
    creditsOf: (c) => `${fmtCredits(c)} 学分`,
    perWeek: (n) => `${n}节/周`,
    langSwitchTo: "EN",
    selectDay: "选择星期",
    periodRange: (a, b) => `${a}–${b}节`,
    periodList: (l) => `${l}节`,
    actualSlot: "实际时段",
    roomRule: "普通教室按“楼号+房间号”连写：10号楼105 → 10105、8206 → 8206",
  },
  en: {
    siteTitle: "International Student Timetable",
    weekBadge: (w, range) => `Week ${w} · ${range}`,
    examBadge: "Exam period",
    breakBadge: "Winter break",
    holidayBadge: "Holiday",
    intakeTab: (y) => `Intake ${y}`,
    intakeSub: (n) => `Year ${n}`,
    viewMine: "My Timetable", viewWeek: "Weekly", viewPlan: "Plan electives", viewCourses: "All courses", viewRoadmap: "Degree roadmap",
    myttUpload: "Upload selected-courses JSON",
    myttUploadHint: "Upload the selected-courses JSON exported from the jwiec system. Data stays in this browser only (localStorage) and is never sent to any server; viewing it requires your School ID.",
    myttNoData: "No personal timetable data yet",
    myttLocked: "Personal timetable locked",
    myttUnlock: "Enter School ID to unlock",
    myttPromptSet: "First upload: set your School ID (used as the viewing password, e.g. 2024511556)",
    myttPromptUnlock: "Enter your School ID to view My Timetable",
    myttWrongId: "Wrong School ID — no personal data shown",
    myttInvalid: "Invalid file: expected a selected-courses JSON array where each item has name and segs",
    myttParseError: "Could not parse the JSON file",
    myttSaveError: "Could not save data in this browser (localStorage unavailable)",
    myttNoCrypto: "Web Crypto is unavailable in this context (serve over localhost or https)",
    myttClear: "Clear my data",
    myttClearConfirm: "Delete the timetable data and School-ID verification stored in this browser? This cannot be undone.",
    myttReplace: "Re-upload",
    myttWeek: "Week",
    myttWeekOpt: (w) => `Week ${w}`,
    myttGridView: "Weekly grid",
    myttListView: "List",
    myttNote: (n, cr, w) => `My Timetable · ${n} courses / ${fmtCredits(cr)} cr. · week ${w}`,
    myttGridHint: "Only segments running in the selected week are shown (odd/even weeks filtered)",
    myttListHint: "The list shows every course with its raw fields, unfiltered by week",
    thisWeekOnly: "Only courses running this week",
    print: "Print",
    planTitleMandatory: "Mandatory courses (fixed)",
    planTitleElective: "Electives (click to toggle)",
    planTitlePickOne: "Pick exactly one",
    planTitlePractice: "Practice / clinical attachment (fixed)",
    planHintElective: "Suggested elective load this semester",
    planHintPickOne: "Pick one option — the others will be hidden",
    planHintPractice: "Arranged with the class — no choice needed",
    planNonGrid: "Also offered this semester (outside the weekly grid)",
    creditsUnit: "credits",
    creditNow: "Elective credits selected",
    creditTarget: "Suggested target this semester",
    creditNoTarget: "Elective credit requirements follow your program plan",
    pickSports: "No sports club chosen yet",
    goWeek: "Show my weekly timetable",
    share: "Copy share link",
    copied: "Copied!",
    reset: "Reset to recommended",
    scopeCohort: "My intake's courses",
    scopeAll: "All programs",
    trackChinese: "Chinese-taught", trackEnglish: "English", trackThai: "Thai program", trackImu: "IMU", trackLang: "Chinese language",
    searchPh: "Search course / teacher / room…",
    thCode: "Code", thName: "Course", thCredits: "Cr.", thTime: "Schedule", thTeacher: "Teacher", thRoom: "Room", thNote: "Notes", thExam: "Exam time",
    roadmapPending: "The guided teaching plan (PDF) for this intake / program is not available yet — the weekly timetable and elective planner already work. The 5-year roadmap will appear here once the plan is provided.",
    roadmapCurrent: "Current",
    mKind: "Type", mCode: "Course code", mCredits: "Credits", mHours: "Hours", mTeacher: "Teachers",
    mWhen: "When", mWeeks: "Weeks", mRoom: "Room", mSection: "Selection no.", mNote: "Notes",
    jianxiName: " (clinical attachment)",
    mandatory: "Mandatory", elective: "Elective", practice: "Practice",
    oddWeeks: "odd wks", evenWeeks: "even wks",
    noCourses: "No matching courses",
    legendMandatory: "Mandatory", legendElective: "Elective", legendPractice: "Practice / attachment", legendPickOne: "Pick one",
    legendDim: "Dimmed = not running this week",
    footerLegend: "Legend: ※ mandatory · ★ elective · △ practice — period times and week numbers follow the academic calendar",
    footerSource: "Sources: recommended timetable 2026-2027-1 (20260912), course-selection catalogue, 2024 TCM guided teaching plan, 2026–2027 academic calendar; My Timetable from the jwiec selected-courses export.",
    weekRangeLabel: (a, b) => `wks ${a}–${b}`,
    everyWeek: "weekly",
    creditsOf: (c) => `${fmtCredits(c)} cr.`,
    perWeek: (n) => `${n} pd/wk`,
    langSwitchTo: "中",
    selectDay: "Pick a day",
    periodRange: (a, b) => `periods ${a}–${b}`,
    periodList: (l) => `periods ${l}`,
    actualSlot: "actual time",
    roomRule: "Standard rooms are shown as building+room digits: 10号楼105 → 10105, 8206 → 8206",
  },
};
let LANG = localStorage.getItem("shutcm.lang") || "zh";
const t = (k, ...a) => {
  const f = I18N[LANG][k] !== undefined ? I18N[LANG][k] : I18N.zh[k];
  if (f === undefined) console.warn("[i18n] missing key: " + k);   // coverage guard
  return typeof f === "function" ? f(...a) : f;
};
/* Punctuation that must not leak across languages. */
const P = (zh, en) => (LANG === "zh" ? zh : en);
/* English pluralises the credit unit; Chinese does not. */
const creditsUnitOf = (n) => (LANG === "zh" ? "学分" : (Math.abs(Number(n) - 1) < 1e-9 ? "credit" : "credits"));

const DAYS = ["mon", "tue", "wed", "thu", "fri"];
const DAY_ZH = { mon: "一", tue: "二", wed: "三", thu: "四", fri: "五" };
const DAY_EN = { mon: "Mon", tue: "Tue", wed: "Wed", thu: "Thu", fri: "Fri" };
const DAY_LABEL = (d) => (LANG === "zh" ? "周" + DAY_ZH[d] : DAY_EN[d]);

/* ------------------------------------------------ rooms
   `short` is what a card shows: it always keeps the source wording (a Chinese venue name
   is never translated — only Latin room codes are expanded). `building` is our own
   explanation and IS translated. */
function decodeRoom(room) {
  if (!room) return null;
  const r = room.replace(/\s+/g, "");
  let m;
  if ((m = r.match(/^国教院(\d+(?:\/\d+)*)$/)))
    return { short: "IEC " + m[1], building: LANG === "zh" ? "国际教育学院教学楼" : "International Education College building (国教院)" };
  if ((m = r.match(/^标(\d+(?:\/\d+)*)$/)))
    return { short: "SRC " + m[1], building: LANG === "zh" ? "标准化研究中心大楼" : "Standardization Research Center building (标)" };
  if (r === "体育馆") return { short: "体育馆", building: LANG === "zh" ? "体育馆" : "Gymnasium" };
  if (r === "博物馆") return { short: "博物馆", building: LANG === "zh" ? "上海中医药博物馆" : "SHUTCM Museum (博物馆)" };
  if (r.startsWith("全球合作伙伴"))
    return { short: r, building: LANG === "zh" ? "全球合作伙伴中心报告厅" : "Global Partners Center lecture hall" };
  if (r === "待定") return { short: "待定", building: LANG === "zh" ? "教室待定" : "Room to be announced" };
  if (r === "标准化")
    return { short: "标准化", building: LANG === "zh" ? "标准化临床技能教室" : "Standardized clinical skills center" };
  if ((m = r.match(/^(\d+)号楼(\d+)$/)))
    return { short: `${m[1]}${m[2]}`, building: LANG === "zh" ? `${m[1]}号楼 ${m[2]}教室` : `Building ${m[1]}, room ${m[2]}` };
  if ((m = r.match(/^解剖楼(\d+)$/)))
    return { short: `解剖楼${m[1]}`, building: LANG === "zh" ? "解剖楼" : "Anatomy building" };
  if ((m = r.match(/^([\u4e00-\u9fa5]{2,4}医院)(.*)$/)))
    return { short: r, building: LANG === "zh" ? "附属医院临床教室" : "Teaching hospital clinic room" };
  /* plain digit rooms are already “building+room”: 8206 = 8号楼206, 11203 = 11号楼203 */
  if ((m = r.match(/^(\d)(\d{3})$/)))
    return { short: r, building: LANG === "zh" ? `${m[1]}号楼 ${m[2]}教室` : `Building ${m[1]}, room ${m[2]}` };
  if ((m = r.match(/^(\d{2})(\d{3})$/)))
    return { short: r, building: LANG === "zh" ? `${m[1]}号楼 ${m[2]}教室` : `Building ${m[1]}, room ${m[2]}` };
  return { short: r, building: null };
}
function roomShort(room) {
  const d = decodeRoom(room);
  return d ? d.short : "";
}

/* ------------------------------------------------ calendar helpers */
const CAL = DATA.calendar;
const SEM = CAL.semesters.find((s) => s.id === (DATA.semester && DATA.semester.active)) || CAL.semesters[0];
const PERIOD_TIMES = CAL.periodTimes;

function parseDate(s) { const [y, m, d] = s.split("-").map(Number); return new Date(y, m - 1, d); }
function fmtDay(d) {
  const monthsEn = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
  return LANG === "zh" ? `${d.getMonth() + 1}月${d.getDate()}日` : `${monthsEn[d.getMonth()]} ${d.getDate()}`;
}
function weekInfo(dateLike) {
  const now = dateLike || new Date();
  const first = parseDate(SEM.firstWeekMonday);
  const offset = SEM.weekOffset || 0;   // continuous academic-year week numbering
  const breaks = (SEM.breaks || []).map((b) => ({ start: parseDate(b.start), end: parseDate(b.end) }));
  const inBreak = (d) => breaks.some((b) => d >= b.start && d < b.end.getTime() + 86400000);
  const days = Math.floor((now - first) / 86400000);
  const linWeek = Math.floor(days / 7) + 1;   // 1-based, ignoring breaks
  // teaching weeks keep continuous year numbers but skip break weeks
  let week = linWeek + offset;
  for (let i = 0; i < linWeek; i++) {
    if (inBreak(new Date(first.getTime() + i * 7 * 86400000))) week--;
  }
  let phase = "teaching";
  if (days < 0) { phase = "before"; week = 0; }
  else if (inBreak(now)) phase = "break";
  else if (week > offset + SEM.teachingWeeks && week <= offset + SEM.weeks) phase = "exam";
  else if (week > offset + SEM.weeks) phase = "after";
  const monday = new Date(first.getTime() + (linWeek - 1) * 7 * 86400000);
  const sunday = new Date(monday.getTime() + 6 * 86400000);
  return { week, phase, monday, sunday, parity: week % 2 === 1 ? "单" : "双" };
}

/* ------------------------------------------------ state */
const groups = DATA.groups;
const intakeYears = [...new Set(groups.map((g) => g.intake))].sort((a, b) => b - a);
const YEAR_ORDER = [2024, 2023, 2025, 2026].filter((y) => intakeYears.includes(y))
  .concat(intakeYears.filter((y) => ![2024, 2023, 2025, 2026].includes(y)));

const state = {
  year: 2024,
  groupId: "24中医-1",
  view: "mine",
  day: null,               // mobile day focus
  thisWeekOnly: false,
  courseScope: "cohort",
  courseQuery: "",
  selections: {},          // groupId -> { entryKey: bool }
};
try {
  Object.assign(state.selections, JSON.parse(localStorage.getItem("shutcm.sel.v1") || "{}"));
} catch (e) { /* ignore */ }

function saveSel() {
  try { localStorage.setItem("shutcm.sel.v1", JSON.stringify(state.selections)); } catch (e) { /* ignore */ }
}
function groupById(id) { return groups.find((g) => g.id === id) || groups[0]; }
function curGroup() { return groupById(state.groupId); }
function entryKey(e) { return `${e.day}|${Math.min(...e.periods)}|${e.course}|${e.weekFrom}`; }
function yearGroups(y) { return groups.filter((g) => g.intake === y); }
function currentAcadYearNum(intake) {
  return { 2023: 4, 2024: 3, 2025: 2, 2026: 1 }[intake] || 1;
}
function curTerm() {
  return Number(String((DATA.semester && DATA.semester.active) || "S1").slice(1)) || 1;
}
function planFor(group) {
  const p = DATA.plans[String(group.intake)];
  if (!p) return null;
  if (p.years) return group.program === (p.program || "中医") ? p : null;  // legacy flat shape
  return p[group.program] || null;   // per-program map: { "中医": {...}, "针推": {...} }
}
function planCurrentSemester(group) {
  const p = planFor(group);
  if (!p) return null;
  const y = p.years.find((yy) => yy.year === currentAcadYearNum(group.intake));
  return y ? y.semesters.find((s) => s.term === curTerm()) || null : null;
}

/* visibility of an entry given user selections */
function pickOneGroups(group) {
  const map = {};
  for (const e of group.entries) {
    if (!e.pickOne) continue;
    const base = (e.course.match(/^[^（(]+/) || [e.course])[0];
    (map[base] = map[base] || []).push(e);
  }
  return map;
}
function entryVisible(group, e) {
  const sel = state.selections[group.id] || {};
  const key = entryKey(e);
  if (e.pickOne) {
    const base = (e.course.match(/^[^（(]+/) || [e.course])[0];
    let picked = null;
    for (const o of pickOneGroups(group)[base] || []) {
      if (sel[entryKey(o)] === true) picked = entryKey(o);
    }
    return picked === null || picked === key;
  }
  if (e.kind === "选修") return sel[key] !== false;
  return true;
}

/* ------------------------------------------------ rendering: chrome */
function el(tag, cls, html) {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (html !== undefined) n.innerHTML = html;
  return n;
}
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
}
function fmtCredits(c) {
  if (c == null) return "—";
  return (Math.round(c * 10) % 10 === 0) ? String(Math.round(c)) : c.toFixed(1);
}

function renderYearTabs() {
  const bar = document.getElementById("yearTabs");
  bar.innerHTML = "";
  const inner = el("div", "container");
  for (const y of YEAR_ORDER) {
    const btn = el("button", "year-tab" + (y === state.year ? " active" : ""));
    btn.innerHTML = `${esc(t("intakeTab", y))}<small>${esc(t("intakeSub", currentAcadYearNum(y)))} · ${LANG === "zh" ? "2026–27学年" : "AY 2026–27"}</small>`;
    btn.onclick = () => {
      state.year = y;
      const gs = yearGroups(y);
      state.groupId = gs[0].id;
      state.view = "week";
      syncHash(); renderAll();
    };
    inner.appendChild(btn);
  }
  bar.appendChild(inner);
}

function renderGroupBar() {
  const bar = document.getElementById("groupBar");
  const gs = yearGroups(state.year);
  bar.hidden = gs.length === 0;
  const pills = document.getElementById("groupPills");
  pills.innerHTML = "";
  for (const g of gs) {
    const b = el("button", "pill" + (g.id === state.groupId ? " active" : ""));
    b.textContent = `${g.programLabel}${g.group ? " " + g.group + " 班" : ""}`;
    b.onclick = () => { state.groupId = g.id; syncHash(); renderAll(); };
    pills.appendChild(b);
  }
  const views = document.getElementById("viewTabs");
  views.innerHTML = "";
  for (const [v, label] of [["mine", "viewMine"], ["week", "viewWeek"], ["plan", "viewPlan"], ["courses", "viewCourses"], ["roadmap", "viewRoadmap"]]) {
    const b = el("button", "view-tab" + (state.view === v ? " active" : ""));
    b.textContent = t(label);
    b.onclick = () => { state.view = v; syncHash(); renderAll(); };
    views.appendChild(b);
  }
}

function renderHeaderExtras() {
  document.title = LANG === "zh" ? "SHUTCM 国际学生课程表" : "SHUTCM International Student Timetable";
  document.getElementById("langToggle").textContent = t("langSwitchTo");
  document.querySelectorAll("[data-i18n=\"siteTitle\"]").forEach((n) => {
    n.textContent = `${t("siteTitle")} · ${LANG === "zh" ? DATA.semester.label : DATA.semester.labelEn}`;
  });
  document.getElementById("semesterLine").textContent =
    (LANG === "zh" ? `${DATA.semester.label} · ${DATA.semester.start} 至 ${DATA.semester.end} · 共${DATA.semester.teachingWeeks}教学周`
      : `${DATA.semester.labelEn} · ${DATA.semester.start} – ${DATA.semester.end} · ${DATA.semester.teachingWeeks} teaching weeks`);
  const wi = weekInfo();
  const badge = document.getElementById("weekBadge");
  badge.hidden = false;
  if (wi.phase === "teaching") {
    badge.textContent = t("weekBadge", wi.week, `${fmtDay(wi.monday)} – ${fmtDay(wi.sunday)}`);
  } else if (wi.phase === "break") {
    const b = (SEM.breaks || [])[0];
    badge.textContent = t("breakBadge") + (b ? ` · ${b.start} – ${b.end}` : "");
  } else if (wi.phase === "exam") {
    badge.textContent = t("examBadge") + ` · ${SEM.examStart} – ${SEM.examEnd}`;
  } else {
    badge.textContent = wi.phase === "before" ? (LANG === "zh" ? "开学前" : "Before semester") : (LANG === "zh" ? "学期已结束" : "Semester over");
  }
  const notes = SEM.notes || [];
  const bar = document.getElementById("noticeBar");
  if (notes.length) {
    bar.hidden = false;
    bar.innerHTML = `<div class="container">📌 ${notes.map((n) => esc(LANG === "zh" ? n.label : n.labelEn)).join(P("　·　", " · "))}</div>`;
  }
  document.getElementById("fineprint").textContent =
    `${t("footerLegend")}${P("　|　", "  |  ")}${t("footerSource")}${P("　|　", "  |  ")}${LANG === "zh" ? "生成时间" : "Generated"} ${DATA.generatedAt}`;
  document.getElementById("legendNotes").innerHTML = weekLegendHTML() + `<div class="legend" style="margin-top:6px">${roomLegendHTML()}</div>`;
}

function weekLegendHTML() {
  const items = [
    ["mandatory", "legendMandatory"], ["elective", "legendElective"],
    ["practice", "legendPractice"], ["pickone", "legendPickOne"],
  ];
  return `<div class="legend">${items.map(([k, l]) =>
    `<span class="lg"><span class="swatch k-${k}"></span>${esc(t(l))}</span>`).join("")}
    <span class="lg">🕯️ ${esc(t("legendDim"))}</span></div>`;
}
function roomLegendHTML() {
  const samples = ["国教院208", "标712", "10号楼105", "体育馆"];
  const rows = samples.map((r) => `${r} → <b>${roomShort(r)}</b>`).join(P("　·　", " · "));
  return `<span class="lg">🏠 ${rows}${P("　·　", " · ")}${esc(t("roomRule"))}</span>`;
}

/* ------------------------------------------------ week grid */
function cardClass(e) {
  if (e.pickOne) return "pickone";
  if (e.kind === "必修") return "mandatory";
  if (e.kind === "选修") return "elective";
  return "practice";
}
function entryClock(e) {
  const p0 = Math.min(...e.periods), p1 = Math.max(...e.periods);
  const a = (PERIOD_TIMES[p0] || "").split("-")[0];
  const b = (PERIOD_TIMES[p1] || "").split("-")[1];
  return a && b ? `${a}–${b}` : "";
}
function weeksLabel(e) {
  let s;
  if (LANG === "zh") s = e.weekFrom === e.weekTo ? `第${e.weekFrom}周` : `第${e.weekFrom}–${e.weekTo}周`;
  else s = e.weekFrom === e.weekTo ? `wk ${e.weekFrom}` : `wks ${e.weekFrom}–${e.weekTo}`;
  if (e.parity) s += LANG === "zh" ? `（${e.parity === "单" ? "单周" : "双周"}）` : ` (${e.parity === "单" ? "odd" : "even"})`;
  return s;
}
function runsThisWeek(e, wi) {
  if (wi.phase !== "teaching") return true;
  if (wi.week < e.weekFrom || wi.week > e.weekTo) return false;
  if (e.parity && e.parity !== wi.parity) return false;
  return true;
}

function paintDayPicker(grid, wi, rerender) {
  const wrap = grid.parentNode.parentNode;
  let dp = wrap.querySelector(".day-picker");
  if (!dp) { dp = el("div", "day-picker"); wrap.insertBefore(dp, wrap.querySelector(".grid-wrap")); }
  dp.innerHTML = "";
  if (state.day == null) state.day = wi.phase === "teaching" ? ((new Date().getDay() + 6) % 7) : 0;
  DAYS.forEach((d, i) => {
    const b = el("button", "pill" + (i === state.day ? " active" : ""));
    b.textContent = DAY_LABEL(d);
    b.onclick = () => { state.day = i; rerender(); };
    dp.appendChild(b);
  });
}

function paintWeekGrid(grid, entries, visibleFn, wi) {
  grid.innerHTML = "";
  const todayIdx = (new Date().getDay() + 6) % 7; // 0=Mon
  const isToday = (di) => wi.phase === "teaching" && todayIdx === di;

  /* header row */
  const corner = el("div", "wg-cell wg-head corner", LANG === "zh" ? "节次" : "Period");
  grid.appendChild(corner);
  DAYS.forEach((d, i) => {
    const hd = el("div", "wg-head wg-cell" + (isToday(i) ? " today" : ""));
    hd.innerHTML = `${DAY_LABEL(d)}<small>${fmtDay(new Date(wi.monday.getTime() + i * 86400000))}</small>`;
    grid.appendChild(hd);
  });

  const blocks = CAL.blocks;
  let row = 2;
  for (const blk of blocks) {
    const bh = el("div", "wg-block", LANG === "zh" ? blk.label : blk.labelEn);
    bh.style.gridRow = String(row); bh.style.gridColumn = "1 / -1";
    grid.appendChild(bh);
    row += 1;
    for (const p of blk.periods) {
      const pc = el("div", "wg-cell wg-period");
      pc.style.gridRow = String(row); pc.style.gridColumn = "1";
      pc.innerHTML = `<b>${p}</b><small>${(PERIOD_TIMES[String(p)] || "").replace("-", "<br>–")}</small>`;
      grid.appendChild(pc);
      row += 1;
    }
  }

  /* background cells + entries per day */
  DAYS.forEach((d, di) => {
    row = 2;
    for (const blk of blocks) {
      row += 1;
      for (const p of blk.periods) {
        const cell = el("div", "wg-cell");
        cell.style.gridRow = String(row); cell.style.gridColumn = String(di + 2);
        if (blk.id === "morning") cell.style.borderTop = "none";
        grid.appendChild(cell);
        row += 1;
      }
    }
    const dayEntries = entries.filter((e) => e.day === d && visibleFn(e));
    /* lanes for overlapping entries */
    const sorted = [...dayEntries].sort((a, b) => Math.min(...a.periods) - Math.min(...b.periods) || (Math.max(...b.periods) - Math.min(...b.periods)) - (Math.max(...a.periods) - Math.min(...a.periods)));
    const lanes = [];
    for (const e of sorted) {
      const s = Math.min(...e.periods), en = Math.max(...e.periods);
      let lane = 0;
      while ((lanes[lane] || []).some((iv) => !(en < iv[0] || s > iv[1]))) lane += 1;
      (lanes[lane] = lanes[lane] || []).push([s, en]);
      e._lane = lane;
    }
    const laneCount = Math.max(1, lanes.length);
    for (const e of dayEntries) {
      const s = Math.min(...e.periods), en = Math.max(...e.periods);
      // grid rows: r1 header; morning block hdr r2, periods 1-5 -> r3-7;
      // afternoon hdr r8, periods 6-9 -> r9-12; evening hdr r13, periods 10-12 -> r14-16
      const gridRowStart = s <= 5 ? 2 + s : s <= 9 ? 3 + s : 4 + s;
      const holder = el("div");
      holder.style.cssText = `position:relative;grid-row:${gridRowStart} / span ${en - s + 1};grid-column:${di + 2};`;
      const card = el("button", `course-card ${cardClass(e)}` + (runsThisWeek(e, wi) ? "" : " dim") + (state.thisWeekOnly && !runsThisWeek(e, wi) ? " selected-off" : ""));
      card.style.left = `calc(${(e._lane * 100) / laneCount}% + 2px)`;
      card.style.width = `calc(${100 / laneCount}% - 4px)`;
      const chips = [];
      chips.push(`<span class="cc-chip">${esc(weeksLabel(e))}</span>`);
      const room = e.rooms && e.rooms[0] ? roomShort(e.rooms[0]) : "";
      if (room) chips.push(`<span class="cc-chip">📍${esc(room)}</span>`);
      if (runsThisWeek(e, wi) && wi.phase === "teaching") chips.push(`<span class="cc-chip now">${LANG === "zh" ? "本周" : "now"}</span>`);
      card.innerHTML = `<span class="cc-name">${esc(e.course)}${e.jianxi ? esc(t("jianxiName")) : ""}</span>`
        + (e.subtitle ? `<span class="cc-sub">${esc(e.subtitle)}</span>` : "")
        + `<span class="cc-meta">${esc(entryClock(e))}${e.time ? " · " + esc(e.time) : ""}</span>`
        + (e.teachers && e.teachers.length ? `<span class="cc-meta cc-teachers">👤${esc(e.teachers.join("、"))}</span>` : "")
        + `<span class="cc-chips">${chips.join("")}</span>`;
      card.onclick = () => openEntryModal(e);
      holder.appendChild(card);
      grid.appendChild(holder);
    }
  });
}

function renderWeek() {
  const g = curGroup();
  const grid = document.getElementById("weekGrid");
  const wi = weekInfo();
  const wEnd = (SEM.weekOffset || 0) + SEM.teachingWeeks;
  document.getElementById("weekToolbarNote").textContent =
    LANG === "zh"
      ? `${g.intake}级 ${g.programLabel}${g.group ? " " + g.group + " 班" : ""} · 推荐课程表（教学周 第${(SEM.weekOffset || 0) + 1}–${wEnd}周，考试周 ${SEM.examStart} 起）`
      : `Intake ${g.intake} · ${g.programLabel}${g.group ? " " + g.group + " 班" : ""} · recommended timetable (teaching wks ${(SEM.weekOffset || 0) + 1}–${wEnd}, exams from ${SEM.examStart})`;
  document.getElementById("thisWeekOnly").parentNode.style.display = "";
  paintDayPicker(grid, wi, renderWeek);
  paintWeekGrid(grid, g.entries, (e) => entryVisible(g, e), wi);
  document.getElementById("weekLegend").innerHTML =
    weekLegendHTML() + `<span class="lg" style="margin-left:auto">${LANG === "zh" ? "点击课程卡片查看详情" : "Click a card for details"}</span>`;
}

/* ------------------------------------------------ my timetable (private upload, School-ID gate)
   Personal data never touches a server: the uploaded jwiec selected-courses JSON is kept
   in localStorage next to a SHA-256 hash of the student's School ID, and is rendered only
   after the ID is re-entered on each page load (cancel / wrong ID → empty view, no leak). */
const MYTT_KEY = "shutcm.mytt.v1";
const MYTT_DAYS = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const MYTT_DAY_ZH = { mon: "一", tue: "二", wed: "三", thu: "四", fri: "五", sat: "六", sun: "日" };
const MYTT_DAY_EN = { mon: "Mon", tue: "Tue", wed: "Wed", thu: "Thu", fri: "Fri", sat: "Sat", sun: "Sun" };
const MYTT_DAY_LABEL = (d) => (LANG === "zh" ? "周" + MYTT_DAY_ZH[d] : MYTT_DAY_EN[d]);

const mytt = {
  unlocked: false,     // in-memory only — every page load must re-enter the School ID
  asked: false,        // unlock prompt already fired during this page session
  note: null,          // transient message shown inside the locked gate
  week: (() => { const wi = weekInfo(); return wi.week >= 1 && wi.week <= 30 ? wi.week : 1; })(),
  mode: "grid",
};

function myttStored() {
  try { return JSON.parse(localStorage.getItem(MYTT_KEY) || "null"); } catch (e) { return null; }
}
function myttCryptoOK() { return !!(window.crypto && window.crypto.subtle); }
async function sha256Hex(s) {
  const buf = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s));
  return [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, "0")).join("");
}
/* minimal validation: a JSON array whose items each carry name + segs */
function myttValid(arr) {
  return Array.isArray(arr)
    && arr.every((c) => c && typeof c.name === "string" && c.name.trim() !== "" && Array.isArray(c.segs));
}
function myttKind(cat) {
  const c = cat || "";
  if (c.includes("必修")) return "必修";
  if (c.includes("选修")) return "选修";
  return "实践";
}
function myttCredits(list) {
  return list.reduce((s, c) => s + (parseFloat(c.credit) || 0), 0);
}
/* uploaded courses -> grid entries, filtered to one week (range + odd/even parity) */
function myttEntries(courses, week) {
  const parity = week % 2 === 1 ? "单" : "双";
  const out = [];
  for (const c of courses || []) {
    for (const s of c.segs || []) {
      if (!s || !MYTT_DAYS.includes(s.day) || !Array.isArray(s.periods) || !s.periods.length) continue;
      const wf = s.weekFrom == null ? 1 : s.weekFrom;
      const wt = s.weekTo == null ? 30 : s.weekTo;
      if (week < wf || week > wt) continue;
      if (s.parity && s.parity !== parity) continue;
      out.push({
        course: c.name, kind: myttKind(c.cat), code: c.code || null,
        credits: c.credit != null && c.credit !== "" ? parseFloat(c.credit) : null,
        teachers: c.teacher ? [c.teacher] : [],
        day: s.day, periods: s.periods.slice(),
        weekFrom: wf, weekTo: wt, parity: s.parity || null,
        rooms: c.room ? [c.room] : [],
        segments: [{ weekFrom: wf, weekTo: wt, room: c.room || "" }],
        jianxi: false, pickOne: false, time: null, subtitle: null,
      });
    }
  }
  return out;
}

/* mon–sun weekly grid; mirrors paintWeekGrid but with 7 day columns and week filtering */
function myttPaintGrid(grid, entries, week) {
  grid.innerHTML = "";
  const wi = weekInfo();
  const showDates = week === wi.week && wi.phase === "teaching";
  const todayIdx = (new Date().getDay() + 6) % 7; // 0=Mon

  grid.appendChild(el("div", "wg-cell wg-head corner", LANG === "zh" ? "节次" : "Period"));
  MYTT_DAYS.forEach((d, i) => {
    const hd = el("div", "wg-head wg-cell" + (showDates && todayIdx === i ? " today" : ""));
    hd.innerHTML = MYTT_DAY_LABEL(d) + (showDates ? `<small>${fmtDay(new Date(wi.monday.getTime() + i * 86400000))}</small>` : "");
    grid.appendChild(hd);
  });

  const blocks = CAL.blocks;
  let row = 2;
  for (const blk of blocks) {
    const bh = el("div", "wg-block", LANG === "zh" ? blk.label : blk.labelEn);
    bh.style.gridRow = String(row); bh.style.gridColumn = "1 / -1";
    grid.appendChild(bh);
    row += 1;
    for (const p of blk.periods) {
      const pc = el("div", "wg-cell wg-period");
      pc.style.gridRow = String(row); pc.style.gridColumn = "1";
      pc.innerHTML = `<b>${p}</b><small>${(PERIOD_TIMES[String(p)] || "").replace("-", "<br>–")}</small>`;
      grid.appendChild(pc);
      row += 1;
    }
  }

  MYTT_DAYS.forEach((d, di) => {
    row = 2;
    for (const blk of blocks) {
      row += 1;
      for (const p of blk.periods) {
        const cell = el("div", "wg-cell");
        cell.style.gridRow = String(row); cell.style.gridColumn = String(di + 2);
        if (blk.id === "morning") cell.style.borderTop = "none";
        grid.appendChild(cell);
        row += 1;
      }
    }
    const dayEntries = entries.filter((e) => e.day === d);
    /* lanes for overlapping entries */
    const sorted = [...dayEntries].sort((a, b) => Math.min(...a.periods) - Math.min(...b.periods) || (Math.max(...b.periods) - Math.min(...b.periods)) - (Math.max(...a.periods) - Math.min(...a.periods)));
    const lanes = [];
    for (const e of sorted) {
      const s = Math.min(...e.periods), en = Math.max(...e.periods);
      let lane = 0;
      while ((lanes[lane] || []).some((iv) => !(en < iv[0] || s > iv[1]))) lane += 1;
      (lanes[lane] = lanes[lane] || []).push([s, en]);
      e._lane = lane;
    }
    const laneCount = Math.max(1, lanes.length);
    for (const e of dayEntries) {
      const s = Math.min(...e.periods), en = Math.max(...e.periods);
      const gridRowStart = s <= 5 ? 2 + s : s <= 9 ? 3 + s : 4 + s;
      const holder = el("div");
      holder.style.cssText = `position:relative;grid-row:${gridRowStart} / span ${en - s + 1};grid-column:${di + 2};`;
      const card = el("button", `course-card ${cardClass(e)}`);
      card.style.left = `calc(${(e._lane * 100) / laneCount}% + 2px)`;
      card.style.width = `calc(${100 / laneCount}% - 4px)`;
      const chips = [`<span class="cc-chip">${esc(weeksLabel(e))}</span>`];
      const room = e.rooms && e.rooms[0] ? roomShort(e.rooms[0]) : "";
      if (room) chips.push(`<span class="cc-chip">📍${esc(room)}</span>`);
      card.innerHTML = `<span class="cc-name">${esc(e.course)}</span>`
        + `<span class="cc-meta">${esc(entryClock(e))}</span>`
        + (e.teachers.length ? `<span class="cc-meta cc-teachers">👤${esc(e.teachers.join(P("、", ", ")))}</span>` : "")
        + `<span class="cc-chips">${chips.join("")}</span>`;
      card.onclick = () => openEntryModal(e);
      holder.appendChild(card);
      grid.appendChild(holder);
    }
  });
}

/* list fallback: raw uploaded fields, unfiltered */
function myttRenderList(tbl, courses) {
  const thead = `<thead><tr>
    <th>${t("thName")}</th><th>${t("thCode")}</th><th>${t("thCredits")}</th>
    <th>${t("thTeacher")}</th><th>${t("thTime")}</th><th>${t("thRoom")}</th><th>${t("thExam")}</th>
  </tr></thead>`;
  const rows = courses.map((c) => `<tr>
    <td class="ct-name">${esc(c.name)}</td>
    <td class="ct-code">${esc(c.code || "")}</td>
    <td>${c.credit != null && c.credit !== "" ? fmtCredits(parseFloat(c.credit)) : "—"}</td>
    <td>${esc(c.teacher || "")}</td>
    <td>${esc(c.timeRaw || "")}</td>
    <td>${esc(c.room || "")}</td>
    <td>${esc(c.examTime || "")}</td>
  </tr>`);
  tbl.innerHTML = thead + `<tbody>${rows.join("")}</tbody>`;
}

async function myttOnFile(input) {
  const file = input.files && input.files[0];
  input.value = "";
  if (!file) return;
  if (!myttCryptoOK()) { alert(t("myttNoCrypto")); return; }
  let arr;
  try { arr = JSON.parse(await file.text()); } catch (e) { alert(t("myttParseError")); return; }
  if (!myttValid(arr)) { alert(t("myttInvalid")); return; }
  let hash = (myttStored() || {}).hash;
  if (!hash) {
    const id = window.prompt(t("myttPromptSet"));
    if (id == null || !id.trim()) return;   // cancelled: store nothing, stay empty
    hash = await sha256Hex(id.trim());
  }
  try {
    localStorage.setItem(MYTT_KEY, JSON.stringify({ hash, courses: arr }));
  } catch (e) { alert(t("myttSaveError")); return; }
  mytt.unlocked = true; mytt.asked = true; mytt.note = null;
  renderMine();
}

async function myttPromptUnlock() {
  const store = myttStored();
  if (!store) { renderMine(); return; }
  if (!myttCryptoOK()) { mytt.note = t("myttNoCrypto"); renderMine(); return; }
  const id = window.prompt(t("myttPromptUnlock"));
  if (id == null || !id.trim()) { mytt.note = null; renderMine(); return; }   // cancelled → silent empty view
  const hash = await sha256Hex(id.trim());
  if (hash === store.hash) { mytt.unlocked = true; mytt.note = null; }
  else { mytt.unlocked = false; mytt.note = t("myttWrongId"); }
  renderMine();
}

function myttClear() {
  if (!window.confirm(t("myttClearConfirm"))) return;
  localStorage.removeItem(MYTT_KEY);
  mytt.unlocked = false; mytt.asked = false; mytt.note = null;
  renderMine();
}

function renderMine() {
  const store = myttStored();
  const gate = document.getElementById("mineGate");
  const showBody = !!store && mytt.unlocked;
  document.getElementById("mineToolbar").hidden = !showBody;
  document.getElementById("mineGridWrap").hidden = !(showBody && mytt.mode === "grid");
  document.getElementById("mineListWrap").hidden = !(showBody && mytt.mode === "list");
  document.getElementById("mineModeGrid").classList.toggle("active", mytt.mode === "grid");
  document.getElementById("mineModeList").classList.toggle("active", mytt.mode === "list");
  const legend = document.getElementById("mineLegend");

  if (!showBody) {
    legend.innerHTML = "";
    gate.hidden = false;
    gate.innerHTML = "";
    const card = el("div", "placeholder-card");
    if (!store) {
      card.innerHTML = `<div style="font-size:30px">📤</div><b>${esc(t("myttNoData"))}</b>
        <p class="mytt-hint">${esc(t("myttUploadHint"))}</p>`;
      const label = el("label", "btn primary");
      label.appendChild(el("span", null, esc(t("myttUpload"))));
      const input = document.createElement("input");
      input.type = "file"; input.accept = ".json,application/json"; input.hidden = true;
      input.onchange = () => myttOnFile(input);
      label.appendChild(input);
      card.appendChild(label);
    } else {
      card.innerHTML = `<div style="font-size:30px">🔒</div><b>${esc(t("myttLocked"))}</b>`
        + (mytt.note ? `<div class="mytt-note">${esc(mytt.note)}</div>` : "");
      const btn = el("button", "btn primary", esc(t("myttUnlock")));
      btn.onclick = () => myttPromptUnlock();
      card.appendChild(btn);
    }
    gate.appendChild(card);
    /* fire the auto-prompt only after the gate is in the DOM: prompt() blocks and
       myttPromptUnlock re-enters renderMine, which must not duplicate the card */
    if (store && !mytt.asked) { mytt.asked = true; myttPromptUnlock(); }
    return;
  }

  gate.hidden = true;
  const courses = store.courses || [];
  const sel = document.getElementById("mineWeekSelect");
  sel.innerHTML = "";
  for (let w = 1; w <= 30; w++) {
    const o = document.createElement("option");
    o.value = String(w); o.textContent = t("myttWeekOpt", w);
    if (w === mytt.week) o.selected = true;
    sel.appendChild(o);
  }
  document.getElementById("mineToolbarNote").textContent =
    t("myttNote", courses.length, myttCredits(courses), mytt.week);
  if (mytt.mode === "grid") {
    myttPaintGrid(document.getElementById("mineGrid"), myttEntries(courses, mytt.week), mytt.week);
    legend.innerHTML =
      `<span class="lg"><span class="swatch k-mandatory"></span>${esc(t("legendMandatory"))}</span>`
      + `<span class="lg"><span class="swatch k-elective"></span>${esc(t("legendElective"))}</span>`
      + `<span class="lg"><span class="swatch k-practice"></span>${esc(t("legendPractice"))}</span>`
      + `<span class="lg">🗓️ ${esc(t("myttGridHint"))}</span>`
      + `<span class="lg" style="margin-left:auto">${LANG === "zh" ? "点击课程卡片查看详情" : "Click a card for details"}</span>`;
  } else {
    myttRenderList(document.getElementById("mineListTable"), courses);
    legend.innerHTML = `<span class="lg">${esc(t("myttListHint"))}</span>`;
  }
}

/* ------------------------------------------------ plan view */
function renderPlan() {
  const g = curGroup();
  const sel = state.selections[g.id] = state.selections[g.id] || {};
  const main = document.getElementById("planMain");
  const side = document.getElementById("planSide");
  main.innerHTML = "";
  side.innerHTML = "";

  const mkGroup = (title, hint) => {
    const box = el("div", "plan-group");
    const hd = el("header");
    hd.innerHTML = `<span>${esc(title)}</span>` + (hint ? `<span class="hint">${esc(hint)}</span>` : "");
    box.appendChild(hd);
    return box;
  };
  const mkItem = (e, mode) => {
    // mode: 'fixed' | 'toggle' | 'radio'
    const row = el("div", `plan-item ${mode === "fixed" ? "mandatory" : entryVisible(g, e) ? "" : "off"}`);
    const check = el("div", "pi-check");
    const input = document.createElement("input");
    input.type = mode === "radio" ? "radio" : "checkbox";
    if (mode === "radio") input.name = "po-" + e._poBase;
    const visible = entryVisible(g, e);
    if (mode === "fixed") { input.checked = true; input.disabled = true; }
    else if (mode === "toggle") input.checked = visible;
    else input.checked = e._picked === true;
    if (mode !== "fixed") {
      input.onchange = () => {
        if (mode === "toggle") {
          sel[entryKey(e)] = !input.checked ? false : true;
          if (input.checked) delete sel[entryKey(e)];   // default is on
        } else {
          const base = e._poBase;
          for (const o of pickOneGroups(g)[base] || []) sel[entryKey(o)] = false;
          if (input.checked) sel[entryKey(e)] = true;
        }
        saveSel(); renderPlan();
      };
    }
    check.appendChild(input);
    const body = el("div", "pi-body");
    body.innerHTML = `<div class="pi-name">${esc(e.course)}${e.jianxi ? esc(t("jianxiName")) : ""}${e.subtitle ? ` <small style="font-weight:500;color:var(--ink-soft)">· ${esc(e.subtitle)}</small>` : ""}</div>`
      + `<div class="pi-meta">${esc(DAY_LABEL(e.day))} ${esc(t("periodRange", Math.min(...e.periods), Math.max(...e.periods)))} ${esc(entryClock(e))} · ${esc(weeksLabel(e))}`
      + (e.rooms && e.rooms[0] ? ` · 📍${esc(e.rooms.map(roomShort).join("/"))}` : "")
      + (e.teachers && e.teachers.length ? ` · ${esc(e.teachers.join(P("、", ", ")))}` : "") + `</div>`;
    const cr = el("div", "pi-credits", e.credits != null ? `${fmtCredits(e.credits)} ${creditsUnitOf(e.credits)}` : "—");
    row.append(check, body, cr);
    return row;
  };

  const fixedMand = g.entries.filter((e) => e.kind === "必修" && !e.pickOne);
  const fixedPrac = g.entries.filter((e) => e.kind === "实践" || e.jianxi);
  const electives = g.entries.filter((e) => e.kind === "选修" && !e.pickOne);
  const poGroups = pickOneGroups(g);

  if (fixedMand.length) {
    const box = mkGroup(t("planTitleMandatory"), t("planHintPractice"));
    fixedMand.forEach((e) => box.appendChild(mkItem(e, "fixed")));
    main.appendChild(box);
  }

  const poKeys = Object.keys(poGroups);
  if (poKeys.length) {
    const box = mkGroup(t("planTitlePickOne"), t("planHintPickOne"));
    for (const base of poKeys) {
      const opts = poGroups[base];
      opts.forEach((e) => { e._poBase = base; e._picked = (sel[entryKey(e)] === true); });
      opts.forEach((e) => box.appendChild(mkItem(e, "radio")));
    }
    main.appendChild(box);
  }

  if (electives.length) {
    const box = mkGroup(t("planTitleElective"), planTarget(g) != null ? `${t("planHintElective")} ${fmtCredits(planTarget(g))} ${creditsUnitOf(planTarget(g))}` : "");
    electives.forEach((e) => box.appendChild(mkItem(e, "toggle")));
    main.appendChild(box);
  }

  if (fixedPrac.length) {
    const box = mkGroup(t("planTitlePractice"), "");
    fixedPrac.forEach((e) => box.appendChild(mkItem(e, "fixed")));
    main.appendChild(box);
  }

  /* legend-only courses (arranged outside the weekly grid) */
  const onGrid = new Set(g.entries.map((e) => e.course));
  const legendOnly = Object.entries(g.legend || {}).filter(([name]) => {
    const n = name.replace(/学$/, "");
    return ![...onGrid].some((c) => c === name || c.replace(/学$/, "") === n || c.startsWith(name) || name.startsWith(c));
  });
  if (legendOnly.length) {
    const box = mkGroup(t("planNonGrid"), "");
    const note = el("div", "plan-empty-note");
    note.innerHTML = legendOnly.map(([name, v]) =>
      `<b>${esc(name)}</b>${P("（", " (")}${esc(t("creditsOf", v.hours != null ? v.hours / 14 : null))}${v.teachers && v.teachers.length ? " · " + esc(v.teachers.join(P("、", ", "))) : ""}${P("）", ")")}`).join(P("　·　", " · "));
    box.appendChild(note);
    main.appendChild(box);
  }

  /* side panel */
  const target = planTarget(g);
  const { credits, pending } = electiveCredits(g);
  const card = el("div", "side-card");
  card.innerHTML = `<h3>${esc(t("creditNow"))}</h3>
    <div class="credit-big">${fmtCredits(credits)} <small>${creditsUnitOf(credits)}</small></div>`
    + (target != null
      ? `<div class="meter"><div style="width:${Math.min(100, (credits / target) * 100)}%"></div></div>
         <div class="side-note">${esc(t("creditTarget"))}: ${fmtCredits(target)} ${creditsUnitOf(target)}${pending ? ` · ⚠️ ${esc(t("pickSports"))}` : ""}</div>`
      : `<div class="side-note" style="margin-top:8px">${esc(t("creditNoTarget"))}${pending ? ` · ⚠️ ${esc(t("pickSports"))}` : ""}</div>`);
  const actions = el("div", "side-actions");
  const go = el("button", "btn primary", t("goWeek"));
  go.onclick = () => { state.view = "week"; syncHash(); renderAll(); };
  const share = el("button", "btn", t("share"));
  share.onclick = () => {
    const url = new URL(location.href);
    url.hash = location.hash;
    url.searchParams.set("sel", encodeURIComponent(JSON.stringify(state.selections)));
    navigator.clipboard && navigator.clipboard.writeText(url.toString());
    share.textContent = t("copied");
    setTimeout(() => (share.textContent = t("share")), 1500);
  };
  const reset = el("button", "btn", t("reset"));
  reset.onclick = () => { delete state.selections[g.id]; saveSel(); renderPlan(); };
  actions.append(go, share, reset);
  card.appendChild(actions);
  side.appendChild(card);

  const info = el("div", "side-card");
  info.innerHTML = `<h3>${LANG === "zh" ? "怎么用" : "How this works"}</h3><ul class="side-list">
    <li>${LANG === "zh" ? "必修与实践课已随班固定，无需操作。" : "Mandatory and practice courses are fixed with your class group."}</li>
    <li>${LANG === "zh" ? "勾选/取消选修课、从“任选一项”中挑选，周课表会同步更新。" : "Toggle electives and pick from “choose one” groups — the weekly grid updates too."}</li>
    <li>${LANG === "zh" ? "“复制分享链接”会把你的选择编码进网址，方便发给同学或保存。" : "“Copy share link” encodes your choices into the URL."}</li>
    <li>${LANG === "zh" ? "五年课程结构见“培养计划”标签。" : "See the “Degree roadmap” tab for the 5-year structure."}</li>
  </ul>`;
  side.appendChild(info);
}

function planTarget(group) {
  const sem = planCurrentSemester(group);
  return sem ? sem.electiveCredits : null;
}
function electiveCredits(group) {
  const sel = state.selections[group.id] || {};
  let credits = 0;
  let pending = false;
  for (const e of group.entries) {
    if (e.kind !== "选修") continue;
    if (e.pickOne) {
      const base = (e.course.match(/^[^（(]+/) || [e.course])[0];
      const opts = pickOneGroups(group)[base] || [];
      const picked = opts.filter((o) => sel[entryKey(o)] === true);
      if (picked.length) credits += picked[0].credits || 0;
      else pending = true;
    } else if (sel[entryKey(e)] !== false) {
      credits += e.credits || 0;
    }
  }
  return { credits, pending };
}

/* ------------------------------------------------ courses view */
function renderCourses() {
  const g = curGroup();
  const scope = document.getElementById("courseScope");
  scope.innerHTML = "";
  const chips = [
    ["cohort", t("scopeCohort")],
    ["english", t("trackEnglish")], ["thai", t("trackThai")], ["imu", t("trackImu")], ["lang", t("trackLang")],
    ["all", t("scopeAll")],
  ];
  for (const [key, label] of chips) {
    const c = el("button", "chip" + (state.courseScope === key ? " active" : ""));
    c.textContent = label;
    c.onclick = () => { state.courseScope = key; renderCourses(); };
    scope.appendChild(c);
  }
  const q = state.courseQuery.trim().toLowerCase();
  let list = DATA.catalog;
  if (state.courseScope === "cohort") {
    const ids = new Set(g.cohortSectionIds);
    list = list.filter((s) => ids.has(s.id));
  } else if (state.courseScope !== "all") {
    list = list.filter((s) => s.track === state.courseScope);
  }
  if (q) {
    list = list.filter((s) =>
      [s.name, s.teacher, s.room, s.code, s.remark].join(" ").toLowerCase().includes(q));
  }
  const tbl = document.getElementById("courseTable");
  const thead = `<thead><tr>
    <th>${t("thCode")}</th><th>${t("thName")}</th><th>${t("thCredits")}</th>
    <th>${t("thTime")}</th><th>${t("thTeacher")}</th><th>${t("thRoom")}</th><th>${t("thNote")}</th>
  </tr></thead>`;
  const rows = list.map((s) => {
    const rd = decodeRoom(s.room);
    const time = (s.parts || []).map((p) =>
      `${DAY_LABEL(p.day)} ${p.periods && p.periods.length ? t("periodList", p.periods.join(".")) : ""}${p.weekFrom ? ` ${LANG === "zh" ? p.weekFrom === p.weekTo ? "第" + p.weekFrom + "周" : p.weekFrom + "-" + p.weekTo + "周" : "wk" + p.weekFrom + "-" + p.weekTo}` : ""}${p.parity ? (LANG === "zh" ? "(" + p.parity + "周)" : p.parity === "单" ? "(odd)" : "(even)") : ""}`).join("<br>") || esc(s.scheduleRaw);
    return `<tr>
      <td class="ct-code">${esc(s.code)}<br><small>#${s.id}</small></td>
      <td class="ct-name">${esc(s.name)}</td>
      <td>${s.credits != null ? fmtCredits(s.credits) : "—"}</td>
      <td>${time}</td>
      <td>${esc(s.teacher)}</td>
      <td>${rd ? `<b>${esc(rd.short)}</b><br><small style="color:var(--ink-soft)">${esc(rd.building || "")}</small>` : "—"}</td>
      <td>${esc(s.remark || "")}</td>
    </tr>`;
  });
  tbl.innerHTML = thead + `<tbody>${rows.length ? rows.join("") : `<tr><td colspan="7" style="text-align:center;color:var(--ink-soft);padding:24px">${t("noCourses")}</td></tr>`}</tbody>`;
}

/* ------------------------------------------------ roadmap view */
function renderRoadmap() {
  const g = curGroup();
  const body = document.getElementById("roadmapBody");
  const plan = planFor(g);
  if (!plan) {
    body.innerHTML = `<div class="placeholder-card">📚 ${esc(t("roadmapPending"))}</div>`;
    return;
  }
  const curYear = currentAcadYearNum(g.intake);
  const d = plan.degree;
  const cards = `
    <div class="degree-cards">
      <div class="degree-card"><div class="dc-num">${d.totalCredits}</div><div class="dc-label">${LANG === "zh" ? "毕业总学分" : "Total credits for graduation"}</div></div>
      <div class="degree-card"><div class="dc-num">${d.mandatory}</div><div class="dc-label">${t("mandatory")}</div></div>
      <div class="degree-card"><div class="dc-num">${d.elective}</div><div class="dc-label">${t("elective")}${P("（", " (")}${LANG === "zh" ? `五年共开设 ${d.electiveOffered}` : `${d.electiveOffered} offered over 5 years`}${P("）", ")")}</div></div>
      <div class="degree-card"><div class="dc-num">${d.practice}</div><div class="dc-label">${t("practice")}</div></div>
      <div class="degree-card"><div class="dc-num">${d.durationYears}${LANG === "zh" ? "年" : "yrs"}</div><div class="dc-label">${d.degreeEn}</div></div>
    </div>`;
  const kindTag = (k) => `<span class="kind-tag ${k === "必修" ? "mandatory" : k === "选修" ? "elective" : "practice"}">${esc(k === "必修" ? t("mandatory") : k === "选修" ? t("elective") : t("practice"))}</span>`;
  const yearsHTML = plan.years.map((y) => {
    const isCur = y.year === curYear;
    const sums = y.semesters.map((s) => {
      const parts = [];
      if (s.mandatoryCredits) parts.push(`${t("mandatory")} ${s.mandatoryCredits}`);
      if (s.electiveCredits) parts.push(`${t("elective")} ${s.electiveCredits}`);
      if (s.practiceCredits) parts.push(`${t("practice")} ${s.practiceCredits}`);
      return parts.join(" + ");
    }).join(P("；", "; "));
    const sems = y.semesters.map((s) => {
      const now = isCur && s.term === curTerm();
      const rows = s.courses.map((c) => `<tr>
        <td class="num" style="width:90px">${esc(c.code)}</td>
        <td>${esc(c.name)} ${kindTag(c.kind)}${c.note ? `<small style="color:var(--ink-soft)"> *${esc(c.note)}</small>` : ""}</td>
        <td class="num" style="width:60px">${fmtCredits(c.credits)}</td>
        <td class="num" style="width:90px">${esc(c.hours)}</td>
      </tr>`).join("");
      return `<div class="semester-h">${LANG === "zh" ? "第" + s.term + "学期" : "Semester " + s.term}${now ? `<span class="now-badge">★ ${t("roadmapCurrent")}</span>` : ""}
        <small style="font-weight:500;color:var(--ink-soft)">${sums ? "" : ""}</small></div>
      <table class="sem-table"><tbody>${rows}</tbody></table>`;
    }).join("");
    const label = LANG === "zh" ? `第${y.year}学年` : `Year ${y.year}`;
    const labelEn = LANG === "zh" ? (y.year === curYear ? "（本学年）" : "") : (y.year === curYear ? " (current)" : "");
    return `<div class="year-block${isCur ? " current" : ""}" data-open="${isCur}">
      <header onclick="this.parentNode.classList.toggle('open')">
        <span class="yb-title">${label}${labelEn}</span><span class="yb-sums">${esc(sums)}</span>
      </header>
      <div class="yb-body">${sems}</div>
    </div>`;
  }).join("");
  body.innerHTML = cards
    + `<p style="font-size:13px;color:var(--ink-soft);margin:0 0 12px">📄 ${esc(plan.source)}${LANG === "en" ? " (in Chinese)" : ""}</p>`
    + yearsHTML;
  body.querySelectorAll(".year-block").forEach((b) => {
    if (b.dataset.open !== "true") b.classList.add("collapsed");
  });
}

/* ------------------------------------------------ modal */
function openEntryModal(e) {
  const body = document.getElementById("modalBody");
  const times = `${DAY_LABEL(e.day)} ${t("periodRange", Math.min(...e.periods), Math.max(...e.periods))}${P("（", " (")}${entryClock(e)}${P("）", ")")}`;
  const rooms = (e.segments || []).map((s) =>
    `${t("weekRangeLabel", s.weekFrom, s.weekTo)}${P("：", ": ")}📍${s.room ? roomShort(s.room) : "—"}`).join("<br>");
  body.innerHTML = `
    <h3>${esc(e.course)}${e.jianxi ? esc(t("jianxiName")) : ""}</h3>
    ${e.subtitle ? `<div class="m-sub">${esc(e.subtitle)}</div>` : ""}
    <dl>
      <dt>${t("mKind")}</dt><dd><span class="kind-tag ${e.kind === "必修" ? "mandatory" : e.kind === "选修" ? "elective" : "practice"}">${esc(e.kind === "必修" ? t("mandatory") : e.kind === "选修" ? t("elective") : t("practice"))}${e.pickOne ? " · " + t("planTitlePickOne") : ""}</span></dd>
      ${e.code ? `<dt>${t("mCode")}</dt><dd>${esc(e.code)}</dd>` : ""}
      <dt>${t("mCredits")}</dt><dd>${e.credits != null ? `${fmtCredits(e.credits)} ${creditsUnitOf(e.credits)}` : "—"}${e.hours ? ` <small>(${e.hours} ${t("mHours")})</small>` : ""}</dd>
      <dt>${t("mWhen")}</dt><dd>${esc(times)}${e.time ? ` <small>${esc(t("actualSlot"))} ${esc(e.time)}</small>` : ""}</dd>
      <dt>${t("mWeeks")}</dt><dd>${esc(weeksLabel(e))}</dd>
      <dt>${t("mRoom")}</dt><dd>${rooms}${e.rooms && e.rooms[0] && decodeRoom(e.rooms[0]) && decodeRoom(e.rooms[0]).building ? `<br><small style="color:var(--ink-soft)">${esc(decodeRoom(e.rooms[0]).building)}</small>` : ""}</dd>
      ${e.teachers && e.teachers.length ? `<dt>${t("mTeacher")}</dt><dd>${esc(e.teachers.join(P("、", ", ")))}</dd>` : ""}
      ${e.sectionId ? `<dt>${t("mSection")}</dt><dd>#${e.sectionId}</dd>` : ""}
    </dl>`;
  document.getElementById("modalBackdrop").hidden = false;
}

/* ------------------------------------------------ url + boot */
function syncHash() {
  location.hash = `/${state.year}/${state.groupId}/${state.view}`;
}
function parseHash() {
  const m = location.hash.match(/^#\/(\d+)\/([^/]+)\/(\w+)$/);
  if (m) {
    const y = parseInt(m[1], 10);
    if (intakeYears.includes(y)) state.year = y;
    const gid = decodeURIComponent(m[2]);
    if (groups.some((g) => g.id === gid)) state.groupId = gid;
    if (["mine", "week", "plan", "courses", "roadmap"].includes(m[3])) state.view = m[3];
  }
  const qs = new URLSearchParams(location.search);
  if (qs.get("sel")) {
    try {
      const shared = JSON.parse(decodeURIComponent(qs.get("sel")));
      Object.assign(state.selections, shared);
      saveSel();
    } catch (e) { /* ignore */ }
  }
}

function applyI18nStatic() {
  document.documentElement.lang = LANG === "zh" ? "zh" : "en";
  document.querySelectorAll("[data-i18n]").forEach((n) => { n.textContent = t(n.dataset.i18n); });
  const s = document.getElementById("courseSearch");
  if (s) s.placeholder = t("searchPh");
}

function renderAll() {
  renderYearTabs();
  renderGroupBar();
  const mine = state.view === "mine";
  // My Timetable is personal: hide the intake/group selectors, keep the view tabs
  document.getElementById("yearTabs").style.display = mine ? "none" : "";
  document.getElementById("groupPills").style.display = mine ? "none" : "";
  for (const v of ["mine", "week", "plan", "courses", "roadmap"]) {
    document.getElementById("view-" + v).hidden = v !== state.view;
  }
  if (state.view === "mine") renderMine();
  else if (state.view === "week") renderWeek();
  else if (state.view === "plan") renderPlan();
  else if (state.view === "courses") renderCourses();
  else renderRoadmap();
}

function boot() {
  parseHash();
  applyI18nStatic();
  renderHeaderExtras();
  renderAll();
  document.getElementById("langToggle").onclick = () => {
    LANG = LANG === "zh" ? "en" : "zh";
    localStorage.setItem("shutcm.lang", LANG);
    applyI18nStatic(); renderHeaderExtras(); renderAll();
  };
  document.getElementById("thisWeekOnly").onchange = (ev) => { state.thisWeekOnly = ev.target.checked; renderWeek(); };
  document.getElementById("mineWeekSelect").onchange = (ev) => { mytt.week = parseInt(ev.target.value, 10) || 1; renderMine(); };
  document.getElementById("mineModeGrid").onclick = () => { mytt.mode = "grid"; renderMine(); };
  document.getElementById("mineModeList").onclick = () => { mytt.mode = "list"; renderMine(); };
  document.getElementById("mineFile").onchange = (ev) => myttOnFile(ev.target);
  document.getElementById("mineClearBtn").onclick = myttClear;
  const pm = document.getElementById("printBtnMine");
  if (pm) pm.onclick = () => window.print();
  document.getElementById("printBtn").onclick = () => window.print();
  document.getElementById("courseSearch").oninput = (ev) => { state.courseQuery = ev.target.value; renderCourses(); };
  document.getElementById("modalClose").onclick = () => { document.getElementById("modalBackdrop").hidden = true; };
  document.getElementById("modalBackdrop").addEventListener("click", (ev) => {
    if (ev.target === ev.currentTarget) ev.currentTarget.hidden = true;
  });
  window.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape") document.getElementById("modalBackdrop").hidden = true;
  });
  window.addEventListener("hashchange", () => { parseHash(); renderAll(); });
}

document.addEventListener("DOMContentLoaded", boot);
