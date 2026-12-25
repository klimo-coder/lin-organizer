// Windows equivalents of Linux system facilities (std-only, no external crates).
use crate::{jstr, json_arr, json_obj, run};

fn ps(script: &str) -> String {
    let mut out = String::new();
    for line in script.lines() { out.push_str(line); out.push(' '); }
    run("powershell", &["-NoProfile", "-NonInteractive", "-Command", &out])
}

pub fn system_info() -> String {
    let os = ps("(Get-CimInstance Win32_OperatingSystem).Caption").trim().to_string();
    let ver = ps("(Get-CimInstance Win32_OperatingSystem).Version").trim().to_string();
    let arch = std::env::var("PROCESSOR_ARCHITECTURE").unwrap_or_else(|_| "x86_64".into());
    let host = std::env::var("COMPUTERNAME").unwrap_or_default();
    let disk = ps("$d=Get-PSDrive C; '{0:N1} ГБ свободно из {1:N1} ГБ' -f ($d.Free/1GB),(($d.Free+$d.Used)/1GB)").trim().to_string();
    let mem = ps("$m=Get-CimInstance Win32_OperatingSystem; '{0}|{1}' -f [math]::Round($m.TotalVisibleMemorySize/1024),[math]::Round($m.FreePhysicalMemory/1024)").trim().to_string();
    let parts: Vec<&str> = mem.split('|').collect();
    let total = parts.first().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let avail = parts.get(1).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let pkgs = run("winget", &["list", "--accept-source-agreements"]).lines().count().saturating_sub(2);
    json_obj(vec![
        ("os".into(), jstr(&os)), ("kernel".into(), jstr(&format!("Windows {}", ver))),
        ("arch".into(), jstr(&arch)), ("host".into(), jstr(&host)),
        ("uptime".into(), jstr(&ps("(Get-Date) - (Get-CimInstance Win32_OperatingSystem).LastBootUpTime | ForEach-Object { '{0} дн, {1} ч, {2} мин' -f $_.Days,$_.Hours,$_.Minutes }").trim())),
        ("disk".into(), jstr(&disk)),
        ("mem_total_mb".into(), total.to_string()), ("mem_avail_mb".into(), avail.to_string()),
        ("packages".into(), pkgs.to_string()), ("desktop".into(), jstr("Windows Shell")),
        ("user".into(), jstr(&std::env::var("USERNAME").unwrap_or_default())),
    ])
}

