//! Parse jwiec course-selection HTML (div.cS_item / ul.cs_item_info lists) into
//! structured courses + definitive markdown dumps. Port of scripts/_dbg_jwiec.py
//! with support for both the available page (c_name/c_teacher/c_time) and the
//! selected page (c_name4/c_teacher3/c_time2/c_examTime) class variants.

use std::path::Path;

use anyhow::{Context, Result};
use regex::Regex;
use scraper::{Html, Selector};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Seg {
    #[serde(rename = "weekFrom")]
    pub week_from: Option<u32>,
    #[serde(rename = "weekTo")]
    pub week_to: Option<u32>,
    pub day: String,
    pub periods: Vec<u32>,
    pub parity: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Course {
    pub num: String,
    pub name: String,
    pub code: Option<String>,
    pub cat: String,
    pub credit: String,
    pub teacher: String,
    #[serde(rename = "timeRaw")]
    pub time_raw: String,
    pub room: Option<String>,
    pub remark: String,
    #[serde(rename = "examTime")]
    pub exam_time: String,
    pub capacity: Option<u32>,
    pub enrolled: Option<u32>,
    #[serde(rename = "selectCount")]
    pub select_count: Option<u32>,
    pub action: String,
    #[serde(rename = "courseId")]
    pub course_id: Option<String>,
    #[serde(rename = "lessonId")]
    pub lesson_id: Option<String>,
    #[serde(rename = "courseStatus")]
    pub course_status: Option<String>,
    pub segs: Vec<Seg>,
}

fn clean(s: &str) -> String {
    let s = s.replace('\u{a0}', " ");
    let mut out = String::new();
    let mut sp = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            sp = !out.is_empty();
        } else {
            if sp { out.push(' '); }
            sp = false;
            out.push(ch);
        }
    }
    out
}

/// Public whitespace-normalizing helper (also used by ingest.rs).
pub fn clean_pub(s: &str) -> String {
    clean(s)
}

/// li class variants: c_name4 -> c_name, c_teacher3 -> c_teacher, c_time2 -> c_time ...
fn norm_class(c: &str) -> String {
    c.trim_end_matches(|ch: char| ch.is_ascii_digit()).to_lowercase()
}

fn day_map(d: &str) -> &str {
    match d {
        "一" => "mon", "二" => "tue", "三" => "wed", "四" => "thu",
        "五" => "fri", "六" => "sat", "日" | "天" => "sun",
        _ => "?",
    }
}

/// Port of parse_time2(): week ranges + 周X period groups (+ parity) + (教室 …).
pub fn parse_time(t: &str) -> (Vec<Seg>, Option<String>) {
    let re_week = Regex::new(r"(\d{1,2})\s*-\s*(\d{1,2})").unwrap();
    let per = r"(?:1[0-2]|[1-9])";
    let re_day = Regex::new(&format!(
        r"周([一二三四五六日天])\s*({per}(?:\s*\.\s*{per})*)\s*(?:[（(]\s*([单双])\s*[)）])?"
    )).unwrap();
    let re_room = Regex::new(r"[（(]\s*教室\s*([^)）]+?)\s*[)）]").unwrap();
    let re_num = Regex::new(r"\d{1,2}").unwrap();

    let room = re_room.captures(t).map(|c| clean(c.get(1).unwrap().as_str()));
    let weeks: Vec<(usize, u32, u32)> = re_week
        .captures_iter(t)
        .map(|c| {
            (
                c.get(0).unwrap().start(),
                c.get(1).unwrap().as_str().parse().unwrap_or(0),
                c.get(2).unwrap().as_str().parse().unwrap_or(0),
            )
        })
        .collect();

    let mut segs = Vec::new();
    for m in re_day.captures_iter(t) {
        let whole = m.get(0).unwrap();
        let mut wk: Option<(u32, u32)> = None;
        for (pos, a, b) in &weeks {
            if *pos < whole.start() { wk = Some((*a, *b)); }
        }
        let periods: Vec<u32> = re_num
            .find_iter(m.get(2).unwrap().as_str())
            .filter_map(|x| x.as_str().parse().ok())
            .collect();
        segs.push(Seg {
            week_from: wk.map(|w| w.0),
            week_to: wk.map(|w| w.1),
            day: day_map(m.get(1).unwrap().as_str()).to_string(),
            periods,
            parity: m.get(3).map(|x| x.as_str().to_string()),
        });
    }
    (segs, room)
}

