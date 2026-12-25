use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

mod catalog;
#[cfg(windows)]
mod win;

const APP_NAME: &str = "Lin Organizer";
const DEFAULT_PORT: u16 = 8765;

fn main() {
    let port = std::env::args()
        .nth(1)
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);
    let addr = format!("127.0.0.1:{}", port);
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind {}: {}. Try: lin-organizer <port>", addr, e);
            std::process::exit(1);
        }
    };
    listener
        .set_nonblocking(false)
        .expect("set_nonblocking failed");

    let url = format!("http://{}", addr);
    println!("{} running at {}", APP_NAME, url);
    println!("Press Ctrl+C to stop.");

    // Self-installer mode (Windows): copy to %LOCALAPPDATA% and create shortcuts
    #[cfg(windows)]
    {
        let setup_named = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
            .map(|n| n.contains("setup") || n.contains("install"))
            .unwrap_or(false);
        if setup_named || std::env::args().any(|a| a == "--install") {
            win_install(&url);
        }
    }

    // Open browser (best effort)
    #[cfg(windows)]
    let _ = Command::new("cmd").args(["/C", "start", "", &url]).spawn();
    #[cfg(not(windows))]
    let _ = Command::new("xdg-open").arg(&url).spawn();

    let state = Arc::new(Mutex::new(AppState::default()));
    // Background online catalog refresh (does not block startup)
    {
        let st = Arc::clone(&state);
        thread::spawn(move || {
            let online = catalog::online_ok();
            if let Ok(mut s) = st.lock() { s.online = online; }
            if online {
                let entries = autostart_entries();
                let (d, i) = catalog::refresh(&entries);
                if let Ok(mut s) = st.lock() { s.cached_desc = d; s.cached_icons = i; }
                eprintln!("Online catalog refreshed: {} descriptions, {} icons", d, i);
            }
        });
    }
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state = Arc::clone(&state);
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, state) {
                        eprintln!("request error: {}", e);
                    }
                });
            }
            Err(e) => eprintln!("connection error: {}", e),
        }
    }
}

#[derive(Default)]
struct AppState {
    last_clean_report: Vec<String>,
    online: bool,
    cached_desc: usize,
    cached_icons: usize,
}

fn handle_client(mut stream: TcpStream, state: Arc<Mutex<AppState>>) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut buf = vec![0u8; 1024 * 64];
    let mut total = 0usize;
    loop {
        match stream.read(&mut buf[total..]) {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                if total >= 4 && buf[..total].windows(4).any(|w| w == b"\r\n\r\n") {
                    // check content-length
                    let headers = String::from_utf8_lossy(&buf[..total]).to_string();
                    let cl = content_length(&headers);
                    let header_end = headers.find("\r\n\r\n").map(|i| i + 4).unwrap_or(total);
                    let body_len = total.saturating_sub(header_end);
                    if body_len >= cl { break; }
                    if total == buf.len() { buf.resize(buf.len() * 2, 0); }
                } else if total == buf.len() {
                    buf.resize(buf.len() * 2, 0);
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => break,
            Err(e) => return Err(e),
        }
        if total > 5 * 1024 * 1024 { break; }
    }
    if total == 0 { return Ok(()); }
    let req = String::from_utf8_lossy(&buf[..total]).to_string();
    let mut lines = req.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_string();
    let path = parts.next().unwrap_or("/").to_string();
    let header_end = req.find("\r\n\r\n").unwrap_or(req.len());
    let body = if header_end + 4 <= req.len() { req[header_end + 4..].to_string() } else { String::new() };

    let (status, content_type, payload) = route(&method, &path, &body, &state);
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        payload.len()
    );
    stream.write_all(resp.as_bytes())?;
    stream.write_all(&payload)?;
    stream.flush()?;
    Ok(())
}

fn content_length(headers: &str) -> usize {
    for line in headers.lines() {
        let lower = line.to_lowercase();
        if lower.starts_with("content-length:") {
            return line.split(':').nth(1).unwrap_or("0").trim().parse().unwrap_or(0);
        }
    }
    0
}