pub fn autostart() -> String {
    let mut items = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (hive, label, system) in [
        ("HKCU", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", false),
        ("HKLM", "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", true),
    ] {
        let out = run("reg", &["query", label]);
        for line in out.lines().skip(1) {
            let line = line.trim();
            if let Some((name, rest)) = line.split_once("REG_") {
                let name = name.trim();
                if name.is_empty() || !seen.insert(format!("{}-{}", hive, name)) { continue; }
                let cmd = rest.split_once("    ").map(|(_, v)| v.trim()).unwrap_or("").to_string();
                let icon = if name.to_lowercase().contains("security") || name.to_lowercase().contains("defender") { "security-high" }
                    else if name.to_lowercase().contains("audio") || name.to_lowercase().contains("sound") { "audio-card" }
                    else { "applications-system" };
                let file_info = format!("Запись реестра Windows {}\\...\\Run с именем «{}»: команда выполняется автоматически при входе пользователя в Windows.", hive, name);
                let desc = crate::catalog::wiki_cached(name)
                    .or_else(|| crate::catalog::builtin_explanation(name).map(|s| s.to_string()))
                    .unwrap_or_else(|| "Запись автозагрузки Windows (реестр Run).".into());
                items.push(json_obj(vec![
                    ("file".into(), jstr(name)), ("name".into(), jstr(name)),
                    ("icon".into(), jstr(icon)),
                    ("icon_url".into(), jstr(&format!("/api/icon?name={}&label={}", crate::urlenc(icon), crate::urlenc(name)))),
                    ("desc".into(), jstr(&desc)),
                    ("source".into(), jstr("windows-registry")),
                    ("file_info".into(), jstr(&file_info)),
                    ("exec".into(), jstr(&cmd)), ("comment".into(), jstr("")),
                    ("enabled".into(), "true".into()),
                    ("system".into(), if system {"true"} else {"false"}.into()),
                    ("path".into(), jstr(label)),
                    ("hive".into(), jstr(hive)),
                ]));
            }
        }
    }
    json_arr(items)
}

pub fn toggle_autostart(name: &str, hive: &str, enable: bool) -> String {
    if name.is_empty() || name.contains('"') || !["HKCU", "HKLM"].contains(&hive) { return crate::json_err("Invalid entry"); }
    let key = format!("{}\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", hive);
    let res = if enable {
        // re-enable: use stored value in LinOrganizer backup if present
        let backup = run("reg", &["query", "HKCU\\Software\\LinOrganizer\\StartupBackup", "/v", name]);
        let val = backup.lines().find(|l| l.contains("REG_SZ")).and_then(|l| l.split_once("REG_SZ")).map(|(_, v)| v.trim()).unwrap_or("");
        if val.is_empty() { crate::json_err("Нет сохранённой команды для восстановления") }
        else { let out = run("reg", &["add", &key, "/v", name, "/t", "REG_SZ", "/d", val, "/f"]); crate::json_obj(vec![("ok".into(), if out.contains("successful") {"true"} else {"false"}.into()), ("output".into(), jstr(&out))]) }
    } else {
        let out = run("reg", &["query", &key, "/v", name]);
        let val = out.lines().find(|l| l.contains("REG_SZ")).and_then(|l| l.split_once("REG_SZ")).map(|(_, v)| v.trim()).unwrap_or("");
        if !val.is_empty() {
            run("reg", &["add", "HKCU\\Software\\LinOrganizer\\StartupBackup", "/v", name, "/t", "REG_SZ", "/d", val, "/f"]);
        }
        let del = if hive == "HKLM" {
            ps(&format!("Start-Process reg.exe -ArgumentList 'delete \"{}\" /v \"{}\" /f' -Verb RunAs", key, name))
        } else {
            run("reg", &["delete", &key, "/v", name, "/f"])
        };
        crate::json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr(&del))])
    };
    let _ = res;
    crate::json_obj(vec![("ok".into(), "true".into()), ("enabled".into(), if enable {"true"} else {"false"}.into())])
}

fn json_field(obj: &str, field: &str) -> String {
    let key = format!("\"{}\"", field);
    let Some(pos) = obj.find(&key) else { return String::new() };
    let rest = &obj[pos + key.len()..];
    let Some(c) = rest.find(':') else { return String::new() };
    let after = rest[c + 1..].trim_start();
    if !after.starts_with('"') { return String::new(); }
    crate::parse_json_string(after)
}

fn json_objects(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(pos) = rest.find('{') {
        let Some(end) = rest[pos..].find('}') else { break };
        out.push(rest[pos..pos + end + 1].to_string());
        rest = &rest[pos + end + 1..];
    }
    out
}

pub fn packages(q: &str) -> String {
    let out = ps("Get-Package | Select-Object Name,Version | ConvertTo-Json -Compress");
    let items: Vec<String> = json_objects(&out).into_iter().map(|o| {
        let name = json_field(&o, "Name");
        let ver = json_field(&o, "Version");
        json_obj(vec![
            ("name".into(), jstr(&name)), ("version".into(), jstr(&ver)),
            ("size_kb".into(), "0".into()), ("description".into(), jstr("Установленное приложение Windows (Get-Package)")),
        ])
    }).filter(|_| true).collect();
    let filtered: Vec<String> = items.into_iter().filter(|o| q.is_empty() || o.to_lowercase().contains(&q.to_lowercase())).collect();
    json_arr(filtered)
}

pub fn remove_package(name: &str) -> String {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || " .-_+".contains(c)) { return crate::json_err("Invalid name"); }
    let out = ps(&format!("Start-Process winget.exe -ArgumentList 'uninstall --id \"{}\" --silent' -Verb RunAs -Wait", name));
    crate::json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr(&out))])
}

