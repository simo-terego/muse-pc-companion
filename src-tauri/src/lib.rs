//! Muse PC Companion — Rust core.
//!
//! Security model: the frontend can only call the fixed commands below.
//! There is no free-form shell command. Start/stop runs only the two
//! pre-existing LAMSA scripts, URLs are allowlisted to muse.ai and
//! localhost previews, and the remote Muse window has no IPC capability.

use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use tauri::Manager;

struct ProjectDef {
    id: &'static str,
    name: &'static str,
    folder: &'static str,
    ports: &'static [u16],
    preview: Option<&'static str>,
    start_script: Option<&'static str>,
    stop_script: Option<&'static str>,
    logs: &'static [&'static str],
}

/// Edit folders/ports here to match the PC. Folders are relative to $HOME.
const PROJECTS: &[ProjectDef] = &[
    ProjectDef {
        id: "lamsa",
        name: "لمسة — LAMSA",
        folder: "medusa-3d-store",
        ports: &[8000, 9000],
        preview: Some("http://localhost:8000/ma"),
        start_script: Some("start-medusa-3d.sh"),
        stop_script: Some("stop-medusa-3d.sh"),
        logs: &["/tmp/medusa-backend.log", "/tmp/medusa-storefront.log"],
    },
    ProjectDef {
        id: "marketplace",
        name: "Marketplace",
        folder: "marketplace",
        ports: &[8000],
        preview: Some("http://localhost:8000"),
        start_script: None,
        stop_script: None,
        logs: &[],
    },
    ProjectDef {
        id: "jemlalens",
        name: "JemlaLens",
        folder: "jemlalens",
        ports: &[8003],
        preview: Some("http://localhost:8003"),
        start_script: None,
        stop_script: None,
        logs: &[],
    },
    ProjectDef {
        id: "squidlux",
        name: "Squidlux",
        folder: "services-store",
        ports: &[],
        preview: None,
        start_script: None,
        stop_script: None,
        logs: &[],
    },
];

const ACTIONS: &[&str] = &["start", "stop", "open_folder", "open_preview"];

fn home_dir() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

fn project(id: &str) -> Result<&'static ProjectDef, String> {
    PROJECTS.iter().find(|p| p.id == id).ok_or_else(|| format!("unknown project: {id}"))
}

fn validate_action(id: &str, action: &str) -> Result<&'static ProjectDef, String> {
    if !ACTIONS.contains(&action) {
        return Err(format!("action not allowed: {action}"));
    }
    let def = project(id)?;
    match action {
        "start" if def.start_script.is_none() => Err("no start script for this project".into()),
        "stop" if def.stop_script.is_none() => Err("no stop script for this project".into()),
        "open_preview" if def.preview.is_none() => Err("no preview for this project".into()),
        _ => Ok(def),
    }
}

/// Only muse.ai and local previews may ever be opened.
fn url_allowed(url: &str) -> bool {
    url == "https://muse.ai"
        || url.starts_with("https://muse.ai/")
        || url.starts_with("http://localhost:")
        || url.starts_with("http://127.0.0.1:")
}

fn port_open(port: u16) -> bool {
    let addr = format!("127.0.0.1:{port}");
    match addr.to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(a) => TcpStream::connect_timeout(&a, Duration::from_millis(150)).is_ok(),
            None => false,
        },
        Err(_) => false,
    }
}

fn git_output(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn tail_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}

fn read_tail(path: &Path, max_bytes: u64, lines: usize) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    if len > max_bytes {
        file.seek(SeekFrom::Start(len - max_bytes)).ok()?;
    }
    let mut buf = String::new();
    file.read_to_string(&mut buf).ok()?;
    Some(tail_lines(&buf, lines))
}

#[derive(Serialize)]
struct PortStatus {
    port: u16,
    open: bool,
}

#[derive(Serialize)]
struct ProjectStatus {
    id: String,
    name: String,
    folder: String,
    exists: bool,
    ports: Vec<PortStatus>,
    preview_url: Option<String>,
    git_branch: Option<String>,
    git_changes: Option<usize>,
    has_start: bool,
    has_stop: bool,
}

