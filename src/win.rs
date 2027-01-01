// Windows equivalents of Linux system facilities (std-only, no external crates).
use crate::{first_line, jstr, json_arr, json_obj, run, urlenc, catalog, json_err};

fn ps(script: &str) -> String {
    // Run a single-line PowerShell command (best-effort; prefer run("reg"/"sc") when possible).
    run("powershell", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
}

fn has_cmd(cmd: &str) -> bool {
    std::process::Command::new("where").arg(cmd).output().map(|o| o.status.success()).unwrap_or(false)
}

fn human_size(bytes: u64) -> String {
    const KB: u64 = 1024; const MB: u64 = 1024 * KB; const GB: u64 = 1024 * MB;
    if bytes >= GB { format!("{:.1} ГБ", bytes as f64 / GB as f64) }
    else if bytes >= MB { format!("{:.1} МБ", bytes as f64 / MB as f64) }
    else if bytes >= KB { format!("{:.1} КБ", bytes as f64 / KB as f64) }
    else { format!("{} Б", bytes) }
}

pub fn system_info() -> String {
    let os = run("cmd", &["/C", "ver"]).trim().to_string();
    let os_name = run("reg", &["query", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "/v", "ProductName"])
        .lines().find(|l| l.contains("ProductName")).and_then(|l| l.rsplit("    ").next()).unwrap_or(&os).trim().to_string();
    let ver = run("reg", &["query", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "/v", "DisplayVersion"])
        .lines().find(|l| l.contains("DisplayVersion")).and_then(|l| l.rsplit("    ").next()).unwrap_or("").trim().to_string();
    let build = run("reg", &["query", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "/v", "CurrentBuildNumber"])
        .lines().find(|l| l.contains("CurrentBuildNumber")).and_then(|l| l.rsplit("    ").next()).unwrap_or("").trim().to_string();
    let arch = std::env::var("PROCESSOR_ARCHITECTURE").unwrap_or_else(|_| "x86_64".into());
    let host = std::env::var("COMPUTERNAME").unwrap_or_default();
    let user = std::env::var("USERNAME").unwrap_or_default();

    // Memory/disk/boot via PowerShell CIM (wmic removed in modern Windows 11)
    let cim = ps("$m=Get-CimInstance Win32_OperatingSystem; $d=Get-CimInstance Win32_LogicalDisk -Filter \"DeviceID='C:'\"; 'MEM|{0}|{1}|DISK|{2}|{3}|BOOT|{4}' -f $m.TotalVisibleMemorySize,$m.FreePhysicalMemory,$d.Size,$d.FreeSpace,$m.LastBootUpTime.ToString('yyyyMMddHHmm')");
    let mut total_kb: u64 = 0; let mut free_kb: u64 = 0;
    let mut dsize: u64 = 0; let mut dfree: u64 = 0;
    let mut boot_str = String::new();
    if let Some(pos) = cim.find("MEM|") {
        let parts: Vec<&str> = cim[pos..].split('|').collect();
        total_kb = parts.get(1).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        free_kb = parts.get(2).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        dsize = parts.get(4).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        dfree = parts.get(5).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        boot_str = parts.get(7).unwrap_or(&"").trim().to_string();
    }
    let disk_str = if dsize > 0 { format!("C: {} свободно из {}", human_size(dfree), human_size(dsize)) } else { "C:".into() };
    let uptime = if boot_str.len() >= 12 {
        format!("загрузка: {}-{}-{} {}:{}", &boot_str[0..4], &boot_str[4..6], &boot_str[6..8], &boot_str[8..10], &boot_str[10..12])
    } else { String::new() };

    // package count (winget best-effort, avoid slow listing: registry uninstall keys instead)
    let mut pkgs = 0usize;
    for hive in ["HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall", "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall", "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall"] {
        pkgs += reg_query(hive).lines().filter(|l| l.trim().starts_with("HKEY_")).count();
    }

    let os_full = if ver.is_empty() { os_name.clone() } else { format!("{} {}", os_name, ver) };
    json_obj(vec![
        ("os".into(), jstr(&os_full)),
        ("kernel".into(), jstr(&format!("Сборка {}", if build.is_empty() { "Windows" } else { &build }))),
        ("arch".into(), jstr(&arch)),
        ("host".into(), jstr(&host)),
        ("uptime".into(), jstr(if uptime.is_empty() { "—" } else { uptime.trim() })),
        ("disk".into(), jstr(&disk_str)),
        ("mem_total_mb".into(), (total_kb / 1024).to_string()),
        ("mem_avail_mb".into(), (free_kb / 1024).to_string()),
        ("packages".into(), pkgs.to_string()),
        ("desktop".into(), jstr("Windows")),
        ("user".into(), jstr(&user)),
    ])
}

fn reg_query(path: &str) -> String { run("reg", &["query", path]) }
fn reg_query_v(path: &str, name: &str) -> String { run("reg", &["query", path, "/v", name]) }

fn reg_value_from_output(out: &str) -> String {
    for line in out.lines() {
        let line = line.trim();
        if line.contains("REG_SZ") || line.contains("REG_EXPAND_SZ") {
            if let Some(pos) = line.find("REG_") {
                let rest = &line[pos..];
                // skip token like REG_SZ / REG_EXPAND_SZ
                let mut parts = rest.splitn(2, char::is_whitespace);
                let _kind = parts.next().unwrap_or("");
                return parts.next().unwrap_or("").trim().to_string();
            }
        }
    }
    String::new()
}

fn reg_icon(name: &str, cmd: &str) -> &'static str {
    let s = format!("{} {}", name, cmd).to_lowercase();
    if s.contains("defender") || s.contains("security") || s.contains("antiv") { "security-high" }
    else if s.contains("onedrive") || s.contains("dropbox") || s.contains("drive") { "folder-cloud" }
    else if s.contains("steam") || s.contains("epic") || s.contains("game") { "applications-games" }
    else if s.contains("discord") || s.contains("telegram") || s.contains("teams") || s.contains("zoom") { "internet-chat" }
    else if s.contains("chrome") || s.contains("edge") || s.contains("firefox") || s.contains("browser") || s.contains("yandex") { "web-browser" }
    else if s.contains("audio") || s.contains("sound") || s.contains("realtek") { "audio-card" }
    else if s.contains("nvidia") || s.contains("amd") || s.contains("intel") || s.contains("driver") { "preferences-system" }
    else if s.contains("update") { "system-software-update" }
    else { "applications-system" }
}

