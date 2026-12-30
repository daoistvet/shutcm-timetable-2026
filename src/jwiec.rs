//! jwiec.shutcm.edu.cn client: pure HTTP session (no browser, no CDP).
//! Login contract discovered from js/login.js (2026-12-30):
//!   GET  /login.html                                (session cookie)
//!   GET  /UserJson/pictureCheckCodeLogin.action       (captcha image)
//!   POST /UserJson/loginAction.action                 (form: username, password,
//!        enterCode, loginApplyState=studentOffice, rememberPassword)
//!   JSON response: success/msg; msg=="0" -> wrong captcha (retry),
//!   "errorUserOrPwd" / "disabled" / "online" -> fatal.
//! Course pages:
//!   /courseselectionclient/student/findselectCourseAction.action      (available)
//!   /courseselectionclient/student/studentSelectedCourseAction.action (selected)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use reqwest::blocking::Client;
use reqwest::cookie::{CookieStore, Jar};
use reqwest::Url;

// The server degrades pages to empty placeholders for UAs carrying non-browser
// tokens (verified live: "shutcm-ingest/0.1" suffix -> c_result None list).
// Override at runtime via --user-agent / SHUTCM_USER_AGENT / shutcm-ingest.conf
// (see main.rs resolve_user_agent); keep it a real browser string.
pub const DEFAULT_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

use crate::captcha::CaptchaOcr;
use crate::parse;

pub const BASE: &str = "https://jwiec.shutcm.edu.cn";
const AVAILABLE_PATH: &str = "/courseselectionclient/student/findselectCourseAction.action";
const SELECTED_PATH: &str = "/courseselectionclient/student/studentSelectedCourseAction.action";

pub struct Credentials {
    pub username: String,
    pub password: String,
}

/// Read .qoder/wiki/credentials.md ("Username: …" / "Password: …");
/// env JWIEC_USERNAME / JWIEC_PASSWORD override. Never logged.
pub fn read_credentials(root: &Path) -> Result<Credentials> {
    let mut username = std::env::var("JWIEC_USERNAME").ok();
    let mut password = std::env::var("JWIEC_PASSWORD").ok();
    let path = root.join(".qoder/wiki/credentials.md");
    if let Ok(text) = std::fs::read_to_string(&path) {
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("Username:") {
                username = username.or_else(|| Some(v.trim().to_string()));
            } else if let Some(v) = line.strip_prefix("Password:") {
                password = password.or_else(|| Some(v.trim().to_string()));
            }
        }
    }
    Ok(Credentials {
        username: username.with_context(|| format!("no username ({} or JWIEC_USERNAME)", path.display()))?,
        password: password.with_context(|| format!("no password ({} or JWIEC_PASSWORD)", path.display()))?,
    })
}

pub struct JwiecClient {
    client: Client,
    jar: Arc<Jar>,
    base: Url,
    root: PathBuf,
    ua: String,
    /// Timestamp of the last outbound jwiec request (owner rule 2026-12-31:
    /// jwiec blocks clients whose requests arrive faster than every 11 s).
    last_req: std::cell::RefCell<Option<std::time::Instant>>,
}

impl JwiecClient {
    pub fn new(root: &Path, ua: &str) -> Result<Self> {
        let jar = Arc::new(Jar::default());
        let client = Client::builder()
            .cookie_provider(jar.clone())
            .user_agent(ua)
            .timeout(Duration::from_secs(40))
            .build()?;
        let base = Url::parse(BASE)?;
        let me = Self { client, jar, base, root: root.to_path_buf(), ua: ua.to_string(), last_req: std::cell::RefCell::new(None) };
        me.load_cookies();
        Ok(me)
    }

    fn cookie_file(&self) -> PathBuf {
        self.root.join("data/jwiec/cookies.txt")
    }

    fn load_cookies(&self) {
        if let Ok(s) = std::fs::read_to_string(self.cookie_file()) {
            if !s.trim().is_empty() {
                self.jar.add_cookie_str(s.trim(), &self.base);
            }
        }
    }

    fn save_cookies(&self) -> Result<()> {
        if let Some(h) = self.jar.cookies(&self.base) {
            let p = self.cookie_file();
            std::fs::create_dir_all(p.parent().unwrap())?;
            std::fs::write(&p, h.to_str().unwrap_or(""))?;
        }
        Ok(())
    }