fn route(method: &str, path: &str, body: &str, state: &Arc<Mutex<AppState>>) -> (String, String, Vec<u8>) {
    if method == "OPTIONS" {
        return ("200 OK".into(), "text/plain".into(), Vec::new());
    }
    if let Some(query) = path.strip_prefix("/api/icon?") {
        let name = urldecode(&param(query, "name"));
        let label = urldecode(&param(query, "label"));
        let icon = catalog::local_icon(&name)
            .and_then(|(p, mime)| fs::read(&p).ok().map(|b| (b, mime)))
            .or_else(|| catalog::online_icon(&name))
            .unwrap_or_else(|| catalog::fallback_icon(if label.is_empty() { &name } else { &label }));
        return ("200 OK".into(), icon.1, icon.0);
    }
    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => ("200 OK".into(), "text/html; charset=utf-8".into(), INDEX_HTML.as_bytes().to_vec()),
        ("GET", "/api/system") => json_ok(system_info()),
        ("GET", "/api/autostart") => json_ok(autostart_list()),
        ("POST", "/api/autostart/toggle") => {
            let name = param(body, "name");
            let kind = param(body, "kind");
            let enable = param(body, "enable") == "true";
            json_ok(toggle_autostart(&name, &kind, enable))
        }
        ("GET", "/api/packages") => {
            let q = String::new();
            json_ok(packages_list(&q))
        }
        ("POST", "/api/packages/search") => {
            let q = param(body, "q");
            json_ok(packages_list(&q))
        }
        ("POST", "/api/packages/remove") => {
            let name = param(body, "name");
            json_ok(package_remove(&name))
        }
        ("GET", "/api/junk/scan") => json_ok(junk_scan()),
        ("POST", "/api/junk/clean") => {
            let keys = param(body, "keys");
            let result = junk_clean(&keys);
            if let Ok(mut s) = state.lock() { s.last_clean_report = result.lines().map(|x| x.to_string()).collect(); }
            json_ok(json_obj(vec![
                ("ok".into(), "true".into()),
                ("report".into(), jstr(&result)),
            ]))
        }
        ("GET", "/api/services") => json_ok(services_list()),
        ("POST", "/api/services/action") => {
            let name = param(body, "name");
            let action = param(body, "action");
            json_ok(service_action(&name, &action))
        }
        ("GET", "/api/tweaks") => json_ok(tweaks_list()),
        ("POST", "/api/tweaks/set") => {
            let schema = param(body, "schema");
            let key = param(body, "key");
            let value = param(body, "value");
            json_ok(tweak_set(&schema, &key, &value))
        }
        ("GET", "/api/env") => json_ok(env_info()),
        ("GET", "/api/catalog/status") => {
            let online = catalog::online_ok();
            if let Ok(mut s) = state.lock() { s.online = online; }
            json_ok(json_obj(vec![
                ("online".into(), if online {"true"} else {"false"}.into()),
                ("descriptions".into(), state.lock().map(|s| s.cached_desc).unwrap_or(0).to_string()),
                ("icons".into(), state.lock().map(|s| s.cached_icons).unwrap_or(0).to_string()),
                ("wikipedia".into(), jstr("https://ru.wikipedia.org / en.wikipedia.org API")),
                ("icons_source".into(), jstr("Iconify API (api.iconify.design) + системные темы")),
            ]))
        }
        ("POST", "/api/catalog/refresh") => {
            let entries = autostart_entries();
            let (d, i) = catalog::refresh(&entries);
            if let Ok(mut s) = state.lock() { s.cached_desc += d; s.cached_icons += i; s.online = true; }
            json_ok(json_obj(vec![
                ("ok".into(), "true".into()),
                ("descriptions".into(), d.to_string()),
                ("icons".into(), i.to_string()),
            ]))
        }
        _ => ("404 Not Found".into(), "application/json".into(), b"{\"error\":\"not found\"}".to_vec()),
    }
}

fn json_ok(payload: String) -> (String, String, Vec<u8>) {
    ("200 OK".into(), "application/json; charset=utf-8".into(), payload.into_bytes())
}