fn win_autostart_desc(name: &str, cmd: &str) -> (String, String) {
    let lower = format!("{} {}", name, cmd).to_lowercase();
    let (desc, src) = if let Some(b) = catalog::builtin_explanation(&lower) { (b.to_string(), "catalog") }
    else if lower.contains("onedrive") { ("OneDrive — облачная синхронизация файлов Microsoft. При входе в Windows запускается для фоновой синхронизации папок.".into(), "catalog") }
    else if lower.contains("edge") || lower.contains("msedge") { ("Microsoft Edge — браузер. Этот элемент автозагрузки держит фоновые процессы для быстрого запуска и уведомлений.".into(), "catalog") }
    else if lower.contains("teams") { ("Microsoft Teams — корпоративный мессенджер. Автозапуск нужен для уведомлений и быстрого старта.".into(), "catalog") }
    else if lower.contains("discord") { ("Discord — мессенджер для сообществ и голосовой связи. Автозапуск включает фоновые уведомления.".into(), "catalog") }
    else if lower.contains("steam") { ("Steam — клиент игровой платформы Valve. Автозапуск нужен для обновлений и быстрого запуска игр.".into(), "catalog") }
    else if lower.contains("telegram") { ("Telegram — мессенджер. Автозапуск держит приложение в фоне для получения сообщений.".into(), "catalog") }
    else if lower.contains("securityhealth") || lower.contains("defender") { ("Безопасность Windows — системный компонент защиты. Не рекомендуется отключать без причины.".into(), "catalog") }
    else if lower.contains("rtkauduservice") || lower.contains("realtek") { ("Realtek Audio — драйвер звука. Нужен для корректной работы аудиоустройств.".into(), "catalog") }
    else if lower.contains("ctfmon") { ("CTF Loader (ctfmon) — системный компонент ввода текста/языковой панели. Обычно нужен для клавиатуры и IME.".into(), "catalog") }
    else { ("Программа из автозагрузки Windows. Запускается при входе пользователя; можно отключить, если не нужна в фоне.".into(), "local") };
    // try wikipedia only from cache to keep UI instant (no blocking network per item)
    if let Some(w) = catalog::wiki_cached(name) { return (w, "wikipedia".into()); }
    (desc, src.into())
}

