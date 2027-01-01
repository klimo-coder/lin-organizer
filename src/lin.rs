// Linux-бэкенд: нативные механизмы Ubuntu/Debian (dpkg/apt, snap, flatpak, systemd, XDG, gsettings).
use crate::{jstr, json_arr, json_obj};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn run(cmd: &str, args: &[&str]) -> String {
    match Command::new(cmd).args(args).output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            if !stdout.trim().is_empty() { stdout } else { String::from_utf8_lossy(&out.stderr).to_string() }
        }
        Err(_) => String::new(),
    }
}

pub fn first_line(s: &str) -> String { s.lines().next().unwrap_or("").trim().to_string() }

pub fn system_info() -> String {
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

pub fn meminfo_value(key: &str) -> u64 {
    let content = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    for line in content.lines() {
        if line.starts_with(key) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 { return parts[1].parse().unwrap_or(0); }
        }
    }
    0
}

pub fn env_info() -> String {
    let vars: Vec<String> = ["XDG_CURRENT_DESKTOP", "XDG_SESSION_TYPE", "DISPLAY", "WAYLAND_DISPLAY", "DESKTOP_SESSION", "LANG", "HOME", "USER", "PATH"]
        .iter()
        .map(|k| json_obj(vec![("key".into(), jstr(k)), ("value".into(), jstr(&std::env::var(k).unwrap_or_default()))]))
        .collect();
    json_arr(vars)
}

// ---------- Autostart ----------