fn jstr(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_obj(pairs: Vec<(String, String)>) -> String {
    let mut s = String::from("{");
    for (i, (k, v)) in pairs.iter().enumerate() {
        if i > 0 { s.push(','); }
        s.push_str(&jstr(k));
        s.push(':');
        s.push_str(v);
    }
    s.push('}');
    s
}

fn json_arr(items: Vec<String>) -> String {
    format!("[{}]", items.join(","))
}

fn param(body: &str, key: &str) -> String {
    // accepts JSON-ish flat object or form-encoded
    if body.trim_start().starts_with('{') {
        // very small JSON string extractor
        let needle = format!("\"{}\"", key);
        if let Some(pos) = body.find(&needle) {
            let rest = &body[pos + needle.len()..];
            if let Some(colon) = rest.find(':') {
                let after = rest[colon+1..].trim_start();
                if after.starts_with('"') {
                    return parse_json_string(after);
                } else if after.starts_with("true") {
                    return "true".into();
                } else if after.starts_with("false") {
                    return "false".into();
                } else {
                    let val: String = after.chars().take_while(|c| !c.is_whitespace() && *c != ',' && *c != '}').collect();
                    return val;
                }
            }
        }
        return String::new();
    }
    // form encoded
    for pair in body.split('&') {
        let mut it = pair.splitn(2, '=');
        let k = urldecode(it.next().unwrap_or(""));
        let v = urldecode(it.next().unwrap_or(""));
        if k == key { return v; }
    }
    String::new()
}

fn parse_json_string(s: &str) -> String {
    // s starts with "
    let mut out = String::new();
    let mut chars = s.chars();
    if chars.next() != Some('"') { return String::new(); }
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('u') => {
                        let hex: String = chars.by_ref().take(4).collect();
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(ch) = char::from_u32(code) { out.push(ch); }
                        }
                    }
                    Some(other) => out.push(other),
                    None => break,
                }
            }
            other => out.push(other),
        }
    }
    out
}

fn urldecode(s: &str) -> String {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => { out.push(b' '); i += 1; }
            b'%' if i + 2 < bytes.len() => {
                let hex = String::from_utf8_lossy(&bytes[i+1..i+3]).to_string();
                if let Ok(v) = u8::from_str_radix(&hex, 16) { out.push(v); i += 3; } else { out.push(bytes[i]); i+=1; }
            }
            b => { out.push(b); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

// ---------- System ----------

fn run(cmd: &str, args: &[&str]) -> String {
    match Command::new(cmd).args(args).output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            if !stdout.trim().is_empty() { stdout } else { String::from_utf8_lossy(&out.stderr).to_string() }
        }
        Err(_) => String::new(),
    }
}

fn first_line(s: &str) -> String { s.lines().next().unwrap_or("").trim().to_string() }

fn system_info() -> String {
    #[cfg(windows)] { return win::system_info(); }
    let os = first_line(&run("lsb_release", &["-d", "-s"]));
    let lsb_desc = run("lsb_release", &["-d"]);
    let os_pretty: Vec<&str> = lsb_desc.splitn(2, ':').collect();
    let os_name = if os_pretty.len() > 1 { os_pretty[1].trim().to_string() } else if !os.is_empty() { os } else { first_line(&run("uname", &["-s"])) };
    let kernel = first_line(&run("uname", &["-r"]));
    let arch = first_line(&run("uname", &["-m"]));
    let host = first_line(&run("hostname", &[]));
    let uptime = first_line(&run("uptime", &["-p"]));
    let df_out = run("df", &["-h", "/"]);
    let disk = df_out
        .lines()
        .find(|l| l.split_whitespace().last() == Some("/"))
        .unwrap_or("")
        .trim()
        .to_string();
    let mem_total = meminfo_value("MemTotal");
    let mem_avail = meminfo_value("MemAvailable");
    let packages = first_line(&run("dpkg-query", &["-f", "${binary:Package}\n", "-W"]));
    let pkg_count = run("dpkg-query", &["-f", "${binary:Package}\n", "-W"]).lines().count();
    let session = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Unknown".into());
    let _ = packages;

    json_obj(vec![
        ("os".into(), jstr(&os_name)),
        ("kernel".into(), jstr(&kernel)),
        ("arch".into(), jstr(&arch)),
        ("host".into(), jstr(&host)),
        ("uptime".into(), jstr(&uptime)),
        ("disk".into(), jstr(&disk)),
        ("mem_total_mb".into(), (mem_total / 1024).to_string()),
        ("mem_avail_mb".into(), (mem_avail / 1024).to_string()),
        ("packages".into(), pkg_count.to_string()),
        ("desktop".into(), jstr(&session)),
        ("user".into(), jstr(&std::env::var("USER").unwrap_or_default())),
    ])
}