pub fn junk_targets() -> Vec<(String, String, std::path::PathBuf)> {
    let mut v = vec![];
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let p = std::path::PathBuf::from(&local);
        v.push(("temp".into(), "Временные файлы пользователя".into(), p.join("Temp")));
        v.push(("cache".into(), "Кэш приложений (INetCache)".into(), p.join("Microsoft\\Windows\\INetCache")));
        v.push(("thumbcache".into(), "Кэш миниатюр (Explorer)".into(), p.join("Microsoft\\Windows\\Explorer")));
    }
    v.push(("win_temp".into(), "Системный Temp (C:\\Windows\\Temp)".into(), std::path::PathBuf::from("C:\\Windows\\Temp")));
    v
}

pub fn clean_junk(keys_csv: &str) -> String {
    let sel: Vec<&str> = keys_csv.split(',').map(|s| s.trim()).collect();
    let mut rep = Vec::new();
    for (key, label, path) in junk_targets() {
        if !sel.contains(&key.as_str()) { continue; }
        let _ = std::fs::remove_dir_all(&path);
        let _ = std::fs::create_dir_all(&path);
        rep.push(format!("Очищено: {}", label));
    }
    rep.join("\n")
}

pub fn services() -> String {
    let out = ps("Get-Service | Select-Object -First 120 Name,Status,DisplayName | ConvertTo-Json -Compress");
    let items: Vec<String> = json_objects(&out).into_iter().map(|o| {
        let name = json_field(&o, "Name");
        let status = json_field(&o, "Status");
        let disp = json_field(&o, "DisplayName");
        json_obj(vec![
            ("name".into(), jstr(&name)), ("active".into(), if status.contains("Running") {"true"} else {"false"}.into()),
            ("sub".into(), jstr(&status)), ("description".into(), jstr(&disp)),
        ])
    }).collect();
    json_arr(items)
}

pub fn service_action(name: &str, action: &str) -> String {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) { return crate::json_err("Invalid service"); }
    let verb = match action { "start" => "Start-Service", "stop" => "Stop-Service", "restart" => "Restart-Service", _ => return crate::json_err("Invalid action") };
    let inner = format!("{} -Name '{}'", verb, name).replace('"', "'");
    let out = ps(&format!("Start-Process powershell.exe -ArgumentList '-Command \"{}\"' -Verb RunAs -Wait", inner));
    crate::json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr(&out))])
}

pub fn tweaks() -> String {
    let defs = [
        ("Показывать расширения файлов", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "HideFileExt", "bool", "1 = скрывать"),
        ("Показывать скрытые файлы", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "Hidden", "bool", "1 = показывать"),
        ("Тёмная тема приложений", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme", "bool", "0 = тёмная"),
        ("Тёмная тема системы", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "SystemUsesLightTheme", "bool", "0 = тёмная"),
    ];
    let items: Vec<String> = defs.iter().map(|(title, path, key, kind, note)| {
        let val = run("reg", &["query", path, "/v", key]).lines().find(|l| l.contains("REG_DWORD")).and_then(|l| l.split_whitespace().last()).unwrap_or("").to_string();
        json_obj(vec![
            ("title".into(), jstr(title)), ("schema".into(), jstr(path)),
            ("key".into(), jstr(key)), ("kind".into(), jstr(*kind)),
            ("value".into(), jstr(if val.is_empty() { note } else { &val })),
        ])
    }).collect();
    json_arr(items)
}

pub fn tweak_set(key: &str, value: &str) -> String {
    let map = [
        ("HideFileExt", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"),
        ("Hidden", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"),
        ("AppsUseLightTheme", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        ("SystemUsesLightTheme", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
    ];
    let Some((_, path)) = map.iter().find(|(k, _)| *k == key) else { return crate::json_err("Unknown tweak"); };
    let v = if key.contains("Theme") && value == "true" { "0" } else if key.contains("Theme") { "1" } else if value == "true" { "1" } else { "0" };
    let out = run("reg", &["add", path, "/v", key, "/t", "REG_DWORD", "/d", v, "/f"]);
    crate::json_obj(vec![("ok".into(), "true".into()), ("output".into(), jstr(&out))])
}
