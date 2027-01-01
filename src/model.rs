// Общая модель данных: источники и действия, независимые от графического бэкенда.
use std::collections::HashMap;
use crate::{fmt_size, jstr, json_arr, json_err, json_obj, json_objects};

#[derive(Clone, Debug)]
pub struct SysInfo {
    pub os: String, pub kernel: String, pub arch: String, pub host: String,
    pub uptime: String, pub disk: String, pub disk_pct: u32,
    pub mem_total_mb: u64, pub mem_avail_mb: u64,
    pub packages: usize, pub desktop: String, pub user: String,
    pub is_win: bool,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub desc: String,
    pub meta: String,
    pub badge: String,
    pub icon: String,
    pub enabled: bool,
    pub kind: String, // info | toggle | check | remove | service | tweak_bool | tweak_str
}

impl Row {
    pub fn text_id(m: &HashMap<String, String>, keys: &[&str]) -> String {
        for k in keys { if let Some(v) = m.get(*k) { if !v.is_empty() { return v.clone(); } } }
        String::new()
    }
    pub fn bool_of(m: &HashMap<String, String>, key: &str, default: bool) -> bool {
        match m.get(key).map(|s| s.as_str()) {
            Some("true") | Some("1") | Some("active") => true,
            Some("false") | Some("0") => false,
            _ => default,
        }
    }
}

#[cfg(not(windows))] fn src_system() -> String { crate::lin::system_info() }
#[cfg(windows)] fn src_system() -> String { crate::win::system_info() }
#[cfg(not(windows))] fn src_autostart() -> String { crate::lin::autostart_list() }
#[cfg(windows)] fn src_autostart() -> String { crate::win::autostart() }
#[cfg(not(windows))] fn src_junk() -> String { crate::lin::junk_scan() }
#[cfg(windows)] fn windows_dir_size(p: &std::path::Path) -> (u64, u64) {
    if p.is_file() { return (std::fs::metadata(p).map(|m| m.len()).unwrap_or(0), 1); }
    let mut size = 0u64; let mut count = 0u64;
    if let Ok(entries) = std::fs::read_dir(p) {
        for e in entries.flatten() {
            let (s, c) = windows_dir_size(&e.path());
            size += s; count += c;
        }
    }
    (size, count)
}
#[cfg(windows)] fn src_junk() -> String {
    json_arr(crate::win::junk_targets().into_iter().map(|(key, label, path)| {
        let (size, files) = windows_dir_size(&path);
        json_obj(vec![("key".into(), jstr(&key)), ("label".into(), jstr(&label)),
            ("path".into(), jstr(&path.to_string_lossy())), ("size".into(), size.to_string()),
            ("files".into(), files.to_string())])
    }).collect())
}
#[cfg(not(windows))] fn src_packages(q: &str) -> String { crate::lin::packages_list(q) }
#[cfg(windows)] fn src_packages(q: &str) -> String { crate::win::packages(q) }
#[cfg(not(windows))] fn src_services() -> String { crate::lin::services_list() }
#[cfg(windows)] fn src_services() -> String { crate::win::services() }
#[cfg(not(windows))] fn src_tweaks() -> String { crate::lin::tweaks_list() }
#[cfg(windows)] fn src_tweaks() -> String { crate::win::tweaks() }
#[cfg(not(windows))] fn src_env() -> String { crate::lin::env_info() }
#[cfg(windows)] fn src_env() -> String {
    let keys = ["USERPROFILE", "LOCALAPPDATA", "APPDATA", "WINDIR", "PATH", "TEMP", "TMP", "USERNAME", "COMPUTERNAME", "OS"];
    json_arr(keys.iter().map(|k| json_obj(vec![("key".into(), jstr(k)), ("value".into(), jstr(&std::env::var(k).unwrap_or_default()))])).collect())
}