fn meminfo_value(key: &str) -> u64 {
    let content = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    for line in content.lines() {
        if line.starts_with(key) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 { return parts[1].parse().unwrap_or(0); }
        }
    }
    0
}

fn env_info() -> String {
    let vars: Vec<String> = ["XDG_CURRENT_DESKTOP", "XDG_SESSION_TYPE", "DISPLAY", "WAYLAND_DISPLAY", "DESKTOP_SESSION", "LANG", "HOME", "USER", "PATH"]
        .iter()
        .map(|k| json_obj(vec![("key".into(), jstr(k)), ("value".into(), jstr(&std::env::var(k).unwrap_or_default()))]))
        .collect();
    json_arr(vars)
}

// ---------- Autostart ----------

fn autostart_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![];
    if let Ok(home) = std::env::var("HOME") {
        let h = PathBuf::from(home);
        dirs.push(h.join(".config/autostart"));
        dirs.push(h.join(".local/share/autostart"));
    }
    dirs.push(PathBuf::from("/etc/xdg/autostart"));
    dirs
}

struct AutoEntry {
    name: String,
    icon: String,
    file: String,
    exec: String,
    comment: String,
    hidden: bool,
    system: bool,
    path: String,
    file_info: String,
}

fn autostart_entries() -> Vec<(String, String)> {
    autostart_raw().into_iter().map(|e| (e.name, e.icon)).collect()
}

fn autostart_raw() -> Vec<AutoEntry> {
    let mut items = vec![];
    let mut seen = std::collections::HashSet::new();
    for dir in autostart_dirs() {
        let entries = match fs::read_dir(&dir) { Ok(e) => e, Err(_) => continue };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) != Some("desktop") { continue; }
            let name = entry.file_name().to_string_lossy().to_string();
            if seen.contains(&name) { continue; }
            seen.insert(name.clone());
            let content = fs::read_to_string(&p).unwrap_or_default();
            let mut app_name = name.clone();
            let mut exec = String::new();
            let mut hidden = false;
            let mut comment = String::new();
            let mut icon = String::new();
            for line in content.lines() {
                if let Some(v) = line.strip_prefix("Name=") { app_name = v.to_string(); }
                else if let Some(v) = line.strip_prefix("Exec=") { exec = v.to_string(); }
                else if let Some(v) = line.strip_prefix("Comment=") { comment = v.to_string(); }
                else if let Some(v) = line.strip_prefix("Icon=") { icon = v.to_string(); }
                else if line.eq_ignore_ascii_case("Hidden=true") || line.eq_ignore_ascii_case("X-GNOME-Autostart-enabled=false") { hidden = true; }
            }
            if icon.is_empty() {
                let stem = name.trim_end_matches(".desktop").to_lowercase();
                icon = if stem.contains("bluetooth") { "bluetooth".into() }
                    else if stem.contains("network") || stem.contains("nm-") { "network-wireless".into() }
                    else if stem.contains("keyring") || stem.contains("gpg") { "security-high".into() }
                    else if stem.contains("printer") { "printer".into() }
                    else if stem.contains("audio") || stem.contains("pulse") || stem.contains("pipe") { "audio-card".into() }
                    else if stem.contains("power") || stem.contains("upower") { "battery".into() }
                    else { "applications-system".into() };
            }
            let file_info = catalog::desktop_explanation(&content, &name);
            items.push(AutoEntry {
                name: app_name, icon, file: name, exec, comment, hidden,
                system: !p.starts_with("/etc"),
                path: p.to_string_lossy().to_string(),
                file_info,
            });
        }
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

