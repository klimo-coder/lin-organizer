// Дополнительные функции в стиле Reg Organizer: реестр/конфигурация,
// поиск битых ссылок, дубликаты и большие файлы, диспетчер процессов, экспорт/импорт.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use crate::{fmt_size, first_line, jstr, json_err, json_obj, run, model::Row};

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes { h ^= b as u64; h = h.wrapping_mul(0x0100_0000_01b3); }
    h
}

// ---------- Реестр (Windows) / dconf-gsettings (Linux) ----------
pub fn registry(q: &str) -> Vec<Row> {
    let ql = q.trim().to_lowercase();
    let mut rows = Vec::new();
    #[cfg(not(windows))]
    {
        for line in run("gsettings", &["list-recursively"]).lines() {
            let mut it = line.splitn(3, ' ');
            let (Some(schema), Some(key), Some(val)) = (it.next(), it.next(), it.next()) else { continue };
            if !ql.is_empty() && !format!("{} {} {}", schema, key, val).to_lowercase().contains(&ql) { continue; }
            rows.push(Row {
                id: format!("{}|{}", schema, key), title: key.to_string(), desc: val.trim().to_string(),
                meta: schema.to_string(), badge: String::new(), icon: "preferences-system".into(),
                enabled: false, kind: "registry_set".into(),
            });
            if rows.len() >= 400 { break; }
        }
    }
    #[cfg(windows)]
    {
        let keys: Vec<String> = if !ql.is_empty() {
            vec!["HKCU\\Software".into(), "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion".into()]
        } else {
            vec![
                "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer".into(),
                "HKCU\\Control Panel\\Desktop".into(),
                "HKCU\\Software\\LinOrganizer".into(),
            ]
        };
        for key in keys {
            let mut args = vec!["query".to_string(), key.clone(), "/s".into()];
            if !ql.is_empty() { args.push("/f".into()); args.push(q.trim().into()); }
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            let out = run("reg", &refs);
            let mut cur = key.clone();
            for line in out.lines() {
                let t = line.trim();
                if t.starts_with("HKEY_") { cur = t.to_string(); continue; }
                if !t.contains("REG_") { continue; }
                let parts: Vec<&str> = t.splitn(3, "REG_").collect();
                if parts.len() < 3 { continue; }
                let name = parts[0].trim();
                let typ = format!("REG_{}", parts[1].split_whitespace().next().unwrap_or(""));
                let val = parts[2].trim();
                if !ql.is_empty() && !format!("{} {} {} {}", cur, name, typ, val).to_lowercase().contains(&ql) { continue; }
                rows.push(Row {
                    id: format!("{}|{}", cur, name), title: name.to_string(), desc: val.to_string(),
                    meta: format!("{} {}", cur, typ), badge: String::new(), icon: "preferences-system".into(),
                    enabled: false, kind: "registry_set".into(),
                });
                if rows.len() >= 400 { return rows; }
            }
        }
    }
    rows
}

fn valid_conf(s: &str) -> bool {
    !s.is_empty() && s.len() <= 250 && s.chars().all(|c| c.is_ascii_alphanumeric() || "._-:\\ \t".contains(c))
}

pub fn registry_set(id: &str, value: &str) -> (bool, String) {
    let parts: Vec<&str> = id.splitn(2, '|').collect();
    if parts.len() != 2 || !valid_conf(parts[0]) || !valid_conf(parts[1]) {
        return (false, "Некорректный ключ".into());
    }
    #[cfg(not(windows))]
    {
        if !parts[0].starts_with("org.") || !parts[0].chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c)) {
            return (false, "Недопустимая схема".into());
        }
        let o = Command::new("gsettings").args(["set", parts[0], parts[1], value]).output();
        match o {
            Ok(x) => (x.status.success(), format!("{}\n{}", String::from_utf8_lossy(&x.stdout), String::from_utf8_lossy(&x.stderr)).trim().to_string()),
            Err(e) => (false, e.to_string()),
        }
    }
    #[cfg(windows)]
    {
        let o = Command::new("reg").args(["add", parts[0], "/v", parts[1], "/d", value, "/f"]).output();
        match o {
            Ok(x) => (x.status.success(), format!("{}\n{}", String::from_utf8_lossy(&x.stdout), String::from_utf8_lossy(&x.stderr)).trim().to_string()),
            Err(e) => (false, e.to_string()),
        }
    }
}