pub fn system() -> SysInfo {
    let m = crate::json_map(&src_system());
    let g = |k: &str| m.get(k).cloned().unwrap_or_default();
    let disk_pct = g("disk").match_indices('%').next().map(|(i, _)| {
        let s = &g("disk")[..i];
        s.rsplit(|c: char| !c.is_ascii_digit()).next().unwrap_or("0").parse().unwrap_or(0)
    }).unwrap_or(0);
    let mem_total_mb = g("mem_total_mb").parse().unwrap_or(0);
    let mem_avail_mb = g("mem_avail_mb").parse().unwrap_or(0);
    SysInfo {
        os: g("os"), kernel: g("kernel"), arch: g("arch"), host: g("host"),
        uptime: g("uptime"), disk: g("disk"), disk_pct,
        mem_total_mb, mem_avail_mb,
        packages: g("packages").parse().unwrap_or(0),
        desktop: g("desktop"), user: g("user"),
        is_win: cfg!(windows),
    }
}

pub fn autostart() -> Vec<Row> {
    json_objects(&src_autostart()).into_iter().map(|m| {
        let enabled = Row::bool_of(&m, "enabled", true);
        let kind = if m.contains_key("run_key") {
            format!("{}|{}", m.get("hive").map(|s| s.as_str()).unwrap_or("HKCU"), m.get("run_key").map(|s| s.as_str()).unwrap_or("Run"))
        } else if m.get("system").map(|s| s.as_str()) == Some("true") { "system".into() } else { "user".into() };
        let base = Row::text_id(&m, &["file", "name"]);
        let id = if cfg!(windows) { format!("{}\x01{}", base, kind) } else { base };
        let desc = Row::text_id(&m, &["desc", "description", "file_info", "comment"]);
        let meta = Row::text_id(&m, &["path", "exec", "cmd"]);
        Row { id, kind: "toggle".into(), enabled,
            title: Row::text_id(&m, &["name"]), desc, meta,
            badge: if enabled { "вкл" } else { "выкл" }.into(),
            icon: Row::text_id(&m, &["icon", "icon_path"]) }
    }).collect()
}

pub fn junk() -> Vec<Row> {
    json_objects(&src_junk()).into_iter().map(|m| {
        let size: u64 = m.get("size").and_then(|s| s.parse().ok()).unwrap_or(0);
        let files = m.get("files").cloned().unwrap_or_default();
        Row { id: m.get("key").cloned().unwrap_or_default(),
            title: Row::text_id(&m, &["label"]),
            desc: Row::text_id(&m, &["path"]),
            meta: format!("{} файлов", files),
            badge: fmt_size(size),
            icon: "user-trash".into(),
            enabled: size > 0,
            kind: "check".into() }
    }).collect()
}

pub fn packages(q: &str) -> Vec<Row> {
    json_objects(&src_packages(q)).into_iter().map(|m| {
        let size_kb: u64 = m.get("size_kb").and_then(|s| s.parse().ok()).unwrap_or(0);
        let title = Row::text_id(&m, &["name", "display_name"]);
        let src = m.get("source").cloned().unwrap_or_default();
        let desc = Row::text_id(&m, &["description", "summary"]);
        let meta = format!("{} • {}", src, Row::text_id(&m, &["id", "version"]));
        Row { id: Row::text_id(&m, &["id", "name"]),
            title, desc, meta,
            badge: if size_kb > 0 { fmt_size(size_kb * 1024) } else { m.get("version").cloned().unwrap_or_default() },
            icon: Row::text_id(&m, &["icon"]),
            enabled: true,
            kind: "remove".into() }
    }).collect()
}

pub fn services() -> Vec<Row> {
    let q = services_query();
    let _ = q;
    json_objects(&src_services()).into_iter().map(|m| {
        let active = Row::bool_of(&m, "active", false);
        Row { id: Row::text_id(&m, &["name"]),
            title: Row::text_id(&m, &["display", "name"]),
            desc: Row::text_id(&m, &["description"]),
            meta: Row::text_id(&m, &["sub"]),
            badge: if active { if cfg!(windows) { "running" } else { "active" }.into() } else { m.get("sub").cloned().unwrap_or_else(|| "остановлена".into()) },
            icon: "applications-system".into(),
            enabled: active,
            kind: "service".into() }
    }).collect()
}
fn services_query() -> String { String::new() }

