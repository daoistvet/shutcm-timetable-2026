//! shutcm-ingest — fully local SHUTCM timetable ingestion tool (Rust, Windows-native).
//! No browser, no CDP, no Chromium; optional LLM assist is OFF by default.
//!
//! Commands:
//!   jwiec            login to jwiec (captcha OCR local), fetch available + selected
//!                    courses, save HTML snapshots + definitive markdown/JSON dumps
//!   dump             parse saved jwiec HTML snapshots offline (no network)
//!   ingest           extract every document under input/ to markdown (data/ingest/)
//!   ocr <image>      test the local captcha OCR on an image file
//!   assist           optional LLM normalization of a markdown dump (--llm on jwiec/dump)

mod captcha;
mod dococr;
mod ingest;
mod jwiec;
mod llm;
mod parse;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "shutcm-ingest", version, about)]
struct Cli {
    /// Repo root (defaults to current directory)
    #[arg(long, global = true)]
    root: Option<PathBuf>,

    /// User-Agent sent to jwiec.shutcm.edu.cn. Priority: this flag >
    /// SHUTCM_USER_AGENT env > shutcm-ingest.conf at the repo root > default.
    /// Keep a real browser string — jwiec serves empty pages to bot tokens.
    #[arg(long, global = true)]
    user_agent: Option<String>,

    #[command(subcommand)]
    cmd: Cmd,
}

/// Resolve the jwiec User-Agent: --user-agent flag > SHUTCM_USER_AGENT env >
/// shutcm-ingest.conf (a `user_agent = "..."` line, or the first bare non-comment
/// line) > jwiec::DEFAULT_UA.
fn resolve_user_agent(cli_ua: Option<&str>, root: &std::path::Path) -> String {
    if let Some(ua) = cli_ua {
        return ua.to_string();
    }
    if let Ok(ua) = std::env::var("SHUTCM_USER_AGENT") {
        let ua = ua.trim();
        if !ua.is_empty() {
            return ua.to_string();
        }
    }
    if let Ok(text) = std::fs::read_to_string(root.join("shutcm-ingest.conf")) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let val = match line.split_once(['=', ':']) {
                Some((k, v)) if k.trim().eq_ignore_ascii_case("user_agent") => v.trim(),
                _ => line,
            };
            let val = val.trim_matches(|c| c == '"' || c == '\'').trim();
            if !val.is_empty() {
                return val.to_string();
            }
        }
    }
    jwiec::DEFAULT_UA.to_string()
}

#[derive(Subcommand)]
enum Cmd {
    /// Login + fetch + dump jwiec course pages (network)
    Jwiec {
        /// After dumping, ask the optional LLM to normalize the selected-course dump
        #[arg(long)]
        llm: bool,
        /// LLM provider id (requires --llm)
        #[arg(long)]
        provider: Option<String>,
    },
    /// Parse saved jwiec HTML snapshots offline (latest under input/jwiec/ unless given)
    Dump {
        #[arg(long)]
        available: Option<PathBuf>,
        #[arg(long)]
        selected: Option<PathBuf>,
        #[arg(long)]
        llm: bool,
        /// LLM provider id (requires --llm)
        #[arg(long)]
        provider: Option<String>,
    },
    /// Extract input/ documents (xls/pdf/html) to markdown under data/ingest/
    Ingest {
        #[arg(long)]
        input: Option<PathBuf>,
    },
    /// Test local captcha OCR on an image
    Ocr { image: PathBuf },
    /// General document OCR (Chinese+English) on an image
    Dococr { image: PathBuf },
}

fn latest_snapshot(dir: &std::path::Path, suffix: &str) -> Option<PathBuf> {
    let mut best: Option<PathBuf> = None;
    for e in std::fs::read_dir(dir).ok()? {
        let p = e.ok()?.path();
        let name = p.file_name()?.to_string_lossy().to_string();
        let newer = best.as_ref().map(|b| name.as_str() > b.file_name().unwrap().to_string_lossy().as_ref()).unwrap_or(true);
        if name.ends_with(suffix) && newer {
            best = Some(p);
        }
    }
    best
}