pub fn autostart() -> String {
    let mut items: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let sources: Vec<(&str, &str, bool)> = vec![
        ("HKCU", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", false),
        ("HKCU", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce", false),
        ("HKLM", "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run", true),
        ("HKLM", "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\RunOnce", true),
    ];
    for (hive, key, system) in sources {
        let out = reg_query(key);
        for line in out.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("HKEY_") || line.starts_with("(Default)") { continue; }
            // Format: "    Name    REG_SZ    C:\...\app.exe"
            if !(line.contains("REG_SZ") || line.contains("REG_EXPAND_SZ")) { continue; }
            let mut parts = line.split_whitespace();
            let name = parts.next().unwrap_or("").trim();
            if name.is_empty() { continue; }
            // rest after REG_ token
            let Some(pos) = line.find("REG_") else { continue; };
            let rest = &line[pos..];
            let mut it = rest.splitn(2, char::is_whitespace);
            let _kind = it.next();
            let cmd = it.next().unwrap_or("").trim().to_string();
            let id = format!("{}\\{}\\{}", hive, key, name);
            if !seen.insert(id.clone()) { continue; }
            let icon = reg_icon(name, &cmd);
            let (desc, source) = win_autostart_desc(name, &cmd);
            let file_info = format!(
                "Автозагрузка Windows (реестр): {}\nИмя значения: {}\nКоманда: {}\n\nЧто это: запись в ветке Run/RunOnce. Windows выполняет команду при входе пользователя (RunOnce — один раз). Отключение в Lin Organizer переносит команду в резервную ветку HKCU\\Software\\LinOrganizer\\DisabledRun, чтобы её можно было вернуть.",
                key, name, if cmd.is_empty() { "—" } else { &cmd }
            );
            let run_leaf = key.rsplit('\\').next().unwrap_or("Run");
            items.push(json_obj(vec![
                ("file".into(), jstr(name)),
                ("name".into(), jstr(name)),
                ("icon".into(), jstr(icon)),
                ("icon_url".into(), jstr(&format!("/api/icon?name={}&label={}", urlenc(icon), urlenc(name)))),
                ("desc".into(), jstr(&desc)),
                ("source".into(), jstr(&source)),
                ("file_info".into(), jstr(&file_info)),
                ("exec".into(), jstr(&cmd)),
                ("comment".into(), jstr("")),
                ("enabled".into(), "true".into()),
                ("system".into(), if system {"true"} else {"false"}.into()),
                ("path".into(), jstr(key)),
                ("kind".into(), jstr(hive)),
                ("run_key".into(), jstr(run_leaf)),
            ]));
        }

        // also show disabled backups for this key
        let run_leaf = key.rsplit('\\').next().unwrap_or("Run");
        let backup_key = format!("HKCU\\Software\\LinOrganizer\\DisabledRun\\{}\\{}", hive, run_leaf);
        let out = reg_query(&backup_key);
        for line in out.lines() {
            let line = line.trim();
            if !(line.contains("REG_SZ") || line.contains("REG_EXPAND_SZ")) { continue; }
            let name = line.split_whitespace().next().unwrap_or("").trim();
            if name.is_empty() { continue; }
            let Some(pos) = line.find("REG_") else { continue; };
            let rest = &line[pos..];
            let mut it = rest.splitn(2, char::is_whitespace);
            let _kind = it.next();
            let cmd = it.next().unwrap_or("").trim().to_string();
            let id = format!("disabled-{}-{}-{}", hive, key, name);
            if !seen.insert(id) { continue; }
            let icon = reg_icon(name, &cmd);
            let (desc, source) = win_autostart_desc(name, &cmd);
            let file_info = format!(
                "Автозагрузка Windows (ОТКЛЮЧЕНО в Lin Organizer).\nИсходная ветка: {}\nИмя значения: {}\nКоманда: {}\n\nЭлемент сохранён в резервной ветке и не запускается при входе. Нажмите «Включить», чтобы вернуть.",
                key, name, if cmd.is_empty() { "—" } else { &cmd }
            );
            items.push(json_obj(vec![
                ("file".into(), jstr(name)),
                ("name".into(), jstr(name)),
                ("icon".into(), jstr(icon)),
                ("icon_url".into(), jstr(&format!("/api/icon?name={}&label={}", urlenc(icon), urlenc(name)))),
                ("desc".into(), jstr(&desc)),
                ("source".into(), jstr(&source)),
                ("file_info".into(), jstr(&file_info)),
                ("exec".into(), jstr(&cmd)),
                ("comment".into(), jstr("")),
                ("enabled".into(), "false".into()),
                ("system".into(), if system {"true"} else {"false"}.into()),
                ("path".into(), jstr(key)),
                ("kind".into(), jstr(hive)),
                ("run_key".into(), jstr(run_leaf)),
            ]));
        }
    }

    // Startup folder items
    if let Ok(appdata) = std::env::var("APPDATA") {
        let startup = std::path::PathBuf::from(appdata).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup");
        if let Ok(rd) = std::fs::read_dir(&startup) {
            for e in rd.flatten() {
                let p = e.path();
                let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("startup item").to_string();
                let cmd = p.to_string_lossy().to_string();
                let (desc, source) = win_autostart_desc(&name, &cmd);
                let icon = reg_icon(&name, &cmd);
                let file_info = format!("Автозагрузка через папку Startup:\n{}\n\nФайлы/ярлыки из этой папки запускаются при входе пользователя. Чтобы отключить, удалите/переместите ярлык.", cmd);
                items.push(json_obj(vec![
                    ("file".into(), jstr(&name)), ("name".into(), jstr(&name)),
                    ("icon".into(), jstr(icon)), ("icon_url".into(), jstr(&format!("/api/icon?name={}&label={}", urlenc(icon), urlenc(&name)))),
                    ("desc".into(), jstr(&desc)), ("source".into(), jstr(&source)), ("file_info".into(), jstr(&file_info)),
                    ("exec".into(), jstr(&cmd)), ("comment".into(), jstr("")), ("enabled".into(), "true".into()),
                    ("system".into(), "false".into()), ("path".into(), jstr(&startup.to_string_lossy())), ("hive".into(), jstr("STARTUP")),
                ]));
            }
        }
    }

    json_arr(items)
}

pub fn toggle_autostart(name: &str, hive: &str, enable: bool) -> String {
    // `hive` comes from UI as kind/hive (HKCU/HKLM/STARTUP). Run key leaf is encoded in name? no.
    // We support names like "HKCU\...\Run" passed via hive param as "HKCU|RunOnce" from newer UI; fallback to Run.
    if name.is_empty() || name.contains('"') { return crate::json_err("Недопустимое имя"); }
    if hive == "STARTUP" {
        return crate::json_err("Элемент из папки «Автозагрузка»: отключите его, удалив/переместив ярлык из папки Startup.");
    }
    let (hive_actual, run_leaf) = if let Some((h, leaf)) = hive.split_once('|') { (h, leaf) } else { (hive, "Run") };
    if !["HKCU", "HKLM"].contains(&hive_actual) { return crate::json_err("Недопустимый раздел реестра"); }
    let leaf = if run_leaf.eq_ignore_ascii_case("RunOnce") { "RunOnce" } else { "Run" };
    let key = format!("{}\\Software\\Microsoft\\Windows\\CurrentVersion\\{}", hive_actual, leaf);
    let backup_key = format!("HKCU\\Software\\LinOrganizer\\DisabledRun\\{}\\{}", hive_actual, leaf);
    let _ = run("reg", &["add", &backup_key, "/f"]);
    if enable {
        let b = reg_query_v(&backup_key, name);
        let val = reg_value_from_output(&b);
        if val.is_empty() { return crate::json_err("Не найдена сохранённая команда. Включите элемент вручную."); }
        let out = run("reg", &["add", &key, "/v", name, "/t", "REG_SZ", "/d", &val, "/f"]);
        let _ = run("reg", &["delete", &backup_key, "/v", name, "/f"]);
        let ok = out.to_lowercase().contains("успеш") || out.to_lowercase().contains("success") || out.to_lowercase().contains("completed");
        return json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(out.trim())), ("enabled".into(), "true".into())]);
    }
    let cur = reg_query_v(&key, name);
    let val = reg_value_from_output(&cur);
    if val.is_empty() { return crate::json_err("Не удалось прочитать команду (возможно, нужны права администратора или элемент уже отключён)."); }
    let _ = run("reg", &["add", &backup_key, "/v", name, "/t", "REG_SZ", "/d", &val, "/f"]);
    let del = if hive_actual == "HKLM" {
        // may need elevation; best effort
        let ps_script = format!("Start-Process reg.exe -ArgumentList 'delete \"{}\" /v \"{}\" /f' -Verb RunAs -Wait -WindowStyle Hidden", key, name.replace('"', "'"));
        let _ = ps(&ps_script);
        run("reg", &["query", &key, "/v", name]) // verify removed
    } else {
        run("reg", &["delete", &key, "/v", name, "/f"])
    };
    let ok = del.to_lowercase().contains("успеш") || del.to_lowercase().contains("success") || del.to_lowercase().contains("не найден") || del.to_lowercase().contains("not find") || del.to_lowercase().contains("error:") == false;
    // better: check backup exists
    let b2 = reg_query_v(&backup_key, name);
    let backed = !reg_value_from_output(&b2).is_empty();
    json_obj(vec![("ok".into(), if backed {"true"} else { if ok {"true"} else {"false"} }.into()), ("output".into(), jstr(del.trim())), ("enabled".into(), "false".into())])
}

