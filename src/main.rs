// Lin Organizer — бесплатный аналог Reg Organizer (нативный GUI, без браузера).
mod av;
mod extra;
mod catalog;
mod model;
#[cfg(not(windows))] mod lin;
#[cfg(not(windows))] mod gtk_ui;
#[cfg(windows)] mod win;
#[cfg(windows)] mod win32_ui;

use std::process::Command;

pub static mut DRY_RUN: bool = false;

pub fn run(cmd: &str, args: &[&str]) -> String {
    match Command::new(cmd).args(args).output() {
        Ok(out) => {
            let s = String::from_utf8_lossy(&out.stdout).to_string();
            if !s.trim().is_empty() { s } else { String::from_utf8_lossy(&out.stderr).to_string() }
        }
        Err(_) => String::new(),
    }
}

pub fn first_line(s: &str) -> String { s.lines().next().unwrap_or("").trim().to_string() }

pub fn jstr(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

pub fn json_obj(pairs: Vec<(String, String)>) -> String {
    let mut s = String::from("{");
    for (i, (k, v)) in pairs.iter().enumerate() {
        if i > 0 { s.push(','); }
        s.push_str(&jstr(k)); s.push(':'); s.push_str(v);
    }
    s.push('}');
    s
}

pub fn json_arr(items: Vec<String>) -> String {
    format!("[{}]", items.join(","))
}

pub fn json_err(s: &str) -> String {
    json_obj(vec![("ok".into(), "false".into()), ("error".into(), jstr(s))])
}

pub fn json_map(s: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let mut rest = s.trim();
    if !rest.starts_with('{') { return map; }
    rest = &rest[1..];
    loop {
        rest = rest.trim_start();
        if rest.starts_with('}') || rest.is_empty() { break; }
        let Some((key, klen)) = json_string_with_len(rest) else { break };
        rest = &rest[klen..].trim_start();
        if !rest.starts_with(':') { break; }
        rest = &rest[1..].trim_start();
        let (val, vlen) = if rest.starts_with('"') {
            match json_string_with_len(rest) { Some(v) => v, None => break }
        } else {
            let end = rest.find(|c| c == ',' || c == '}').unwrap_or(rest.len());
            (rest[..end].trim().to_string(), end)
        };
        map.insert(key, val);
        rest = &rest[vlen..].trim_start();
        if rest.starts_with(',') { rest = &rest[1..]; }
    }
    map
}

pub fn json_objects(s: &str) -> Vec<std::collections::HashMap<String, String>> {
    let mut out = Vec::new();
    let mut rest = s.trim();
    if !rest.starts_with('[') { return out; }
    rest = &rest[1..];
    loop {
        rest = rest.trim_start();
        if rest.starts_with(']') || rest.is_empty() { break; }
        let Some(start) = rest.find('{') else { break };
        let depth = 0;
        let _ = depth;
        let mut i = start;
        let mut in_str = false;
        let mut esc = false;
        let mut level = 0i32;
        let bytes = rest.as_bytes();
        while i < bytes.len() {
            let b = bytes[i];
            if in_str {
                if esc { esc = false; }
                else if b == b'\\' { esc = true; }
                else if b == b'"' { in_str = false; }
            } else {
                match b {
                    b'"' => in_str = true,
                    b'{' => level += 1,
                    b'}' => { level -= 1; if level == 0 { i += 1; break; } }
                    _ => {}
                }
            }
            i += 1;
        }
        if level != 0 { break; }
        out.push(json_map(&rest[start..i]));
        rest = &rest[i..].trim_start();
        if rest.starts_with(',') { rest = &rest[1..]; }
    }
    out
}

pub fn json_string_with_len(s: &str) -> Option<(String, usize)> {
    let b = s.as_bytes();
    if b.first() != Some(&b'"') { return None; }
    let mut i = 1;
    let mut out = String::new();
    while i < b.len() {
        match b[i] {
            b'"' => return Some((out, i + 1)),
            b'\\' => {
                i += 1;
                if i >= b.len() { return None; }
                match b[i] {
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'u' => {
                        if i + 4 >= b.len() { return None; }
                        let hex = std::str::from_utf8(&b[i + 1..i + 5]).ok()?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        if let Some(ch) = char::from_u32(code) { out.push(ch); }
                        i += 4;
                    }
                    other => out.push(other as char),
                }
                i += 1;
            }
            _ => {
                let ch = s[i..].chars().next()?;
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    None
}

pub fn parse_json_string(s: &str) -> String { json_string_with_len(s).map(|(v, _)| v).unwrap_or_default() }

pub fn urldecode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) { out.push(v); i += 3; continue; }
        }
        if bytes[i] == b'+' { out.push(b' '); i += 1; continue; }
        out.push(bytes[i]); i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn urlenc(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_' || *b == b'.' { out.push(*b as char); }
        else { out.push_str(&format!("%{:02X}", b)); }
    }
    out
}

pub fn fmt_size(b: u64) -> String {
    if b < 1024 { return format!("{} Б", b); }
    let mut v = b as f64 / 1024.0;
    let u = ["КБ", "МБ", "ГБ", "ТБ"];
    let mut i = 0;
    while v >= 1024.0 && i < u.len() - 1 { v /= 1024.0; i += 1; }
    format!("{:.1} {}", v, u[i])
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--check" || a == "/check") {
        model::self_check();
        return;
    }
    if args.iter().any(|a| a == "--dry-run" || a == "--selftest") { unsafe { DRY_RUN = true; } }
    if args.iter().any(|a| a == "--selftest") {
        let actions = [
            ("autostart_toggle", "at-spi-dbus-bus.desktop", "0|system"),
            ("junk_clean", "thumbnails,cache", ""),
            ("package_remove", "resid:acl", ""),
            ("service_action", "cron", "restart"),
            ("tweak_set", "org.gnome.desktop.interface|show-dotfiles|bool", "true"),
            ("antivirus_scan", "", "quick"),
            ("antivirus_update", "", ""),
            ("registry_set", "org.gnome.desktop.interface|show-dotfiles", "true"),
            ("registry_export", "", "/tmp/opencode/test-backup.ini"),
            ("registry_import", "", "/tmp/opencode/test-backup.ini"),
            ("reg_check", "", ""),
            ("file_scan", "", ""),
            ("files_delete", "/tmp/opencode/a,/tmp/opencode/b", ""),
            ("process_kill", "12345", ""),
            ("catalog_refresh", "", ""),
            ("catalog_search", "", ""),
        ];
        for pass in 1..=3 {
            for &(a, id, arg) in &actions {
                let (ok, msg) = model::act(a, id, arg);
                assert!(ok && msg.starts_with("СУХОЙ ПРОГОН"), "провал {} на проходе {}", a, pass);
            }
            println!("СУХОЙ ПРОГОН {}/3: все {} действий отработали без изменений системы", pass, actions.len());
        }
        return;
    }
    if let Some(full) = args.iter().find_map(|a| a.strip_prefix("--scan").map(|v| v == "-full")) {
        let r = crate::json_map(&av::scan(full));
        println!("{}", r.get("output").cloned().unwrap_or_default());
        return;
    }
    #[cfg(windows)] {
        let exe = std::env::current_exe().unwrap_or_default();
        let n = exe.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        let setup = n.contains("setup") || n.contains("installer") || n.contains("install");
        if setup || args.iter().any(|a| a == "--install" || a.eq_ignore_ascii_case("/install") || a == "/S" || a == "--setup") {
            win::install_self();
            return;
        }
    }
    #[cfg(not(windows))] {
        let tab = args.iter().find_map(|a| a.strip_prefix("--tab=").and_then(|v| v.parse::<usize>().ok())).unwrap_or(0);
        gtk_ui::run_tab(tab);
    }
    #[cfg(windows)]
    win32_ui::run();
}