fn validate_provider(id: Option<&str>) -> Result<()> {
    if let Some(pid) = id {
        let valid = llm::valid_provider_ids();
        if !valid.contains(&pid) {
            anyhow::bail!(
                "unknown provider '{}'; valid ids: {}",
                pid,
                valid.join(", ")
            );
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = cli.root.unwrap_or_else(|| std::env::current_dir().unwrap());
    let root = root.canonicalize().unwrap_or(root);

    match cli.cmd {
        Cmd::Jwiec { llm, provider } => {
            if llm {
                validate_provider(provider.as_deref())?;
            }
            let ua = resolve_user_agent(cli.user_agent.as_deref(), &root);
            eprintln!("[ua] using User-Agent: {}", ua);
            let mut client = jwiec::JwiecClient::new(&root, &ua)?;
            client.ensure_login(&root)?;
            client.fetch_and_dump()?;
            if llm {
                let md = std::fs::read_to_string(root.join("data/jwiec/selected.md"))?;
                let out = llm::assist(provider.as_deref(), "Normalize this personal course list into a weekly timetable table (day x periods, weeks, rooms).", &md)?;
                std::fs::write(root.join("data/jwiec/selected.llm.md"), out)?;
                eprintln!("[llm] wrote data/jwiec/selected.llm.md");
            }
        }
        Cmd::Dump { available, selected, llm, provider } => {
            if llm {
                validate_provider(provider.as_deref())?;
            }
            let snap_dir = root.join("input/jwiec");
            let now = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
            let avail_path = available
                .or_else(|| latest_snapshot(&snap_dir, "_jwiec_courses_available.html"))
                .context("no available-courses snapshot found (input/jwiec/*_jwiec_courses_available.html)")?;
            let sel_path = selected
                .or_else(|| latest_snapshot(&snap_dir, "_jwiec_selected_courses.html"))
                .context("no selected-courses snapshot found (input/jwiec/*_jwiec_selected_courses.html)")?;
            let avail_html = std::fs::read_to_string(&avail_path)?;
            let sel_html = std::fs::read_to_string(&sel_path)?;
            let avail = parse::parse_courses(&avail_html);
            let sel = parse::parse_courses(&sel_html);
            parse::write_dump(&root.join("data/jwiec"), "available",
                "jwiec 可选课程 (available courses)",
                &avail_path.display().to_string(), &now, &avail)?;
            parse::write_dump(&root.join("data/jwiec"), "selected",
                "jwiec 已选课程 (my selected courses)",
                &sel_path.display().to_string(), &now, &sel)?;
            eprintln!("[dump] available={} selected={} -> data/jwiec/*.md|json", avail.len(), sel.len());
            if llm {
                let md = std::fs::read_to_string(root.join("data/jwiec/selected.md"))?;
                let out = llm::assist(provider.as_deref(), "Normalize this personal course list into a weekly timetable table (day x periods, weeks, rooms).", &md)?;
                std::fs::write(root.join("data/jwiec/selected.llm.md"), out)?;
            }
        }
        Cmd::Ingest { input } => {
            let input_dir = input.unwrap_or_else(|| root.join("input"));
            ingest::ingest(&root, &input_dir, &root.join("data/ingest"))?;
        }
        Cmd::Ocr { image } => {
            let bytes = std::fs::read(&image)?;
            let mut ocr = captcha::CaptchaOcr::new(&root)?;
            println!("{}", ocr.classify(&bytes)?);
        }
        Cmd::Dococr { image } => {
            let mut ocr = dococr::DocOcr::new(&root)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            let (lines, _plain) = ocr.ocr_file(&image)?;
            for l in &lines {
                println!("{}", l.text);
                eprintln!("  [score={:.3} box=({},{},{},{})]", l.score, l.box_coords.0, l.box_coords.1, l.box_coords.2, l.box_coords.3);
            }
            if lines.is_empty() {
                eprintln!("[dococr] no text detected");
            }
        }
    }
    Ok(())
}