pub fn packages(q: &str) -> String {
    let mut items: Vec<String> = Vec::new();
    let ql = q.to_lowercase();
    // Primary source: registry uninstall keys (complete, fast, includes size and uninstall info).
    {
        // registry fallback
        for hive in ["HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall", "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall", "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall"] {
            let out = reg_query(hive);
            for line in out.lines() {
                let line=line.trim();
                if !line.starts_with("HKEY_") { continue; }
                let sub = line.to_string();
                let dn = reg_value_from_output(&reg_query_v(&sub, "DisplayName"));
                if dn.is_empty() { continue; }
                let ver = reg_value_from_output(&reg_query_v(&sub, "DisplayVersion"));
                let size = reg_query_v(&sub, "EstimatedSize").lines().find(|l| l.contains("REG_DWORD")).and_then(|l| l.split_whitespace().last()).and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"),16).ok()).unwrap_or(0);
                let hay = format!("{} {}", dn, ver).to_lowercase();
                if !ql.is_empty() && !hay.contains(&ql) { continue; }
                let (desc, source) = win_pkg_desc(&dn, "");
                items.push(json_obj(vec![
                    ("name".into(), jstr(&dn)), ("version".into(), jstr(&ver)), ("id".into(), jstr(&dn)),
                    ("size_kb".into(), size.to_string()), ("description".into(), jstr(&desc)), ("source".into(), jstr(&source)),
                    ("icon_url".into(), jstr(&format!("/api/icon?name=package-x-generic&label={}", urlenc(&dn)))),
                ]));
                if items.len() > 300 { break; }
            }
        }
    }
    json_arr(items)
}