pub fn tweaks() -> Vec<Row> {
    json_objects(&src_tweaks()).into_iter().map(|m| {
        let kind = m.get("kind").cloned().unwrap_or_default();
        let val = m.get("value").cloned().unwrap_or_default();
        let is_bool = kind == "bool";
        Row { id: format!("{}|{}|{}", m.get("schema").cloned().unwrap_or_default(), Row::text_id(&m, &["key"]), kind),
            title: Row::text_id(&m, &["title"]),
            desc: Row::text_id(&m, &["desc", "description"]),
            meta: Row::text_id(&m, &["schema"]) + " " + &Row::text_id(&m, &["key"]),
            badge: if is_bool { String::new() } else { val.clone() },
            icon: "preferences-system".into(),
            enabled: is_bool && (val == "true" || val == "1"),
            kind: if is_bool { "tweak_bool" } else { "tweak_str" }.into() }
    }).collect()
}

pub fn env() -> Vec<Row> {
    json_objects(&src_env()).into_iter().map(|m| Row {
        id: Row::text_id(&m, &["key"]),
        title: Row::text_id(&m, &["key"]),
        desc: Row::text_id(&m, &["value"]),
        meta: String::new(), badge: String::new(),
        icon: "utilities-terminal".into(),
        enabled: false, kind: "info".into(),
    }).collect()
}

pub fn antivirus() -> Vec<Row> {
    vec![Row {
        id: "antivirus".into(),
        title: format!("Встроенный сканер Lin Organizer — {} сигнатур", crate::av::SIGNATURES.len()),
        desc: "Вшит в приложение: сигнатуры и эвристики, без внешних программ, обновлений из сети и рекламы".into(),
        meta: "Проверка только по кнопке, не нагружает ПК в простое".into(),
        badge: "вшит".into(),
        icon: "security-high".into(),
        enabled: true,
        kind: "info".into(),
    }]
}

pub fn registry(q: &str) -> Vec<Row> { crate::extra::registry(q) }
pub fn broken_links() -> Vec<Row> { crate::extra::broken_links() }
pub fn file_scan(dir: &str) -> Vec<Row> { crate::extra::file_scan(dir) }
pub fn processes() -> Vec<Row> { crate::extra::processes() }

pub fn act(action: &str, id: &str, arg: &str) -> (bool, String) {
    if unsafe { crate::DRY_RUN } {
        return (true, format!("СУХОЙ ПРОГОН: {} [id={}] [arg={}] — ничего не изменено", action, id, arg));
    }
    let r = match action {
        "autostart_toggle" => {
            let enable = arg.starts_with('1');
            #[cfg(windows)] {
                let parts: Vec<&str> = id.split('\x01').collect();
                if parts.len() < 2 { json_err("Некорректная запись") }
                else { crate::win::toggle_autostart(parts[0], parts[1], enable) }
            }
            #[cfg(not(windows))] {
                let src_kind = arg.split('|').nth(1).unwrap_or("user");
                crate::lin::toggle_autostart(id, src_kind, enable)
            }
        }
        "junk_clean" => {
            #[cfg(windows)] { crate::win::clean_junk(id) }
            #[cfg(not(windows))] { crate::lin::junk_clean(id) }
        }
        "package_remove" => {
            #[cfg(windows)] { crate::win::remove_package(id) }
            #[cfg(not(windows))] { crate::lin::package_remove(id) }
        }
        "service_action" => {
            #[cfg(windows)] { crate::win::service_action(id, arg) }
            #[cfg(not(windows))] { crate::lin::service_action(id, arg) }
        }
        "tweak_set" => {
            #[cfg(windows)] { crate::win::tweak_set(id, arg) }
            #[cfg(not(windows))] {
                let parts: Vec<&str> = id.splitn(3, '|').collect();
                if parts.len() < 3 { json_err("Некорректный ключ") }
                else { crate::lin::tweak_set(parts[0], parts[1], arg) }
            }
        }
        "catalog_refresh" => {
            let entries: Vec<(String, String)> = autostart().into_iter().map(|r| (r.title, r.icon)).collect();
            let (d, i) = crate::catalog::refresh(&entries);
            json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr(&format!("Обновлено описаний: {}, иконок: {}", d, i)))])
        }
        "antivirus_scan" => crate::av::scan(arg == "full"),
        "antivirus_update" => json_obj(vec![("ok".into(), "true".into()),
            ("output".into(), jstr("Встроенные сигнатуры обновляются вместе с приложением — внешние базы не требуются."))]),
        "registry_set" => { let (ok, msg) = crate::extra::registry_set(id, arg); json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(&msg))]) }
        "registry_export" => { let (ok, msg) = crate::extra::registry_export(arg); json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(&msg))]) }
        "registry_import" => { let (ok, msg) = crate::extra::registry_import(arg); json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(&msg))]) }
        "file_scan" => json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr("Сканирование завершено"))]),
        "files_delete" => { let (ok, msg) = crate::extra::delete_files(id); json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(&msg))]) }
        "process_kill" => { let (ok, msg) = crate::extra::process_kill(id); json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(&msg))]) }
        "catalog_search" => {
            let (d, i, online) = crate::catalog::status();
            json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr(&format!("Каталог: {} описаний, {} иконок, {}", d, i, if online { "онлайн" } else { "офлайн" })))])
        }
        _ => json_err("Неизвестное действие"),
    };
    let m = crate::json_map(&r);
    (m.get("ok").map(|s| s == "true").unwrap_or(false),
     m.get("output").or_else(|| m.get("error")).cloned().unwrap_or_else(|| r.clone()))
}