fn autostart_list() -> String {
    #[cfg(windows)] { return win::autostart(); }
    let items = autostart_raw().into_iter().map(|e| {
        let wiki = catalog::wiki_cached(&e.name);
        let builtin = catalog::builtin_explanation(&format!("{} {}", e.file, e.name));
        let desc = wiki.clone().or_else(|| builtin.map(|s| s.to_string()))
            .or_else(|| Some(e.comment.clone()).filter(|c| !c.is_empty()))
            .unwrap_or_else(|| "Описание загружается из интернета (Wikipedia API).".into());
        let source = if wiki.is_some() { "wikipedia" } else if builtin.is_some() { "catalog" } else { "local" };
        let icon_url = format!("/api/icon?name={}&label={}", urlenc(&e.icon), urlenc(&e.name));
        json_obj(vec![
            ("file".into(), jstr(&e.file)),
            ("name".into(), jstr(&e.name)),
            ("icon".into(), jstr(&e.icon)),
            ("icon_url".into(), jstr(&icon_url)),
            ("desc".into(), jstr(&desc)),
            ("source".into(), jstr(source)),
            ("file_info".into(), jstr(&e.file_info)),
            ("exec".into(), jstr(&e.exec)),
            ("comment".into(), jstr(&e.comment)),
            ("enabled".into(), if e.hidden { "false" } else { "true" }.into()),
            ("system".into(), if e.system { "false" } else { "true" }.into()),
            ("path".into(), jstr(&e.path)),
        ])
    }).collect();
    json_arr(items)
}

fn urlenc(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_' || *b == b'.' { out.push(*b as char); }
        else { out.push_str(&format!("%{:02X}", b)); }
    }
    out
}

fn toggle_autostart(file: &str, kind: &str, enable: bool) -> String {
    #[cfg(windows)] { return win::toggle_autostart(file, kind, enable); }
    let home = match std::env::var("HOME") { Ok(h) => h, Err(_) => return json_err("HOME unset") };
    let dir = PathBuf::from(&home).join(".config/autostart");
    if fs::create_dir_all(&dir).is_err() { return json_err("Cannot create autostart dir"); }
    let target = dir.join(file);
    if !enable {
        if target.exists() {
            let content = fs::read_to_string(&target).unwrap_or_default();
            let mut out = String::new();
            let mut found = false;
            for line in content.lines() {
                if line.eq_ignore_ascii_case("Hidden=true") || line.eq_ignore_ascii_case("X-GNOME-Autostart-enabled=false") { found = true; continue; }
                out.push_str(line); out.push('\n');
            }
            if !found { out.push_str("Hidden=true\n"); }
            let _ = fs::write(&target, out);
        } else {
            // system autostart -> copy and disable
            let source = if kind == "system" { PathBuf::from("/etc/xdg/autostart").join(file) } else { PathBuf::from(&home).join(".local/share/autostart").join(file) };
            if let Ok(content) = fs::read_to_string(&source) {
                let _ = fs::write(&target, format!("{}\nHidden=true\n", content.trim_end()));
            } else { return json_err("File not found"); }
        }
    } else {
        if target.exists() {
            let content = fs::read_to_string(&target).unwrap_or_default();
            let out: Vec<&str> = content.lines().filter(|l| !l.eq_ignore_ascii_case("Hidden=true") && !l.eq_ignore_ascii_case("X-GNOME-Autostart-enabled=false")).collect();
            let _ = fs::write(&target, format!("{}\n", out.join("\n")));
        } else {
            let source = if kind == "system" { PathBuf::from("/etc/xdg/autostart").join(file) } else { PathBuf::from(&home).join(".local/share/autostart").join(file) };
            match fs::read_to_string(&source) {
                Ok(content) => { let _ = fs::write(&target, format!("{}\n", content.trim_end())); }
                Err(_) => return json_err("File not found"),
            }
        }
    }
    json_obj(vec![("ok".into(), "true".into()), ("file".into(), jstr(file)), ("enabled".into(), if enable {"true"} else {"false"}.into())])
}