pub fn parse_courses(html: &str) -> Vec<Course> {
    let doc = Html::parse_document(html);
    let sel_item = Selector::parse("div.cS_item").unwrap();
    let sel_li = Selector::parse("li").unwrap();
    let sel_ul = Selector::parse("ul.cs_item_info").unwrap();
    let re_name = Regex::new(r"^\s*(.*?)\s*[（(]([^)）]*)[)）]\s*$").unwrap();
    let re_digits = Regex::new(r"\d+").unwrap();

    let mut out = Vec::new();
    for item in doc.select(&sel_item) {
        let ul = match item.select(&sel_ul).next() {
            Some(u) => u,
            None => continue,
        };
        let attr = |n: &str| ul.value().attr(n).map(|s| s.to_string());
        let mut fields: std::collections::HashMap<String, String> = Default::default();
        let mut action = String::new();
        let mut capacity = None;
        let mut enrolled = None;
        for li in item.select(&sel_li) {
            let cls = li.value().attr("class").unwrap_or("");
            let key = norm_class(cls.split_whitespace().next().unwrap_or(""));
            let text = clean(&li.text().collect::<Vec<_>>().join(" "));
            if key == "c_subscribe" {
                let nums: Vec<u32> = re_digits
                    .find_iter(&text)
                    .filter_map(|m| m.as_str().parse().ok())
                    .collect();
                if nums.len() >= 2 { capacity = Some(nums[0]); enrolled = Some(nums[1]); }
            }
            if key == "c_select" || key == "c_selectcount" {
                if let Some(inp) = li.select(&Selector::parse("input").unwrap()).next() {
                    action = inp.value().attr("value").unwrap_or("").to_string();
                } else if !text.is_empty() && action.is_empty() {
                    action = text.clone();
                }
            }
            if !key.is_empty() { fields.entry(key).or_insert(text); }
        }
        let raw_name = match fields.get("c_name") {
            Some(n) if !n.is_empty() => n.clone(),
            _ => continue,
        };
        let (name, code) = match re_name.captures(&raw_name) {
            Some(c) => (c.get(1).unwrap().as_str().to_string(), Some(c.get(2).unwrap().as_str().to_string())),
            None => (raw_name.clone(), None),
        };
        let time_raw = fields.get("c_time").cloned().unwrap_or_default();
        let (segs, room) = parse_time(&time_raw);
        let select_count = fields
            .get("c_selectcount")
            .and_then(|s| re_digits.find(s))
            .and_then(|m| m.as_str().parse().ok());
        out.push(Course {
            num: fields.get("c_num").cloned().unwrap_or_default(),
            name,
            code,
            cat: fields.get("c_cat").cloned().unwrap_or_default(),
            credit: fields.get("c_credit").cloned().unwrap_or_default(),
            teacher: fields.get("c_teacher").cloned().unwrap_or_default(),
            time_raw,
            room,
            remark: fields.get("c_college").or_else(|| fields.get("c_remark")).cloned().unwrap_or_default(),
            exam_time: fields.get("c_examtime").cloned().unwrap_or_default(),
            capacity,
            enrolled,
            select_count,
            action,
            course_id: attr("courseid"),
            lesson_id: attr("lessonid"),
            course_status: attr("coursestatus"),
            segs,
        });
    }
    out
}