pub fn autostart_dirs() -> Vec<PathBuf> {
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

pub fn autostart_entries() -> Vec<(String, String)> {
    autostart_raw().into_iter().map(|e| (e.name, e.icon)).collect()
}

pub fn autostart_raw() -> Vec<AutoEntry> {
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
            let file_info = crate::catalog::desktop_explanation(&content, &name);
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

pub fn autostart_list() -> String {
    let items = autostart_raw().into_iter().map(|e| {
        let wiki = crate::catalog::wiki_cached(&e.name);
        let builtin = crate::catalog::builtin_explanation(&format!("{} {}", e.file, e.name));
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

pub fn urlenc(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_' || *b == b'.' { out.push(*b as char); }
        else { out.push_str(&format!("%{:02X}", b)); }
    }
    out
}

pub fn toggle_autostart(file: &str, kind: &str, enable: bool) -> String {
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

pub fn json_err(s: &str) -> String { json_obj(vec![("ok".into(), "false".into()), ("error".into(), jstr(s))]) }

// ---------- Packages ----------

pub fn packages_list(q: &str) -> String {
    let ql = q.trim().to_lowercase();
    let matches = |name: &str, desc: &str| ql.is_empty() || name.to_lowercase().contains(&ql) || desc.to_lowercase().contains(&ql);
    let mut items = Vec::new();

    // 1. Установленные пакеты dpkg + оставшиеся конфигурационные файлы (rc)
    let out = run("dpkg-query", &["-f", "${binary:Package}\t${Version}\t${Installed-Size}\t${Status}\t${binary:Summary}\n", "-W"]);
    for line in out.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 5 { continue; }
        let installed = cols[3].contains("install ok installed");
        let residual = cols[3].contains("config-files");
        if !installed && !residual { continue; }
        if !matches(cols[0], cols[4]) { continue; }
        items.push(json_obj(vec![
            ("id".into(), if residual { jstr(&format!("resid:{}", cols[0])) } else { jstr(cols[0]) }),
            ("name".into(), jstr(cols[0])),
            ("version".into(), jstr(cols[1])),
            ("size_kb".into(), cols[2].parse::<u64>().unwrap_or(0).to_string()),
            ("description".into(), jstr(if residual { "Остатки конфигурации — удалить полностью (purge)" } else { cols[4] })),
            ("source".into(), jstr(if residual { "остатки dpkg" } else { "dpkg / apt" })),
        ]));
    }

    // 2. Пакеты Snap
    let snap = run("snap", &["list"]);
    for line in snap.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 { continue; }
        let (name, ver, notes) = (cols[0], cols[1], cols[3]);
        if !matches(name, "") { continue; }
        items.push(json_obj(vec![
            ("id".into(), jstr(&format!("snap:{}", name))),
            ("name".into(), jstr(name)),
            ("version".into(), jstr(ver)),
            ("size_kb".into(), "0".into()),
            ("description".into(), jstr(&format!("Snap-пакет ({})", notes))),
            ("source".into(), jstr("snap")),
        ]));
    }

    // 3. Приложения Flatpak
    let flat = run("flatpak", &["list", "--app", "--columns=application,name,version,size"]);
    for line in flat.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 3 { continue; }
        let (app, name, ver) = (cols[0], cols[1], cols[2]);
        if !matches(name, app) { continue; }
        items.push(json_obj(vec![
            ("id".into(), jstr(&format!("flatpak:{}", app))),
            ("name".into(), jstr(name)),
            ("version".into(), jstr(ver)),
            ("size_kb".into(), "0".into()),
            ("description".into(), jstr(app)),
            ("source".into(), jstr("flatpak")),
        ]));
    }

    items.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    json_arr(items)
}

fn valid_pkg(s: &str) -> bool {
    !s.is_empty() && s.len() <= 180 && s.chars().all(|c| c.is_ascii_alphanumeric() || "+-._:@".contains(c))
}

pub fn package_remove(id: &str) -> String {
    if let Some(name) = id.strip_prefix("snap:") {
        if !valid_pkg(name) { return json_err("Недопустимое имя snap"); }
        // snap remove требуют root; --purge удаляет и сохранённые данные приложения.
        let o = Command::new("pkexec").args(["snap", "remove", "--purge", name]).output();
        let r = pkexec_result(o, &format!("snap remove --purge {}", name));
        if r.contains("\"ok\":\"true\"") { return r; }
        // Запасной вариант без --purge (старые версии snapd)
        let o2 = Command::new("pkexec").args(["snap", "remove", name]).output();
        let r2 = pkexec_result(o2, &format!("snap remove {}", name));
        return json_obj(vec![("ok".into(), if r2.contains("\"ok\":\"true\"") {"true"} else {"false"}.into()),
            ("output".into(), jstr(&format!("{}\n{}", r, r2)))]);
    }
    if let Some(app) = id.strip_prefix("flatpak:") {
        if !valid_pkg(app) { return json_err("Недопустимое имя flatpak"); }
        let o = Command::new("flatpak").args(["uninstall", "-y", app]).output();
        let ok = match &o { Ok(x) => x.status.success(), Err(_) => false };
        if ok { return json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr(&format!("Удалён Flatpak: {}", app)))]) }
        let o2 = Command::new("pkexec").args(["flatpak", "uninstall", "-y", app]).output();
        return pkexec_result(o2, &format!("Flatpak {}", app));
    }
    if let Some(pkg) = id.strip_prefix("resid:") {
        if !valid_pkg(pkg) { return json_err("Недопустимое имя пакета"); }
        let o = Command::new("pkexec").args(["dpkg", "--purge", "--", pkg]).output();
        return pkexec_result(o, &format!("очистка остатков {}", pkg));
    }
    if !valid_pkg(id) { return json_err("Недопустимое имя пакета"); }
    // Полное удаление: purge (пакет + конфиги) + autoremove (неиспользуемые зависимости)
    let o = Command::new("pkexec").args(["apt-get", "purge", "-y", "--", id]).output();
    let r = pkexec_result(o, &format!("purge {}", id));
    if r.contains("\"ok\":\"false\"") { return r; }
    let o2 = Command::new("pkexec").args(["apt-get", "autoremove", "-y"]).output();
    let r2 = pkexec_result(o2, "autoremove");
    json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr(&format!("{}\n{}", r, r2)))])
}