pub fn registry_export(path: &str) -> (bool, String) {
    if path.trim().is_empty() { return (false, "Укажите путь к файлу".into()); }
    #[cfg(not(windows))]
    {
        let out = run("dconf", &["dump", "/"]);
        match fs::write(path, &out) {
            Ok(_) => (true, format!("Настройки сохранены: {} ({} байт)", path, out.len())),
            Err(e) => (false, e.to_string()),
        }
    }
    #[cfg(windows)]
    {
        let o = Command::new("reg").args(["export", "HKCU", path, "/y"]).output();
        match o {
            Ok(x) => (x.status.success(), format!("Реестр сохранён: {}", path)),
            Err(e) => (false, e.to_string()),
        }
    }
}

pub fn registry_import(path: &str) -> (bool, String) {
    if !Path::new(path).is_file() { return (false, "Файл не найден".into()); }
    #[cfg(not(windows))]
    {
        let f = match fs::File::open(path) { Ok(f) => f, Err(e) => return (false, e.to_string()) };
        let o = Command::new("dconf").args(["load", "/"]).stdin(Stdio::from(f)).output();
        match o {
            Ok(x) => (x.status.success(), if x.status.success() { "Настройки восстановлены".into() } else { String::from_utf8_lossy(&x.stderr).to_string() }),
            Err(e) => (false, e.to_string()),
        }
    }
    #[cfg(windows)]
    {
        let o = Command::new("reg").args(["import", path]).output();
        match o {
            Ok(x) => (x.status.success(), if x.status.success() { "Реестр восстановлен".into() } else { String::from_utf8_lossy(&x.stderr).to_string() }),
            Err(e) => (false, e.to_string()),
        }
    }
}

/// Проверка недействительных ссылок в автозагрузке / установленных программах.
pub fn broken_links() -> Vec<Row> {
    let mut out = Vec::new();
    #[cfg(not(windows))]
    {
        let home = std::env::var("HOME").unwrap_or_default();
        for dir in ["/etc/xdg/autostart", &format!("{}/.config/autostart", home)] {
            let Ok(entries) = fs::read_dir(dir) else { continue };
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) != Some("desktop") { continue; }
                let content = fs::read_to_string(&p).unwrap_or_default();
                let Some(exec) = content.lines().find_map(|l| l.strip_prefix("Exec=")) else { continue };
                let cmd = exec.split_whitespace().find(|t| !t.starts_with('-') && !t.contains('=')).unwrap_or("");
                let exists = if cmd.starts_with('/') || cmd.starts_with('.') { Path::new(cmd).exists() }
                    else { !run("which", &[cmd]).trim().is_empty() };
                if !cmd.is_empty() && !exists {
                    out.push(Row { id: p.to_string_lossy().to_string(), title: e.file_name().to_string_lossy().to_string(),
                        desc: format!("Указанная команда не найдена: {}", cmd), meta: p.to_string_lossy().to_string(),
                        badge: "битая ссылка".into(), icon: "dialog-warning".into(), enabled: false, kind: "info".into() });
                }
            }
        }
    }
    #[cfg(windows)]
    {
        for hive in ["HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall"] {
            for line in run("reg", &["query", hive, "/s"]).lines() {
                if !line.trim().starts_with("HKEY_") { continue; }
                let key = line.trim();
                let loc = first_line(&run("reg", &["query", key, "/v", "InstallLocation"]));
                let name = first_line(&run("reg", &["query", key, "/v", "DisplayName"]));
                if loc.contains("REG_SZ") {
                    let path = loc.split("REG_SZ").nth(1).unwrap_or("").trim();
                    if path.len() > 3 && !Path::new(path).exists() {
                        out.push(Row { id: key.to_string(), title: name.split("REG_SZ").nth(1).unwrap_or(key).trim().to_string(),
                            desc: format!("Папка установки не найдена: {}", path), meta: key.to_string(),
                            badge: "битая ссылка".into(), icon: "dialog-warning".into(), enabled: false, kind: "info".into() });
                    }
                }
            }
        }
    }
    out
}

// ---------- Дубликаты и большие файлы ----------
fn walk(dir: &Path, out: &mut Vec<PathBuf>, limit: usize, depth: u32) {
    if out.len() >= limit || depth > 8 { return; }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        if out.len() >= limit { return; }
        let p = e.path();
        let nm = e.file_name().to_string_lossy().to_string();
        if nm == ".git" || nm == "node_modules" || nm.starts_with('.') { continue; }
        if p.is_dir() { walk(&p, out, limit, depth + 1); }
        else if p.is_file() { out.push(p); }
    }
}