fn seg_label(s: &Seg) -> String {
    let wk = match (s.week_from, s.week_to) {
        (Some(a), Some(b)) if a == b => format!("{a}周"),
        (Some(a), Some(b)) => format!("{a}-{b}周"),
        _ => "周次未知".to_string(),
    };
    let day = match s.day.as_str() {
        "mon" => "周一", "tue" => "周二", "wed" => "周三", "thu" => "周四",
        "fri" => "周五", "sat" => "周六", "sun" => "周日", _ => "?",
    };
    let per: Vec<String> = s.periods.iter().map(|p| p.to_string()).collect();
    let parity = s.parity.as_deref().map(|p| format!("({p})")).unwrap_or_default();
    format!("{wk} {day} {}节{parity}", per.join("."))
}

/// Definitive markdown dump: meta header, GFM summary table, per-course detail.
pub fn courses_markdown(title: &str, source: &str, fetched: &str, courses: &[Course]) -> String {
    let mut md = format!("# {title}\n\n> source: {source}\n> fetched: {fetched}\n> courses: {}\n\n", courses.len());
    md.push_str("| # | 课程 | 代码 | 类别 | 学分 | 教师 | 时间 | 教室 | 容量/已选 | 状态 |\n");
    md.push_str("|---|------|------|------|------|------|------|------|-----------|------|\n");
    for c in courses {
        let time = c.segs.iter().map(seg_label).collect::<Vec<_>>().join("; ");
        let cap = match (c.capacity, c.enrolled, c.select_count) {
            (Some(a), Some(b), _) => format!("{a}/{b}"),
            (_, _, Some(n)) => format!("已选{n}"),
            _ => "-".to_string(),
        };
        let cells = [
            c.num.clone(),
            c.name.clone(),
            c.code.clone().unwrap_or_default(),
            c.cat.clone(),
            c.credit.clone(),
            c.teacher.clone(),
            if time.is_empty() { c.time_raw.clone() } else { time },
            c.room.clone().unwrap_or_default(),
            cap,
            c.action.clone(),
        ];
        md.push_str(&format!("| {} |\n", cells.iter().map(|x| x.replace('|', "\\|")).collect::<Vec<_>>().join(" | ")));
    }
    md.push_str("\n## 课程明细\n\n");
    for c in courses {
        md.push_str(&format!("### {}. {}{}\n\n", c.num, c.name,
            c.code.as_deref().map(|x| format!(" ({x})")).unwrap_or_default()));
        md.push_str(&format!("- 类别: {} | 学分: {} | 教师: {}\n", c.cat, c.credit, c.teacher));
        if let (Some(a), Some(b)) = (c.capacity, c.enrolled) {
            md.push_str(&format!("- 容量/已选: {a}/{b}\n"));
        }
        if !c.action.is_empty() { md.push_str(&format!("- 状态: {}\n", c.action)); }
        if !c.time_raw.is_empty() { md.push_str(&format!("- 时间原文: {}\n", c.time_raw)); }
        for s in &c.segs { md.push_str(&format!("  - {}\n", seg_label(s))); }
        if let Some(r) = &c.room { md.push_str(&format!("- 教室: {r}\n")); }
        if !c.exam_time.is_empty() { md.push_str(&format!("- 考试: {}\n", c.exam_time)); }
        if !c.remark.is_empty() { md.push_str(&format!("- 备注: {}\n", c.remark)); }
        md.push('\n');
    }
    md
}

pub fn write_dump(out_dir: &Path, stem: &str, title: &str, source: &str, fetched: &str, courses: &[Course]) -> Result<()> {
    std::fs::create_dir_all(out_dir)?;
    let md = courses_markdown(title, source, fetched, courses);
    std::fs::write(out_dir.join(format!("{stem}.md")), md)
        .with_context(|| format!("writing {stem}.md"))?;
    std::fs::write(out_dir.join(format!("{stem}.json")), serde_json::to_string_pretty(courses)?)
        .with_context(|| format!("writing {stem}.json"))?;
    Ok(())
}