#[tauri::command]
async fn list_projects() -> Vec<ProjectStatus> {
    // Git/port checks must never block the UI thread (v0.1 froze on a
    // memory-pressured PC because sync commands run on the main thread).
    tauri::async_runtime::spawn_blocking(list_projects_blocking)
        .await
        .unwrap_or_default()
}

fn list_projects_blocking() -> Vec<ProjectStatus> {
    let home = home_dir();
    PROJECTS
        .iter()
        .map(|def| {
            let dir = home.join(def.folder);
            let exists = dir.is_dir();
            let (git_branch, git_changes) = if exists {
                (
                    git_output(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]),
                    git_output(&dir, &["status", "--porcelain"])
                        .map(|s| if s.is_empty() { 0 } else { s.lines().count() }),
                )
            } else {
                (None, None)
            };
            ProjectStatus {
                id: def.id.to_string(),
                name: def.name.to_string(),
                folder: dir.display().to_string(),
                exists,
                ports: def.ports.iter().map(|&port| PortStatus { port, open: port_open(port) }).collect(),
                preview_url: def.preview.map(str::to_string),
                git_branch,
                git_changes,
                has_start: def.start_script.is_some(),
                has_stop: def.stop_script.is_some(),
            }
        })
        .collect()
}

#[derive(Serialize)]
struct SystemInfo {
    hostname: String,
    os: String,
    arch: String,
    session: String,
    uptime_hours: f64,
    mem_total_mb: u64,
    mem_available_mb: u64,
}

fn meminfo_mb(key: &str) -> u64 {
    let Ok(text) = std::fs::read_to_string("/proc/meminfo") else { return 0 };
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let kb: u64 = rest.trim().trim_end_matches("kB").trim().parse().unwrap_or(0);
            return kb / 1024;
        }
    }
    0
}

#[tauri::command]
fn system_info() -> SystemInfo {
    let hostname = std::fs::read_to_string("/etc/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "pc".into());
    let os = std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|l| l.strip_prefix("PRETTY_NAME="))
                .map(|v| v.trim_matches('"').to_string())
        })
        .unwrap_or_else(|| std::env::consts::OS.to_string());
    let uptime_hours = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()))
        .map(|secs| (secs / 3600.0 * 10.0).round() / 10.0)
        .unwrap_or(0.0);
    SystemInfo {
        hostname,
        os,
        arch: std::env::consts::ARCH.to_string(),
        session: std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into()),
        uptime_hours,
        mem_total_mb: meminfo_mb("MemTotal:"),
        mem_available_mb: meminfo_mb("MemAvailable:"),
    }
}

#[tauri::command]
async fn project_action(id: String, action: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || project_action_blocking(id, action))
        .await
        .map_err(|e| e.to_string())?
}

fn project_action_blocking(id: String, action: String) -> Result<String, String> {
    let def = validate_action(&id, &action)?;
    let home = home_dir();
    match action.as_str() {
        "start" | "stop" => {
            let script = if action == "start" { def.start_script } else { def.stop_script }
                .ok_or("no script")?;
            let path = home.join(script);
            if !path.is_file() {
                return Err(format!("script not found: {}", path.display()));
            }
            Command::new("bash")
                .arg(&path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| e.to_string())?;
            Ok(format!("{action} sent to {}", def.name))
        }
        "open_folder" => {
            let dir = home.join(def.folder);
            Command::new("xdg-open").arg(&dir).spawn().map_err(|e| e.to_string())?;
            Ok(format!("opened {}", dir.display()))
        }
        "open_preview" => {
            let url = def.preview.ok_or("no preview")?;
            if !url_allowed(url) {
                return Err("url not allowed".into());
            }
            Command::new("xdg-open").arg(url).spawn().map_err(|e| e.to_string())?;
            Ok(format!("opened {url}"))
        }
        _ => Err("action not allowed".into()),
    }
}

#[tauri::command]
async fn read_logs(id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || read_logs_blocking(id))
        .await
        .map_err(|e| e.to_string())?
}