fn win_pkg_desc(name: &str, id: &str) -> (String, String) {
    let lower = format!("{} {}", name, id).to_lowercase();
    if let Some(b) = catalog::builtin_explanation(&lower) { return (b.to_string(), "catalog".into()); }
    let n = lower.as_str();
    let desc = if n.contains("visual c++") || n.contains("vcredist") { "Пакет Microsoft Visual C++ Redistributable — системные библиотеки, нужные многим программам и играм.".into() }
    else if n.contains(".net") { "Microsoft .NET — платформа/среда выполнения для приложений Windows.".into() }
    else if n.contains("edgewebview") || n.contains("webview2") { "Microsoft Edge WebView2 — компонент для отображения веб-интерфейса внутри приложений Windows.".into() }
    else if n.contains("microsoft edge") { "Microsoft Edge — веб-браузер Microsoft.".into() }
    else if n.contains("onedrive") { "Microsoft OneDrive — облачное хранилище и синхронизация файлов.".into() }
    else if n.contains("python") { "Python — язык программирования и среда выполнения скриптов.".into() }
    else if n.contains("node") { "Node.js — среда выполнения JavaScript для приложений и инструментов разработки.".into() }
    else if n.contains("git") { "Git — система контроля версий для исходного кода.".into() }
    else if n.contains("7-zip") { "7-Zip — архиватор для упаковки и распаковки файлов.".into() }
    else if n.contains("vlc") { "VLC — медиаплеер для аудио и видео.".into() }
    else { format!("Установленная программа Windows. {}", if id.is_empty() { String::new() } else { format!("ID: {}", id) }) };
    (desc, "local".into())
}

pub fn remove_package(name: &str) -> String {
    if name.is_empty() || name.len() > 250 { return json_err("Недопустимое имя"); }
    // First try winget by exact ID, then by display name (best effort).
    if has_cmd("winget") {
        let mut attempts: Vec<Vec<&str>> = vec![vec!["uninstall", "--name", name, "--silent", "--accept-source-agreements", "--disable-interactivity"]];
        if name.contains('.') && !name.contains(' ') {
            attempts.insert(0, vec!["uninstall", "--id", name, "--silent", "--accept-source-agreements", "--disable-interactivity"]);
        }
        for args in attempts {
            let status = std::process::Command::new("winget").args(&args).status();
            if let Ok(st) = status {
                if st.success() {
                    return json_obj(vec![("ok".into(),"true".into()),("output".into(), jstr("Удаление запущено через winget."))]);
                }
            }
        }
    }
    // Fallback: QuietUninstallString / UninstallString from registry
    for hive in ["HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall", "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall", "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall"] {
        for line in reg_query(hive).lines() {
            let sub = line.trim();
            if !sub.starts_with("HKEY_") { continue; }
            if reg_value_from_output(&reg_query_v(sub, "DisplayName")) != name { continue; }
            let quiet = reg_value_from_output(&reg_query_v(sub, "QuietUninstallString"));
            let normal = reg_value_from_output(&reg_query_v(sub, "UninstallString"));
            let cmd = if !quiet.is_empty() { quiet } else { normal };
            if cmd.is_empty() { continue; }
            let status = run("cmd", &["/C", &cmd]);
            return json_obj(vec![("ok".into(),"true".into()),("output".into(), jstr(&format!("Запущено удаление: {}\n{}", name, status.trim())))]);
        }
    }
    json_err("winget не найден и тихое удаление не настроено. Удалите программу через «Параметры Windows → Приложения».")
}

pub fn junk_targets() -> Vec<(String, String, std::path::PathBuf)> {
    let mut v = vec![];
    if let Ok(local) = std::env::var("LOCALAPPDATA") { let p=std::path::PathBuf::from(&local); v.push(("user_temp".into(),"Временные файлы пользователя (%LOCALAPPDATA%\\Temp)".into(), p.join("Temp"))); }
    if let Ok(t) = std::env::var("TEMP") { v.push(("temp".into(),"Папка TEMP текущего пользователя".into(), std::path::PathBuf::from(t))); }
    if let Ok(local) = std::env::var("LOCALAPPDATA") { let p=std::path::PathBuf::from(&local); v.push(("wer".into(),"Отчёты об ошибках Windows (WER)".into(), p.join("Microsoft\\Windows\\WER\\ReportArchive"))); }
    v.push(("win_temp".into(),"Системный Temp (C:\\Windows\\Temp)".into(), std::path::PathBuf::from("C:\\Windows\\Temp")));
    v.push(("prefetch".into(),"Prefetch (C:\\Windows\\Prefetch)".into(), std::path::PathBuf::from("C:\\Windows\\Prefetch")));
    v
}

pub fn clean_junk(keys_csv: &str) -> String {
    let sel: Vec<String> = keys_csv.split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
    let mut rep = Vec::new();
    for (key,label,path) in junk_targets() {
        if !sel.iter().any(|s| s==&key) { continue; }
        let mut removed: u64 = 0; let mut failed: u64 = 0;
        if let Ok(rd) = std::fs::read_dir(&path) {
            for e in rd.flatten() {
                let p = e.path();
                let ok = if p.is_dir() { std::fs::remove_dir_all(&p).is_ok() } else { std::fs::remove_file(&p).is_ok() };
                if ok { removed += 1; } else { failed += 1; }
            }
            rep.push(format!("{}: удалено {}, пропущено {} ({})", label, removed, failed, path.display()));
        } else {
            rep.push(format!("{}: нет доступа или папка отсутствует ({})", label, path.display()));
        }
    }
    if rep.is_empty() { "Ничего не выбрано.".into() } else { rep.join("\n") }
}

