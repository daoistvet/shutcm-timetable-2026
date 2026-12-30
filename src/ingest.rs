//! input/ document ingestion -> markdown dumps under data/ingest/.
//! XLS/XLSX via calamine, PDF text via pdf-extract, HTML tables via scraper
//! (rowspan/colspan resolved), jwiec course HTML via crate::parse.
//! Image OCR (Chinese+English) is staged: see docs/inbox.md.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use calamine::{Reader, Data};
use scraper::{Html, Selector};
use serde::Serialize;

#[derive(Serialize)]
struct ManifestEntry {
    input: String,
    output: String,
    kind: String,
    status: String,
    note: String,
}

fn gfm_escape(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ").replace('\r', "")
}

pub fn gfm_table(headers: &[String], rows: &[Vec<String>]) -> String {
    let mut md = format!("| {} |\n", headers.iter().map(|h| gfm_escape(h)).collect::<Vec<_>>().join(" | "));
    md.push_str(&format!("|{}|\n", vec!["---"; headers.len().max(1)].join("|")));
    for r in rows {
        let mut cells = r.clone();
        cells.resize(headers.len().max(1), String::new());
        md.push_str(&format!("| {} |\n", cells.iter().map(|c| gfm_escape(c)).collect::<Vec<_>>().join(" | ")));
    }
    md
}

fn cell_str(d: &Data) -> String {
    match d {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if *f == f.trunc() { format!("{}", *f as i64) } else { format!("{f}") }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => format!("{dt}"),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("#ERR {e:?}"),
    }
}

fn xls_markdown(path: &Path) -> Result<String> {
    let mut wb = calamine::open_workbook_auto(path)
        .with_context(|| format!("opening workbook {}", path.display()))?;
    let names = wb.sheet_names().to_vec();
    let mut md = format!("# {}\n\n> kind: excel | sheets: {}\n\n", path.file_name().unwrap().to_string_lossy(), names.len());
    for name in names {
        md.push_str(&format!("## sheet: {name}\n\n"));
        if let Ok(range) = wb.worksheet_range(&name) {
            let rows: Vec<Vec<String>> = range.rows().map(|r| r.iter().map(cell_str).collect()).collect();
            if rows.is_empty() {
                md.push_str("(empty)\n\n");
                continue;
            }
            let width = rows.iter().map(|r| r.len()).max().unwrap_or(0);
            let headers: Vec<String> = (0..width).map(|i| format!("col{}", i + 1)).collect();
            md.push_str(&gfm_table(&headers, &rows));
            md.push('\n');
        }
    }
    Ok(md)
}

fn pdf_markdown(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path)?;
    // pdf-extract 0.7 asserts on non-Identity-H CMaps (some Chinese PDFs);
    // catch the panic so one bad file doesn't abort the whole ingest run.
    let text = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        pdf_extract::extract_text_from_mem(&bytes)
    }))
    .map_err(|_| anyhow::anyhow!("pdf-extract panicked (unsupported CMap/font)"))?
    .with_context(|| format!("extracting PDF text {}", path.display()))?;
    Ok(format!("# {}\n\n> kind: pdf (text layer; coordinate-grid parsing stays in scripts/build.py)\n\n```text\n{text}\n```\n",
        path.file_name().unwrap().to_string_lossy()))
}

/// HTML <table> -> grid with rowspan/colspan expanded -> GFM.
fn html_tables_markdown(doc: &Html) -> String {
    let sel_table = Selector::parse("table").unwrap();
    let sel_tr = Selector::parse("tr").unwrap();
    let sel_cell = Selector::parse("td, th").unwrap();
    let mut md = String::new();
    for (ti, table) in doc.select(&sel_table).enumerate() {
        let mut grid: Vec<Vec<Option<String>>> = Vec::new();
        for tr in table.select(&sel_tr) {
            let mut ri = grid.len();
            if grid.len() <= ri { grid.resize(ri + 1, Vec::new()); }
            let mut ci = 0usize;
            for cell in tr.select(&sel_cell) {
                while grid[ri].get(ci).map(|c| c.is_some()).unwrap_or(false) { ci += 1; }
                let text = crate::parse::clean_pub(&cell.text().collect::<Vec<_>>().join(" "));
                let rowspan: usize = cell.value().attr("rowspan").and_then(|v| v.parse().ok()).unwrap_or(1).max(1);
                let colspan: usize = cell.value().attr("colspan").and_then(|v| v.parse().ok()).unwrap_or(1).max(1);
                for dr in 0..rowspan {
                    let r = ri + dr;
                    if grid.len() <= r { grid.resize(r + 1, Vec::new()); }
                    for dc in 0..colspan {
                        let c = ci + dc;
                        if grid[r].len() <= c { grid[r].resize(c + 1, None); }
                        grid[r][c] = Some(if dr == 0 && dc == 0 { text.clone() } else { String::new() });
                    }
                }
                ci += colspan;
            }
            ri += 1;
        }
        let width = grid.iter().map(|r| r.len()).max().unwrap_or(0);
        if width == 0 { continue; }
        let rows: Vec<Vec<String>> = grid.iter()
            .map(|r| (0..width).map(|i| r.get(i).cloned().flatten().unwrap_or_default()).collect())
            .collect();
        let headers = rows.first().cloned().unwrap_or_default();
        let body = if rows.len() > 1 { &rows[1..] } else { &[] };
        md.push_str(&format!("### table {}\n\n", ti + 1));
        md.push_str(&gfm_table(&headers, body));
        md.push('\n');
    }
    md
}