    /// Drop persisted cookies and rebuild the HTTP client. A captcha issued
    /// against a stale session cookie belongs to a previous request, so login
    /// always starts from a clean session (owner rule 2026-12-30).
    fn new_session(&mut self) -> Result<()> {
        let jar = Arc::new(Jar::default());
        self.client = Client::builder()
            .cookie_provider(jar.clone())
            .user_agent(self.ua.as_str())
            .timeout(Duration::from_secs(40))
            .build()?;
        self.jar = jar;
        Ok(())
    }

    /// Minimum spacing between ANY two requests to jwiec.shutcm.edu.cn —
    /// faster polling gets the client blocked by the server (owner rule
    /// 2026-12-31). Every request path calls this first and sleeps the
    /// remainder of the gap since the previous request.
    const MIN_REQ_GAP: Duration = Duration::from_secs(11);

    fn throttle(&self) {
        if let Some(prev) = *self.last_req.borrow() {
            let elapsed = prev.elapsed();
            if elapsed < Self::MIN_REQ_GAP {
                let wait = Self::MIN_REQ_GAP - elapsed;
                eprintln!("[throttle] jwiec 11s rule: waiting {:.1}s", wait.as_secs_f64());
                std::thread::sleep(wait);
            }
        }
        self.last_req.replace(Some(std::time::Instant::now()));
    }

    fn get(&self, path: &str) -> Result<String> {
        let url = format!("{BASE}{path}");
        self.throttle();
        let resp = self.client.get(&url).send().with_context(|| format!("GET {url}"))?;
        Ok(resp.text()?)
    }

    fn get_bytes(&self, url: &str) -> Result<Vec<u8>> {
        self.throttle();
        let resp = self.client.get(url).send().with_context(|| format!("GET {url}"))?;
        Ok(resp.bytes()?.to_vec())
    }

    /// True if the persisted session still works.
    pub fn session_alive(&self) -> bool {
        match self.get(SELECTED_PATH) {
            Ok(html) => html.contains("cs_item_info") || html.contains("已选课程"),
            Err(_) => false,
        }
    }

    pub fn login(&mut self, cred: &Credentials, ocr: &mut CaptchaOcr) -> Result<()> {
        self.new_session()?;
        self.get("/login.html").context("fetching login page")?;
        // The first captcha image served can be left over from a previous
        // session/request: discard it, then always solve a freshly refreshed
        // one (equivalent of clicking 看不清,换一张 before typing).
        let ts0 = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        let _ = self.get_bytes(&format!("{BASE}/UserJson/pictureCheckCodeLogin.action?d={ts0}"));
        for attempt in 1..=8 {
            let ts = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
            let captcha = self.get_bytes(&format!("{BASE}/UserJson/pictureCheckCodeLogin.action?d={ts}"))?;
            let dbg = self.root.join("_scratch");
            let _ = std::fs::create_dir_all(&dbg);
            let _ = std::fs::write(dbg.join(format!("_captcha_attempt{attempt}.png")), &captcha);
            let code = ocr.classify(&captcha).context("captcha OCR")?;
            eprintln!("[login] attempt {attempt}: captcha OCR = {code:?}");
            self.throttle();
            let resp = self
                .client
                .post(format!("{BASE}/UserJson/loginAction.action"))
                .form(&[
                    ("username", cred.username.as_str()),
                    ("password", cred.password.as_str()),
                    ("enterCode", code.as_str()),
                    ("loginApplyState", "studentOffice"),
                    ("rememberPassword", "0"),
                ])
                .send()
                .context("POST loginAction")?;
            let body = resp.text()?;
            let v: serde_json::Value = serde_json::from_str(&body)
                .with_context(|| format!("login response not JSON: {}", &body[..body.len().min(200)]))?;
            let msg = v.get("msg").and_then(|m| m.as_str()).unwrap_or("");
            if msg == "0" {
                eprintln!("[login] wrong captcha, retrying");
                continue;
            }
            if msg == "errorUserOrPwd" { bail!("login failed: wrong username/password"); }
            if msg == "disabled" { bail!("login failed: account disabled"); }
            if msg == "online" { bail!("login failed: account already online elsewhere (one session per account)"); }
            let ok = v.get("success").and_then(|s| s.as_bool()).unwrap_or(false)
                || msg.contains("studentOffice");
            if ok {
                eprintln!("[login] success");
                self.save_cookies()?;
                return Ok(());
            }
            bail!("login failed: unexpected response msg={msg:?} body={}", &body[..body.len().min(400)]);
        }
        bail!("login failed: captcha not solved in 8 attempts")
    }