pub fn services() -> String {
    let out = run("sc", &["query", "type=", "service", "state=", "all"]);
    let mut items: Vec<String> = Vec::new();
    let mut name = String::new(); let mut dname = String::new(); let mut state = String::new();
    for line in out.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("SERVICE_NAME:") {
            if !name.is_empty() {
                items.push(service_json(&name,&dname,&state));
            }
            name = v.trim().to_string(); dname.clear(); state.clear();
        } else if let Some(v) = line.strip_prefix("DISPLAY_NAME:") { dname = v.trim().to_string(); }
        else if let Some(v) = line.strip_prefix("STATE") {
            state = v.split_whitespace().last().unwrap_or("").trim().to_string();
        }
        if items.len() >= 200 { break; }
    }
    if !name.is_empty() && items.len() < 200 { items.push(service_json(&name,&dname,&state)); }
    json_arr(items)
}
fn service_json(name:&str, dname:&str, state:&str) -> String {
    let active = state.contains("RUNNING");
    let (desc, source) = win_service_desc(name, dname);
    json_obj(vec![
        ("name".into(), jstr(name)),
        ("active".into(), if active {"true"} else {"false"}.into()),
        ("sub".into(), jstr(state)),
        ("description".into(), jstr(&desc)),
        ("display".into(), jstr(if dname.is_empty(){name}else{dname})),
        ("source".into(), jstr(&source)),
        ("icon_url".into(), jstr(&format!("/api/icon?name=preferences-system&label={}", urlenc(if dname.is_empty(){name}else{dname})))),
    ])
}
fn win_service_desc(name:&str, dname:&str) -> (String,String) {
    let lower = format!("{} {}", name, dname).to_lowercase();
    if let Some(b)=catalog::builtin_explanation(&lower){ return (b.to_string(),"catalog".into()); }
    let d = if lower.contains("update") { "Служба обновлений. Отвечает за поиск и установку обновлений компонентов системы/приложений." }
    else if lower.contains("defender") || lower.contains("windefend") { "Служба безопасности Windows Defender. Защищает систему от вредоносного ПО." }
    else if lower.contains("print") || lower.contains("spooler") { "Диспетчер печати. Нужен для печати документов на принтер." }
    else if lower.contains("audio") { "Служба аудио Windows. Нужна для воспроизведения звука." }
    else if lower.contains("bluetooth") { "Служба Bluetooth. Нужна для подключения Bluetooth-устройств." }
    else if lower.contains("network") || lower.contains("dhcp") || lower.contains("dns") { "Сетевая служба Windows. Участвует в подключении к сети/интернету." }
    else if lower.contains("windows search") || lower.contains("wsearch") { "Поиск Windows. Индексирует файлы для быстрого поиска." }
    else if lower.contains("sysmain") || lower.contains("superfetch") { "SysMain (Superfetch). Предзагружает часто используемые приложения в память." }
    else if lower.contains("themes") { "Служба тем. Отвечает за оформление Windows." }
    else { "Системная служба Windows. Отключайте только если понимаете назначение службы." };
    (d.into(), "local".into())
}

pub fn service_action(name:&str, action:&str) -> String {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c) || c==' ') {
        return json_err("Недопустимое имя службы");
    }
    let cmd = match action { "start"=>"start", "stop"=>"stop", "restart"=>"restart", _ => return json_err("Недопустимое действие") };
    if cmd=="restart" {
        let _ = run("sc", &["stop", name]);
        std::thread::sleep(std::time::Duration::from_millis(600));
        let out = run("sc", &["start", name]);
        let ok = out.to_lowercase().contains("running") || out.to_lowercase().contains("start_pending") || out.to_lowercase().contains("pending");
        return json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(out.trim()))]);
    }
    let out = run("sc", &[cmd, name]);
    let ok = out.to_lowercase().contains("running") || out.to_lowercase().contains("stopped") || out.to_lowercase().contains("pending") || out.to_lowercase().contains("success");
    json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(out.trim()))])
}