fn html_markdown(path: &Path, html: &str) -> String {
    let name = path.file_name().unwrap().to_string_lossy();
    let courses = crate::parse::parse_courses(html);
    if !courses.is_empty() {
        return crate::parse::courses_markdown(
            &format!("{name} (jwiec course list)"),
            &path.display().to_string(),
            "offline snapshot",
            &courses,
        );
    }
    let doc = Html::parse_document(html);
    let mut md = format!("# {name}\n\n> kind: html\n\n");
    let tables = html_tables_markdown(&doc);
    if !tables.is_empty() { md.push_str(&tables); }
    let sel = Selector::parse("h1, h2, h3, h4, p, li").unwrap();
    let mut text = String::new();
    for el in doc.select(&sel) {
        let t = crate::parse::clean_pub(&el.text().collect::<Vec<_>>().join(" "));
        if !t.is_empty() { text.push_str(&format!("- {t}\n")); }
    }
    if !text.is_empty() { md.push_str("## text\n\n"); md.push_str(&text); }
    md
}

/// Attempt OCR on an image file. Returns (markdown, ocr_succeeded).
fn image_ocr_markdown(path: &Path, root: &Path) -> Result<(String, bool)> {
    let name = path.file_name().unwrap().to_string_lossy();
    match crate::dococr::DocOcr::new(root) {
        Ok(mut ocr) => {
            match ocr.ocr_file(path) {
                Ok((lines, plain)) if !lines.is_empty() => {
                    let mut md = format!("# {name}\n\n> kind: image | ocr: true\n\n");
                    md.push_str("```text\n");
                    md.push_str(&plain);
                    md.push_str("\n```\n");
                    Ok((md, true))
                }
                Ok(_) => {
                    // No text detected — still counts as OCR ran but found nothing
                    let md = format!("# {name}\n\n> kind: image | ocr: true (no text detected)\n\n");
                    Ok((md, true))
                }
                Err(e) => {
                    let md = format!("# {name}\n\n> kind: image | OCR pending (error: {e})\n\n");
                    Ok((md, false))
                }
            }
        }
        Err(_) => {
            let md = format!("# {name}\n\n> kind: image | OCR pending\n\n");
            Ok((md, false))
        }
    }
}

pub fn ingest(root: &Path, input_dir: &Path, out_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(out_dir)?;
    let mut manifest: Vec<ManifestEntry> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    fn walk(dir: &Path, acc: &mut Vec<PathBuf>) -> Result<()> {
        for e in std::fs::read_dir(dir)? {
            let p = e?.path();
            if p.is_dir() { walk(&p, acc)?; } else { acc.push(p); }
        }
        Ok(())
    }
    walk(input_dir, &mut files)?;
    files.sort();
    for path in files {
        let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        let stem = path.file_name().unwrap().to_string_lossy().replace(['/', '\\'], "_");
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let out_name = format!("{stem}.md");
        let out_path = out_dir.join(&out_name);
        let (kind, status, note, content) = match ext.as_str() {
            "xls" | "xlsx" | "xlsm" => match xls_markdown(&path) {
                Ok(md) => ("excel".into(), "ok".into(), String::new(), md),
                Err(e) => ("excel".into(), "error".into(), format!("{e:#}"), String::new()),
            },
            "pdf" => match pdf_markdown(&path) {
                Ok(md) => ("pdf".into(), "ok".into(), "text layer only".into(), md),
                Err(e) => ("pdf".into(), "error".into(), format!("{e:#}"), String::new()),
            },
            "html" | "htm" => {
                let html = std::fs::read_to_string(&path).unwrap_or_default();
                ("html".into(), "ok".into(), String::new(), html_markdown(&path, &html))
            }
            "png" | "jpg" | "jpeg" | "bmp" | "gif" => {
                match image_ocr_markdown(&path, root) {
                    Ok((md, ocr_ok)) => {
                        if ocr_ok {
                            ("image".into(), "ok".into(), "ocr: true".into(), md)
                        } else {
                            ("image".into(), "pending-ocr".into(),
                             "Chinese+English OCR staged (RapidOCR-class ONNX models); see docs/inbox.md".into(),
                             md)
                        }
                    }
                    Err(_) => {
                        ("image".into(), "pending-ocr".into(),
                         "Chinese+English OCR staged (RapidOCR-class ONNX models); see docs/inbox.md".into(),
                         format!("# {}\n\n> kind: image | OCR pending\n", path.file_name().unwrap().to_string_lossy()))
                    }
                }
            }
            _ => continue,
        };
        if !content.is_empty() {
            std::fs::write(&out_path, content)?;
        }
        eprintln!("[ingest] {rel} -> {kind} ({status})");
        manifest.push(ManifestEntry {
            input: rel,
            output: format!("data/ingest/{out_name}"),
            kind,
            status,
            note,
        });
    }
    std::fs::write(out_dir.join("manifest.json"), serde_json::to_string_pretty(&manifest)?)?;
    eprintln!("[ingest] {} files -> {}", manifest.len(), out_dir.display());
    Ok(())
}