    /// Ensure logged in (reuse persisted cookies when possible).
    pub fn ensure_login(&mut self, root: &Path) -> Result<()> {
        if self.session_alive() {
            eprintln!("[login] reusing persisted session");
            return Ok(());
        }
        let cred = read_credentials(root)?;
        let mut ocr = CaptchaOcr::new(root)?;
        self.login(&cred, &mut ocr)
    }

    /// The available-courses page ships an empty list plus a jquery.tmpl template;
    /// the real list comes from POST searchCourseViewAction.action (the 刷新/Flash
    /// button), which only works after the portal init action has seeded the
    /// session (verified live 2026-12-30: without it every field is null).
    /// The seeding occasionally does not stick (observed 2026-12-30 evening:
    /// success=false, message=null) — so retry POST + re-seed a few times.
    /// The JSON is rendered back into the template's cS_item HTML so the same
    /// parser handles live and saved pages.
    fn load_available_list(&self, html: &str) -> Result<String> {
        if !parse::parse_courses(html).is_empty() {
            return Ok(html.to_string());
        }
        let re_ct = regex::Regex::new(r#"courseTimeId=["']?(\d+)"#)?;
        let ct = re_ct.captures(html).map(|c| c[1].to_string())
            .context("no courseTimeId attribute on available page")?;
        let mut last_err = String::from("no attempt made");
        for attempt in 1..=3 {
            self.throttle();
            let resp = self
                .client
                .post(format!("{BASE}/courseselectionclient/student/searchCourseViewAction.action"))
                .form(&[("courseTimeId", ct.as_str()), ("query", " "), ("pageNo", "1"), ("pageSize", "500")])
                .send()
                .context("POST searchCourseViewAction")?;
            let v: serde_json::Value = resp.json().context("searchCourseView response not JSON")?;
            if v.get("success").and_then(|s| s.as_bool()) == Some(true) {
                let list = v.get("courseViewList").and_then(|l| l.as_array()).cloned().unwrap_or_default();
                if !list.is_empty() {
                    eprintln!("[available] list loaded via POST searchCourseViewAction: {} courses", list.len());
                    return Ok(render_course_view(&list));
                }
                last_err = "success=true but empty courseViewList".to_string();
            } else {
                last_err = format!("success=false message={:?}", v.get("message"));
            }
            eprintln!("[available] attempt {attempt} failed ({last_err}); re-seeding portal session");
            self.portal_init()?;
        }
        bail!("searchCourseViewAction failed after 3 attempts (last: {last_err})")
    }

    /// GET /portalJson/initPortalPageAction.action — seeds the session context
    /// searchCourseViewAction requires. Response content is not documented; a
    /// non-success status is the only hard failure. Returns the body length so
    /// callers can log whether the server actually answered.
    fn portal_init(&self) -> Result<usize> {
        self.throttle();
        let url = format!("{BASE}/portalJson/initPortalPageAction.action");
        let resp = self.client.get(&url).send().with_context(|| format!("GET {url}"))?;
        let status = resp.status();
        let body = resp.text().context("portal init body")?;
        if !status.is_success() {
            bail!("portal init HTTP {status}");
        }
        Ok(body.len())
    }

    /// Fetch both course pages, save dated HTML snapshots under input/jwiec/,
    /// parse and write definitive markdown + JSON under data/jwiec/.
    pub fn fetch_and_dump(&self) -> Result<()> {
        let date = chrono::Local::now().format("%Y%m%d").to_string();
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
        let snap_dir = self.root.join("input/jwiec");
        std::fs::create_dir_all(&snap_dir)?;

        let selected_html = self.get(SELECTED_PATH).context("fetching selected courses")?;
        let selected = parse::parse_courses(&selected_html);
        if selected.is_empty() {
            bail!("selected-courses page parsed 0 courses (degraded session/UA?); keeping previous snapshots and dumps");
        }
        let selected_snap = snap_dir.join(format!("{date}_jwiec_selected_courses.html"));
        std::fs::write(&selected_snap, &selected_html)?;
        parse::write_dump(&self.root.join("data/jwiec"), "selected",
            "jwiec 已选课程 (my selected courses)",
            &format!("{BASE}{SELECTED_PATH}"), &now, &selected)?;
        eprintln!("[dump] selected: {} courses -> data/jwiec/selected.md", selected.len());

        let available_raw = self.get(AVAILABLE_PATH).context("fetching available courses")?;
        // seeds the session context the list action requires
        let init_len = self.portal_init().context("portal init before course list")?;
        eprintln!("[available] portal init ok ({} bytes)", init_len);
        let available_html = match self.load_available_list(&available_raw) {
            Ok(h) => h,
            Err(e) => {
                // Never clobber the previous good available dump on a transient
                // server-side seeding failure — selected was already refreshed.
                eprintln!("[available] fetch failed: {e:#}");
                if available_raw.contains("无选课课程") {
                    eprintln!("[available] NOTE: the jwiec page itself shows 无选课课程 — the current selection round");
                    eprintln!("[available] offers no courses to select right now (server-side state, not a client bug).");
                    eprintln!("[available] Re-run `jwiec` when the round's course pool opens (window ends 2027-01-01 14:00).");
                }
                eprintln!("[available] keeping previous snapshots and dumps; selected data above IS updated.");
                return Ok(());
            }
        };
        let available_snap = snap_dir.join(format!("{date}_jwiec_courses_available.html"));
        std::fs::write(&available_snap, &available_html)?;
        let available = parse::parse_courses(&available_html);
        parse::write_dump(&self.root.join("data/jwiec"), "available",
            "jwiec 可选课程 (available courses)",
            &format!("{BASE}{AVAILABLE_PATH}"), &now, &available)?;
        eprintln!("[dump] available: {} courses -> data/jwiec/available.md", available.len());
        Ok(())
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn jstr(v: &serde_json::Value, k: &str) -> String {
    match v.get(k) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// Render searchCourseViewAction JSON into the page's jquery.tmpl structure
/// (#courseViewistTmpl): div.cS_item > ul.cs_item_info > li.c_* so parse_courses
/// treats live JSON and saved SingleFile HTML identically.
fn render_course_view(list: &[serde_json::Value]) -> String {
    let mut out = String::from("<div id=\"selectCourseList\">\n");
    for (i, c) in list.iter().enumerate() {
        let status = jstr(c, "courseStatus");
        out.push_str(&format!(
            "<div class=\"cS_item{}\">\n<ul class=\"cs_item_info\" courseStatus=\"{}\" courseId=\"{}\" lessonId=\"{}\">\n",
            if i % 2 == 0 { " two" } else { "" },
            esc(&status), esc(&jstr(c, "courseId")), esc(&jstr(c, "lessonId"))
        ));
        out.push_str(&format!("<li class=\"c_num\">{}</li>\n", esc(&jstr(c, "selectIndex"))));
        out.push_str(&format!("<li class=\"c_name\"><b>{}</b>({})</li>\n",
            esc(&jstr(c, "courseName")), esc(&jstr(c, "courseId"))));
        out.push_str(&format!("<li class=\"c_cat\">{}</li>\n", esc(&jstr(c, "courseTypeName"))));
        out.push_str(&format!("<li class=\"c_credit\">{}</li>\n", esc(&jstr(c, "credit"))));
        out.push_str(&format!("<li class=\"c_teacher\">{}</li>\n", esc(&jstr(c, "teacherName"))));
        out.push_str(&format!("<li class=\"c_time\">{}</li>\n", esc(&jstr(c, "classTime"))));
        out.push_str(&format!("<li class=\"c_college\">{}</li>\n", esc(&jstr(c, "scheduleRemark"))));
        out.push_str(&format!(
            "<li class=\"c_subscribe\"><em class=\"num_green\">{}</em> <em class=\"num_black\">/{}</em></li>\n",
            esc(&jstr(c, "selectNum")), esc(&jstr(c, "courseNum"))
        ));
        let select = match status.as_str() {
            "1" => "<li class=\"c_select\">Full</li>\n".to_string(),
            "3" => "<li class=\"c_select\">Selected</li>\n".to_string(),
            _ => format!("<li class=\"c_select\"><input type=\"submit\" value=\"Select\" /></li>\n"),
        };
        out.push_str(&select);
        out.push_str("</ul>\n</div>\n");
    }
    out.push_str("</div>\n");
    out
}