fn json_err(s: &str) -> String { json_obj(vec![("ok".into(), "false".into()), ("error".into(), jstr(s))]) }

// ---------- Packages ----------

fn packages_list(q: &str) -> String {
    #[cfg(windows)] { return win::packages(q); }
    let out = run("dpkg-query", &["-f", "${binary:Package}\t${Version}\t${Installed-Size}\t${Status}\t${binary:Summary}\n", "-W"]);
    let mut items = Vec::new();
    for line in out.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 5 { continue; }
        if !cols[3].contains("install ok installed") { continue; }
        if !q.trim().is_empty() && !cols[0].to_lowercase().contains(&q.to_lowercase()) && !cols[4].to_lowercase().contains(&q.to_lowercase()) { continue; }
        items.push(json_obj(vec![
            ("name".into(), jstr(cols[0])),
            ("version".into(), jstr(cols[1])),
            ("size_kb".into(), cols[2].parse::<u64>().unwrap_or(0).to_string()),
            ("description".into(), jstr(cols[4])),
        ]));
    }
    json_arr(items)
}

fn package_remove(name: &str) -> String {
    #[cfg(windows)] { return win::remove_package(name); }
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "+-._".contains(c)) {
        return json_err("Invalid package name");
    }
    let out = Command::new("pkexec")
        .args(["apt-get", "remove", "-y", name])
        .output();
    match out {
        Ok(o) => {
            let msg = format!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            json_obj(vec![("ok".into(), if o.status.success() {"true"} else {"false"}.into()), ("output".into(), jstr(&msg))])
        }
        Err(e) => json_err(&format!("pkexec unavailable: {}", e)),
    }
}

// ---------- Junk ----------

fn junk_targets() -> Vec<(String, String, PathBuf)> {
    let mut out: Vec<(String, String, PathBuf)> = vec![];
    if let Ok(home) = std::env::var("HOME") {
        let h = PathBuf::from(&home);
        let targets = [
            ("thumbnails", "Миниатюры изображений", ".cache/thumbnails"),
            ("cache", "Кэш приложений", ".cache"),
            ("trash", "Корзина", ".local/share/Trash/files"),
            ("trash_info", "Информация корзины", ".local/share/Trash/info"),
            ("recent", "Недавние файлы", ".local/share/recently-used.xbel"),
        ];
        for (key, label, rel) in targets {
            out.push((key.to_string(), label.to_string(), h.join(rel)));
        }
    }
    out
}

fn dir_size(p: &Path) -> (u64, u64) {
    if p.is_file() { return (fs::metadata(p).map(|m| m.len()).unwrap_or(0), 1); }
    let mut size = 0u64; let mut count = 0u64;
    let Ok(entries) = fs::read_dir(p) else { return (0, 0) };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let (s, c) = dir_size(&path);
            size += s; count += c;
        } else if let Ok(m) = entry.metadata() {
            size += m.len(); count += 1;
        }
    }
    (size, count)
}

fn dir_size_excluding(p: &Path, excluded: &Path) -> (u64, u64) {
    if p == excluded { return (0, 0); }
    if p.is_file() { return (fs::metadata(p).map(|m| m.len()).unwrap_or(0), 1); }
    let mut size = 0u64;
    let mut count = 0u64;
    let Ok(entries) = fs::read_dir(p) else { return (0, 0) };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let (s, c) = dir_size_excluding(&path, excluded);
            size += s; count += c;
        } else if let Ok(m) = entry.metadata() {
            size += m.len(); count += 1;
        }
    }
    (size, count)
}