pub fn file_scan(dir: &str) -> Vec<Row> {
    let mut files = Vec::new();
    walk(Path::new(dir), &mut files, 20000, 0);
    let mut groups: HashMap<(u64, u64), Vec<(PathBuf, u64)>> = HashMap::new();
    let mut rows = Vec::new();
    for p in files {
        let Ok(m) = fs::metadata(&p) else { continue };
        let sz = m.len();
        if sz >= 10 * 1024 * 1024 {
            rows.push(Row { id: p.to_string_lossy().to_string(), title: p.file_name().unwrap_or_default().to_string_lossy().to_string(),
                desc: p.to_string_lossy().to_string(), meta: "крупный файл".into(), badge: fmt_size(sz),
                icon: "folder".into(), enabled: false, kind: "info".into() });
        }
        if sz >= 64 * 1024 {
            if let Ok(mut f) = fs::File::open(&p) {
                use std::io::Read;
                let mut buf = vec![0u8; 128 * 1024];
                let n = f.read(&mut buf).unwrap_or(0);
                groups.entry((sz, fnv1a(&buf[..n]))).or_default().push((p, sz));
            }
        }
    }
    for ((_, _), mut list) in groups {
        if list.len() < 2 { continue; }
        list.sort_by_key(|(p, _)| p.to_string_lossy().to_string());
        let first = list[0].0.to_string_lossy().to_string();
        for (p, sz) in list.iter().skip(1) {
            rows.push(Row { id: p.to_string_lossy().to_string(),
                title: p.file_name().unwrap_or_default().to_string_lossy().to_string(),
                desc: p.to_string_lossy().to_string(), meta: format!("дубликат: {}", first),
                badge: fmt_size(*sz), icon: "edit-copy".into(), enabled: false, kind: "check".into() });
        }
    }
    rows.sort_by(|a, b| b.badge.len().cmp(&a.badge.len()));
    rows.truncate(400);
    rows
}

pub fn delete_files(paths_csv: &str) -> (bool, String) {
    let mut ok = 0; let mut err = 0;
    for p in paths_csv.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if fs::remove_file(p).is_ok() { ok += 1; } else { err += 1; }
    }
    (err == 0, format!("Удалено копий: {}, не удалось: {}", ok, err))
}

// ---------- Процессы ----------
pub fn processes() -> Vec<Row> {
    let mut rows = Vec::new();
    #[cfg(not(windows))]
    for line in run("ps", &["-eo", "pid,user,%cpu,%mem,comm,args", "--sort=-%mem"]).lines().skip(1) {
        let mut it = line.split_whitespace();
        let (Some(pid), Some(user), Some(cpu), Some(mem), Some(comm)) = (it.next(), it.next(), it.next(), it.next(), it.next()) else { continue };
        let args = it.collect::<Vec<&str>>().join(" ");
        rows.push(Row { id: pid.into(), title: comm.into(), desc: args.chars().take(140).collect(),
            meta: format!("пользователь: {}", user), badge: format!("CPU {}% / ОЗУ {}%", cpu, mem),
            icon: "system-run".into(), enabled: false, kind: "process".into() });
        if rows.len() >= 200 { break; }
    }
    #[cfg(windows)]
    for line in run("tasklist", &["/FO", "CSV", "/NH"]).lines() {
        let c: Vec<&str> = line.split(',').collect();
        if c.len() < 5 { continue; }
        let name = c[0].trim_matches('"'); let pid = c[1].trim_matches('"'); let mem = c[4].trim_matches('"');
        rows.push(Row { id: pid.into(), title: name.into(), desc: format!("Сеанс: {}", c[2].trim_matches('"')),
            meta: "процесс Windows".into(), badge: mem.into(), icon: "system-run".into(), enabled: false, kind: "process".into() });
        if rows.len() >= 200 { break; }
    }
    rows
}

pub fn process_kill(pid: &str) -> (bool, String) {
    if pid.is_empty() || !pid.chars().all(|c| c.is_ascii_digit()) { return (false, "Некорректный PID".into()); }
    #[cfg(not(windows))]
    {
        let o = Command::new("kill").args(["-TERM", pid]).output();
        match o { Ok(x) => (x.status.success(), if x.status.success() { format!("Процесс {} завершён", pid) } else { String::from_utf8_lossy(&x.stderr).to_string() }), Err(e) => (false, e.to_string()) }
    }
    #[cfg(windows)]
    {
        let o = Command::new("taskkill").args(["/F", "/PID", pid]).output();
        match o { Ok(x) => (x.status.success(), format!("{}\n{}", String::from_utf8_lossy(&x.stdout), String::from_utf8_lossy(&x.stderr)).trim().to_string()), Err(e) => (false, e.to_string()) }
    }
}