fn read_logs_blocking(id: String) -> Result<String, String> {
    let def = project(&id)?;
    if def.logs.is_empty() {
        return Ok("ما كاين حتى لوغ معروف لهاد المشروع.".into());
    }
    let mut out = String::new();
    for log in def.logs {
        out.push_str(&format!("===== {log} =====\n"));
        match read_tail(Path::new(log), 256 * 1024, 120) {
            Some(text) => out.push_str(&text),
            None => out.push_str("(الملف ما كاينش ولا ما تقراش)"),
        }
        out.push_str("\n\n");
    }
    Ok(out)
}

#[tauri::command]
async fn git_diff(id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || git_diff_blocking(id))
        .await
        .map_err(|e| e.to_string())?
}

fn git_diff_blocking(id: String) -> Result<String, String> {
    let def = project(&id)?;
    let dir = home_dir().join(def.folder);
    if !dir.is_dir() {
        return Err(format!("folder not found: {}", dir.display()));
    }
    let status = git_output(&dir, &["status", "--short"]).unwrap_or_default();
    let stat = git_output(&dir, &["diff", "--stat"]).unwrap_or_default();
    let mut out = String::new();
    if !status.is_empty() {
        out.push_str(&tail_lines(&status, 100));
        out.push_str("\n\n");
    }
    if !stat.is_empty() {
        out.push_str(&tail_lines(&stat, 100));
    }
    if out.trim().is_empty() {
        out.push_str("ما كاين حتى تغيير. الشجرة نظيفة ✅");
    }
    Ok(out)
}

/// Open (or focus) the Muse chat window. Remote page, no IPC capability.
#[tauri::command]
fn open_muse_window(app: tauri::AppHandle) -> Result<String, String> {
    if let Some(win) = app.get_webview_window("muse") {
        let _ = win.show();
        let _ = win.set_focus();
        return Ok("focused".into());
    }
    let url = url::Url::parse("https://muse.ai").map_err(|e| e.to_string())?;
    tauri::WebviewWindowBuilder::new(&app, "muse", tauri::WebviewUrl::External(url))
        .title("Muse")
        .inner_size(1200.0, 850.0)
        .build()
        .map_err(|e| e.to_string())?;
    Ok("opened".into())
}

#[derive(Serialize)]
struct MouseStatus {
    session: String,
    enabled: bool,
}

#[tauri::command]
fn mouse_status() -> MouseStatus {
    MouseStatus {
        session: std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into()),
        enabled: false,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_projects,
            system_info,
            project_action,
            read_logs,
            git_diff,
            open_muse_window,
            mouse_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running Muse PC Companion");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn project_ids_are_unique() {
        let mut seen = HashSet::new();
        for def in PROJECTS {
            assert!(seen.insert(def.id), "duplicate project id {}", def.id);
        }
    }

    #[test]
    fn only_allowlisted_actions_pass() {
        assert!(validate_action("lamsa", "start").is_ok());
        assert!(validate_action("lamsa", "stop").is_ok());
        assert!(validate_action("lamsa", "rm_rf").is_err());
        assert!(validate_action("lamsa", "shell").is_err());
        assert!(validate_action("marketplace", "start").is_err());
        assert!(validate_action("nope", "start").is_err());
    }

    #[test]
    fn url_allowlist_is_strict() {
        assert!(url_allowed("https://muse.ai"));
        assert!(url_allowed("http://localhost:8000/ma"));
        assert!(url_allowed("http://127.0.0.1:9000"));
        assert!(!url_allowed("https://evil.example"));
        assert!(!url_allowed("https://muse.ai.evil.example"));
        assert!(!url_allowed("file:///etc/passwd"));
    }

    #[test]
    fn tail_keeps_last_lines() {
        assert_eq!(tail_lines("a\nb\nc\nd", 2), "c\nd");
        assert_eq!(tail_lines("a\nb", 5), "a\nb");
        assert_eq!(tail_lines("", 3), "");
    }

    #[test]
    fn previews_are_local_only() {
        for def in PROJECTS {
            if let Some(url) = def.preview {
                assert!(url_allowed(url), "preview not local: {url}");
            }
        }
    }
}