/// Нера破坏ный самопроверочный режим: только чтение данных, без единого изменения системы.
pub fn self_check() {
    let s = system();
    println!("СИСТЕМА: {} | {} | {} | {} | ОЗУ {} МБ свободно из {} МБ | пакетов {} | диск {}",
        s.os, s.kernel, s.arch, s.host, s.mem_avail_mb, s.mem_total_mb, s.packages, s.disk);
    let a = autostart(); println!("АВТОЗАГРУЗКА: {} записей", a.len());
    for r in a.iter().take(5) { println!("  - {} [{}] {}", r.title, r.badge, r.desc.chars().take(70).collect::<String>()); }
    let j = junk(); println!("МУСОР: {} категорий, всего {}", j.len(), fmt_size(j.iter().filter_map(|r| r.badge.split(' ').next().and_then(|x| x.replace(',', ".").parse::<f64>().ok()).map(|v| (v * match r.badge.split(' ').nth(1) { Some("КБ") => 1024.0, Some("МБ") => 1048576.0, Some("ГБ") => 1073741824.0, _ => 1.0 }) as u64)).sum::<u64>()));
    for r in &j { println!("  - {}: {} ({})", r.title, r.badge, r.meta); }
    let p = packages(""); println!("ПРОГРАММЫ/ПАКЕТЫ: {} записей", p.len());
    for r in p.iter().take(8) { println!("  - {} | {} | {} | {}", r.title, r.badge, r.meta, r.desc.chars().take(60).collect::<String>()); }
    let sv = services(); println!("СЛУЖБЫ: {} записей", sv.len());
    for r in sv.iter().take(5) { println!("  - {} [{}]", r.title, r.badge); }
    let tw = tweaks(); println!("НАСТРОЙКИ: {} записей", tw.len());
    let ev = env(); println!("ОКРУЖЕНИЕ: {} записей", ev.len());
    let (d, i, online) = crate::catalog::status();
    println!("КАТАЛОГ: {} описаний, {} иконок, {}", d, i, if online { "онлайн" } else { "офлайн" });
    let rg = registry(""); println!("РЕЕСТР/НАСТРОЙКИ: {} записей", rg.len());
    let bl = broken_links(); println!("БИТЫЕ ССЫЛКИ: {}", bl.len());
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
    let du = file_scan(&home); println!("ФАЙЛЫ (дубликаты/крупные): {} записей", du.len());
    let pr = processes(); println!("ПРОЦЕССЫ: {}", pr.len());
    // Три прохода проверки целостности всех источников данных
    for pass in 1..=3 {
        let counts = [system().os.len(), autostart().len(), junk().len(), packages("").len(),
            services().len(), tweaks().len(), env().len(), antivirus().len(),
            registry("").len(), broken_links().len(), file_scan(&home).len(), processes().len()];
        assert!(counts[0] > 0, "пустая ОС");
        assert!(counts[1] > 0 && counts[3] > 0 && counts[7] > 0 && counts[11] > 0, "пустые данные на проходе {}", pass);
        println!("ПРОХОД {}/3: все 12 источников загружены без паник (записи: {})", pass, counts[3]);
    }
    println!("ПРОВЕРКА ЗАВЕРШЕНА: только чтение, изменения системы не выполнялись.");
}