pub fn tweaks() -> String {
    let defs: Vec<(&str,&str,&str,&str,&str,&str)> = vec![
        ("Показывать расширения файлов", "Показывает .exe/.txt/.jpg в именах файлов.", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "HideFileExt", "dword", "0"),
        ("Показывать скрытые файлы", "Показывает скрытые файлы и папки в Проводнике.", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "Hidden", "dword", "1"),
        ("Показывать защищённые системные файлы", "Показывает системные файлы (опасно для новичков).", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "ShowSuperHidden", "dword", "1"),
        ("Тёмная тема приложений", "Включает тёмную тему для приложений.", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme", "dword", "0"),
        ("Тёмная тема системы", "Включает тёмную тему для системных элементов.", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "SystemUsesLightTheme", "dword", "0"),
        ("Отключить прозрачность", "Отключает эффекты прозрачности Windows.", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "EnableTransparency", "dword", "0"),
        ("Показывать «Этот компьютер» на рабочем столе", "Добавляет значок «Этот компьютер» на рабочий стол.", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel", "{20D04FE0-3AEA-1069-A2D8-08002B30309D}", "dword", "0"),
    ];
    let mut items = Vec::new();
    for (title, desc, path, key, kind, on_value) in defs {
        let raw = reg_query_v(path, key);
        let cur = raw.lines().find(|l| l.contains("REG_DWORD")).and_then(|l| l.split_whitespace().last()).unwrap_or("").trim().to_string();
        let enabled = if cur.starts_with("0x") { u32::from_str_radix(cur.trim_start_matches("0x"),16).ok().map(|v| v.to_string()) } else { None };
        let cur_norm = enabled.unwrap_or(cur.clone());
        let is_on = cur_norm == on_value;
        items.push(json_obj(vec![
            ("title".into(), jstr(title)), ("desc".into(), jstr(desc)),
            ("schema".into(), jstr(path)), ("key".into(), jstr(key)),
            ("kind".into(), jstr(kind)), ("value".into(), jstr(if cur.is_empty() { "не задано" } else { &cur })),
            ("enabled".into(), if is_on {"true"} else {"false"}.into()),
            ("on_value".into(), jstr(on_value)),
        ]));
    }
    json_arr(items)
}

pub fn tweak_set(key: &str, value: &str) -> String {
    let map: Vec<(&str,&str,&str,&str)> = vec![
        ("HideFileExt", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "0", "1"),
        ("Hidden", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "1", "2"),
        ("ShowSuperHidden", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "1", "0"),
        ("AppsUseLightTheme", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "0", "1"),
        ("SystemUsesLightTheme", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "0", "1"),
        ("EnableTransparency", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "0", "1"),
        ("{20D04FE0-3AEA-1069-A2D8-08002B30309D}", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel", "0", "1"),
    ];
    let Some((_, path, on_v, off_v)) = map.into_iter().find(|(k,_,_,_)| *k==key) else { return json_err("Неизвестная настройка"); };
    let want_on = value=="1" || value.eq_ignore_ascii_case("true") || value=="on";
    let v = if want_on { on_v } else { off_v };
    let out = run("reg", &["add", path, "/v", key, "/t", "REG_DWORD", "/d", v, "/f"]);
    let ok = out.to_lowercase().contains("успеш") || out.to_lowercase().contains("success") || out.to_lowercase().contains("completed");
    // nudge explorer for some settings
    if key=="HideFileExt" || key=="Hidden" || key=="ShowSuperHidden" {
        let _ = run("cmd", &["/C", "taskkill /f /im explorer.exe >nul 2>nul & start explorer.exe"]);
    }
    json_obj(vec![("ok".into(), if ok {"true"} else {"false"}.into()), ("output".into(), jstr(out.trim()))])
}

pub fn install_self() {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| "C:\\LinOrganizer".into());
    let dir = std::path::PathBuf::from(&local).join("LinOrganizer");
    let _ = std::fs::create_dir_all(&dir);
    let target = dir.join("LinOrganizer.exe");
    let exe = std::env::current_exe().unwrap_or_default();
    if exe != target {
        if let Err(e) = std::fs::copy(&exe, &target) { eprintln!("Не удалось скопировать: {}", e); return; }
    }
    let uninstall_ps = dir.join("uninstall.ps1");
    let d = dir.display().to_string().replace("'", "''");
    let ps_uninstall = format!(r#"
$ErrorActionPreference='SilentlyContinue';
Remove-Item -LiteralPath '{d}' -Recurse -Force;
$W=New-Object -ComObject WScript.Shell;
Remove-Item -LiteralPath ([Environment]::GetFolderPath('Desktop') + '\Lin Organizer.lnk') -Force;
Remove-Item -LiteralPath ([Environment]::GetFolderPath('Programs') + '\Lin Organizer.lnk') -Force;
Remove-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\LinOrganizer' -Recurse -Force;
'OK'
"#, d=d);
    let _ = std::fs::write(&uninstall_ps, &ps_uninstall);
    let t = target.display().to_string().replace("'", "''");
    let script = format!(r#"
$W=New-Object -ComObject WScript.Shell;
$desk=[Environment]::GetFolderPath('Desktop');
$sm=[Environment]::GetFolderPath('Programs');
foreach($p in @($desk+'\Lin Organizer.lnk', $sm+'\Lin Organizer.lnk')){{
  $s=$W.CreateShortcut($p); $s.TargetPath='{t}'; $s.WorkingDirectory='{d}'; $s.Description='Бесплатный аналог Reg Organizer'; $s.Save();
}}
$k='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\LinOrganizer';
New-Item -Path $k -Force | Out-Null;
New-ItemProperty -Path $k -Name DisplayName -Value 'Lin Organizer' -PropertyType String -Force | Out-Null;
New-ItemProperty -Path $k -Name DisplayVersion -Value '1.0.0' -PropertyType String -Force | Out-Null;
New-ItemProperty -Path $k -Name Publisher -Value 'Lin Organizer' -PropertyType String -Force | Out-Null;
New-ItemProperty -Path $k -Name InstallLocation -Value '{d}' -PropertyType String -Force | Out-Null;
New-ItemProperty -Path $k -Name DisplayIcon -Value '{t}' -PropertyType String -Force | Out-Null;
New-ItemProperty -Path $k -Name UninstallString -Value 'powershell -NoProfile -ExecutionPolicy Bypass -File "{u}"' -PropertyType String -Force | Out-Null;
New-ItemProperty -Path $k -Name NoModify -Value 1 -PropertyType DWord -Force | Out-Null;
New-ItemProperty -Path $k -Name NoRepair -Value 1 -PropertyType DWord -Force | Out-Null;
'OK'
"#, t=t, d=d, u=uninstall_ps.display().to_string().replace("'", "''"));
    let out = ps(&script);
    if out.contains("OK") || target.exists() {
        println!("Lin Organizer установлен в: {}", target.display());
        let _ = std::process::Command::new(&target).spawn();
    } else {
        eprintln!("Ошибка установки: {}", out);
    }
}

// ---------- Антивирус: ClamAV / ClamWin для Windows (бесплатно, без рекламы, по требованию) ----------
fn find_clam(exe: &str) -> String {
    let candidates: Vec<String> = vec![
        format!("C:\\Program Files\\ClamWin\\bin\\{}", exe),
        format!("C:\\Program Files (x86)\\ClamWin\\bin\\{}", exe),
        format!("{}\\ClamAV\\{}", std::env::var("LOCALAPPDATA").unwrap_or_default(), exe),
        format!("{}\\ClamWin\\bin\\{}", std::env::var("PROGRAMFILES").unwrap_or_default(), exe),
    ];
    for c in candidates {
        if std::path::Path::new(&c).exists() { return c; }
    }
    let w = run("cmd", &["/C", &format!("where {}", exe)]);
    let first = w.lines().next().unwrap_or("").trim().to_string();
    if !first.is_empty() && std::path::Path::new(&first).exists() { first } else { String::new() }
}

pub fn antivirus_status() -> String {
    let scan = find_clam("clamscan.exe");
    if scan.is_empty() {
        return json_obj(vec![("installed".into(), "false".into()), ("engine".into(), jstr("ClamAV / ClamWin")),
            ("output".into(), jstr("ClamWin не найден. Бесплатный антивирус без рекламы: https://www.clamwin.com/\nПроверка выполняется только по кнопке, фоновых служб и рекламы нет."))]);
    }
    let ver = run(&scan, &["--version"]);
    json_obj(vec![("installed".into(), "true".into()), ("engine".into(), jstr("ClamAV / ClamWin")),
        ("output".into(), jstr(&format!("{}\n{}", first_line(&ver), scan)))])
}

pub fn antivirus_scan(kind: &str) -> String {
    let scan = find_clam("clamscan.exe");
    if scan.is_empty() { return json_err("Установите ClamWin (бесплатно, без рекламы): https://www.clamwin.com/"); }
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".into());
    let target = if kind == "full" { "C:\\" } else { &profile };
    let mut args = vec!["-r".to_string(), "-i".to_string(), "--summary".to_string(),
        "--exclude-dir=^C:/Windows/".into(), "--exclude-dir=^C:/Program Files/".into(),
        "--exclude-dir=^C:/ProgramData/".into(), target.to_string()];
    let o = std::process::Command::new(&scan).args(&args).output();
    match o {
        Ok(x) => {
            let mut msg = format!("{}\n{}", String::from_utf8_lossy(&x.stdout), String::from_utf8_lossy(&x.stderr));
            msg = msg.trim().to_string();
            if msg.is_empty() { msg = "Проверка завершена, угроз не обнаружено.".into(); }
            json_obj(vec![("ok".into(), if x.status.code() == Some(0) || x.status.code() == Some(1) {"true"} else {"false"}.into()),
                ("output".into(), jstr(&msg))])
        }
        Err(e) => json_err(&format!("Не удалось запустить {}: {}", scan, e)),
    }
}

pub fn antivirus_update() -> String {
    let fresh = find_clam("freshclam.exe");
    if fresh.is_empty() { return json_err("freshclam.exe не найден — обновите базы через меню ClamWin"); }
    let o = std::process::Command::new(&fresh).output();
    match o {
        Ok(x) => json_obj(vec![("ok".into(), if x.status.success() {"true"} else {"false"}.into()),
            ("output".into(), jstr(&format!("{}\n{}", String::from_utf8_lossy(&x.stdout), String::from_utf8_lossy(&x.stderr))))]),
        Err(e) => json_err(&format!("Ошибка запуска freshclam: {}", e)),
    }
}