fn junk_scan() -> String {
    #[cfg(windows)] { return json_arr(win::junk_targets().into_iter().map(|(key, label, path)| {
        let (size, files) = dir_size(&path);
        json_obj(vec![("key".into(), jstr(&key)), ("label".into(), jstr(&label)),
            ("path".into(), jstr(&path.to_string_lossy())), ("size".into(), size.to_string()), ("files".into(), files.to_string())])
    }).collect()); }
    let mut items = Vec::new();
    let thumbs = std::env::var("HOME").map(|h| PathBuf::from(h).join(".cache/thumbnails")).unwrap_or_default();
    for (key, label, path) in junk_targets() {
        let (size, files) = if key == "cache" && !thumbs.as_os_str().is_empty() {
            dir_size_excluding(&path, &thumbs)
        } else {
            dir_size(&path)
        };
        items.push(json_obj(vec![
            ("key".into(), jstr(&key)),
            ("label".into(), jstr(&label)),
            ("path".into(), jstr(&path.to_string_lossy())),
            ("size".into(), size.to_string()),
            ("files".into(), files.to_string()),
        ]));
    }
    // apt cache
    let (apt_size, apt_files) = dir_size(Path::new("/var/cache/apt/archives"));
    items.push(json_obj(vec![
        ("key".into(), jstr("apt_cache")),
        ("label".into(), jstr("Кэш пакетов APT (/var/cache/apt/archives)")),
        ("path".into(), jstr("/var/cache/apt/archives")),
        ("size".into(), apt_size.to_string()),
        ("files".into(), apt_files.to_string()),
    ]));
    json_arr(items)
}

fn junk_clean(keys_csv: &str) -> String {
    #[cfg(windows)] { return win::clean_junk(keys_csv); }
    let selected: Vec<&str> = keys_csv.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    let mut report = Vec::new();
    for (key, label, path) in junk_targets() {
        if !selected.contains(&key.as_str()) { continue; }
        if path.is_file() {
            match fs::remove_file(&path) { Ok(_) => report.push(format!("Удалено: {}", label)), Err(e) => report.push(format!("Пропущено {}: {}", label, e)) }
        } else if path.is_dir() {
            match fs::remove_dir_all(&path) {
                Ok(_) => { let _ = fs::create_dir_all(&path); report.push(format!("Очищено: {}", label)); }
                Err(e) => report.push(format!("Пропущено {}: {}", label, e)),
            }
        }
    }
    if selected.contains(&"apt_cache") {
        let out = Command::new("pkexec").args(["apt-get", "clean"]).output();
        match out {
            Ok(o) => report.push(if o.status.success() { "Очищен кэш APT".into() } else { format!("apt-get clean: {}", String::from_utf8_lossy(&o.stderr)) }),
            Err(e) => report.push(format!("pkexec недоступен: {}", e)),
        }
    }
    report.join("\n")
}

// ---------- Services ----------

fn services_list() -> String {
    #[cfg(windows)] { return win::services(); }
    let out = run("systemctl", &["list-units", "--type=service", "--all", "--no-pager", "--plain", "--no-legend"]);
    let mut items = Vec::new();
    for line in out.lines().take(120) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 { continue; }
        let name = cols[0].trim_end_matches(".service");
        let active = if cols[2] == "active" { "true" } else { "false" };
        let desc = cols[4..].join(" ");
        items.push(json_obj(vec![
            ("name".into(), jstr(name)),
            ("active".into(), active.into()),
            ("sub".into(), jstr(cols[3])),
            ("description".into(), jstr(&desc)),
        ]));
    }
    json_arr(items)
}

fn service_action(name: &str, action: &str) -> String {
    #[cfg(windows)] { return win::service_action(name, action); }
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || ":@-_.\\".contains(c)) {
        return json_err("Invalid service name");
    }
    let unit = format!("{}.service", name);
    let cmd = if action == "start" || action == "stop" || action == "restart" { action } else { return json_err("Invalid action"); };
    let out = Command::new("pkexec").args(["systemctl", cmd, &unit]).output();
    match out {
        Ok(o) => {
            let msg = format!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            json_obj(vec![("ok".into(), if o.status.success() {"true"} else {"false"}.into()), ("output".into(), jstr(&msg))])
        }
        Err(e) => json_err(&format!("pkexec unavailable: {}", e)),
    }
}