fn pkexec_result(o: std::io::Result<std::process::Output>, label: &str) -> String {
    match o {
        Ok(x) => {
            let mut msg = format!("{}\n{}", String::from_utf8_lossy(&x.stdout), String::from_utf8_lossy(&x.stderr));
            msg = msg.trim().to_string();
            json_obj(vec![("ok".into(), if x.status.success() { "true" } else { "false" }.into()),
                ("output".into(), jstr(&format!("{}: {}", label, msg)))])
        }
        Err(e) => json_err(&format!("pkexec недоступен: {}", e)),
    }
}

// ---------- Junk ----------

pub fn junk_targets() -> Vec<(String, String, PathBuf)> {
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

pub fn dir_size(p: &Path) -> (u64, u64) {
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

pub fn dir_size_excluding(p: &Path, excluded: &Path) -> (u64, u64) {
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

pub fn junk_scan() -> String {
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

pub fn junk_clean(keys_csv: &str) -> String {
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

pub fn services_list() -> String {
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

pub fn service_action(name: &str, action: &str) -> String {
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

pub fn tweaks_list() -> String {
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

pub fn tweak_set(schema: &str, key: &str, value: &str) -> String {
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


// ---------- Антивирус (бесплатный, без рекламы и фоновых служб) ----------
// Linux: ClamAV по требованию (устанавливается отдельно: sudo apt install clamav).
pub fn antivirus_status() -> String {
    let which = crate::run("which", &["clamscan"]);
    if which.trim().is_empty() {
        return json_obj(vec![
            ("installed".into(), "false".into()),
            ("engine".into(), jstr("ClamAV")),
            ("output".into(), jstr("ClamAV не установлен. Установить: sudo apt install clamav\nБесплатный антивирус с открытым кодом, без рекламы и фоновых служб.")),
        ]);
    }
    let ver = crate::first_line(&crate::run("clamscan", &["--version"]));
    let db = ["/var/lib/clamav/main.cvd", "/var/lib/clamav/daily.cvd", "/var/lib/clamav/main.cud", "/var/lib/clamav/daily.cud"]
        .iter().find(|p| Path::new(p).exists()).map(|p| (*p).to_string()).unwrap_or_else(|| "базы не загружены (sudo freshclam)".into());
    json_obj(vec![
        ("installed".into(), "true".into()),
        ("engine".into(), jstr("ClamAV")),
        ("output".into(), jstr(&format!("{}\nБазы: {}", ver, db))),
    ])
}

pub fn antivirus_scan(kind: &str) -> String {
    if crate::run("which", &["clamscan"]).trim().is_empty() {
        return json_err("ClamAV не установлен. Выполните: sudo apt install clamav && sudo freshclam");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home".into());
    let target = if kind == "full" { "/" } else { &home };
    let mut args = vec!["-r", "-i", "--summary", "--exclude-dir=^/proc/", "--exclude-dir=^/sys/", "--exclude-dir=^/dev/", "--exclude-dir=^/run/", target];
    if kind == "full" { args.push("--exclude-dir=^/home/"); }
    let o = Command::new("clamscan").args(&args).output();
    match o {
        Ok(x) => {
            let mut msg = format!("{}\n{}", String::from_utf8_lossy(&x.stdout), String::from_utf8_lossy(&x.stderr));
            msg = msg.trim().to_string();
            if msg.is_empty() { msg = "Проверка завершена, угроз не обнаружено.".into(); }
            json_obj(vec![("ok".into(), if x.status.code() == Some(0) || x.status.code() == Some(1) {"true"} else {"false"}.into()),
                ("output".into(), jstr(&msg))])
        }
        Err(e) => json_err(&format!("Не удалось запустить clamscan: {}", e)),
    }
}

pub fn antivirus_update() -> String {
    let o = Command::new("pkexec").args(["freshclam"]).output();
    pkexec_result(o, "Обновление баз ClamAV")
}