// ---------- Tweaks ----------

fn tweaks_list() -> String {
    #[cfg(windows)] { return win::tweaks(); }
    let mut items = Vec::new();
    let gsettings = |schema: &str, key: &str| -> String {
        let s = format!("{}.{}", schema, key);
        let out = Command::new("gsettings").args(["get", schema, key]).output();
        match out {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
            _ => { let _ = s; "n/a".into() }
        }
    };
    let defs = [
        ("org.gnome.desktop.interface", "gtk-theme", "Тема GTK", "gtk-theme"),
        ("org.gnome.desktop.interface", "color-scheme", "Светлая/тёмная тема", "color-scheme"),
        ("org.gnome.desktop.interface", "icon-theme", "Тема иконок", "icon-theme"),
        ("org.gnome.desktop.interface", "cursor-theme", "Тема курсора", "cursor-theme"),
        ("org.gnome.desktop.interface", "show-dotfiles", "Показывать скрытые файлы", "bool"),
        ("org.gnome.desktop.interface", "enable-hot-corners", "Горячие углы", "bool"),
        ("org.gnome.desktop.peripherals.touchpad", "tap-to-click", "Касание = клик", "bool"),
        ("org.gnome.desktop.screensaver", "lock-enabled", "Блокировка экрана", "bool"),
    ];
    for (schema, key, title, kind) in defs {
        items.push(json_obj(vec![
            ("schema".into(), jstr(schema)),
            ("key".into(), jstr(key)),
            ("title".into(), jstr(title)),
            ("kind".into(), jstr(kind)),
            ("value".into(), jstr(&gsettings(schema, key))),
        ]));
    }
    json_arr(items)
}

fn tweak_set(schema: &str, key: &str, value: &str) -> String {
    #[cfg(windows)] { return win::tweak_set(key, value); }
    let valid_schema = schema.starts_with("org.gnome.") && schema.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c));
    let valid_key = key.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c));
    if !valid_schema || !valid_key { return json_err("Invalid schema/key"); }
    let out = Command::new("gsettings").args(["set", schema, key, value]).output();
    match out {
        Ok(o) => {
            let msg = format!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            json_obj(vec![("ok".into(), if o.status.success() {"true"} else {"false"}.into()), ("output".into(), jstr(&msg))])
        }
        Err(e) => json_err(&format!("gsettings unavailable: {}", e)),
    }
}

const INDEX_HTML: &str = include_str!("index.html");

#[cfg(windows)]
fn win_install(url: &str) {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| "C:\\Temp".into());
    let dir = PathBuf::from(&local).join("LinOrganizer");
    let _ = fs::create_dir_all(&dir);
    let target = dir.join("lin-organizer.exe");
    let exe = std::env::current_exe().unwrap_or_default();
    if exe != target {
        if let Err(e) = fs::copy(&exe, &target) {
            eprintln!("Copy failed: {}", e);
            return;
        }
    }
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{0}\\Lin Organizer.lnk'); $s.TargetPath='{1}'; $s.Save(); $d=(New-Object -ComObject WScript.Shell).CreateShortcut('{2}\\Lin Organizer.lnk'); $d.TargetPath='{1}'; $d.Save(); New-Item -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\LinOrganizer' -Force | Out-Null; Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\LinOrganizer' -Name DisplayName -Value 'Lin Organizer'; Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\LinOrganizer' -Name UninstallString -Value 'powershell -Command \"Remove-Item -Recurse -Force ''{0}''; Remove-Item -Recurse -Force ''{3}''\"'",
        dir.join("..").join("Microsoft\\Windows\\Start Menu\\Programs").display(),
        target.display(),
        std::env::var("USERPROFILE").unwrap_or_default() + "\\Desktop",
        dir.display()
    );
    let _ = Command::new("powershell").args(["-NoProfile", "-Command", &script]).status();
    println!("Lin Organizer установлен: {}", target.display());
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
}
