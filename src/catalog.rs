// Online + local catalog of program icons and explanations.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn cache_dir() -> PathBuf {
    let base = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".cache"));
    base.join("lin-organizer")
}

pub fn fetch(url: &str) -> Option<String> {
    let out = Command::new("curl")
        .args(["-sS", "-L", "-m", "8", "-A", "LinOrganizer/1.0", url])
        .output()
        .ok()?;
    if !out.status.success() { return None; }
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    if s.is_empty() { None } else { Some(s) }
}

pub fn online_ok() -> bool {
    fetch("https://api.iconify.design/search?query=desktop&limit=1").is_some()
}

fn wiki_cache_path() -> PathBuf { cache_dir().join("wiki.json") }

fn load_wiki_cache() -> HashMap<String, String> {
    fs::read_to_string(wiki_cache_path())
        .ok()
        .and_then(|s| serde_free_object(&s))
        .unwrap_or_default()
}

fn save_wiki_cache(map: &HashMap<String, String>) {
    let _ = fs::create_dir_all(cache_dir());
    let mut s = String::from("{");
    for (i, (k, v)) in map.iter().enumerate() {
        if i > 0 { s.push(','); }
        s.push_str(&crate::jstr(k)); s.push(':'); s.push_str(&crate::jstr(v));
    }
    s.push('}');
    let _ = fs::write(wiki_cache_path(), s);
}

fn json_string_with_len(s: &str) -> Option<(String, usize)> {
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

fn serde_free_object(s: &str) -> Option<HashMap<String, String>> {
    let mut map = HashMap::new();
    let mut rest = s.trim();
    if !rest.starts_with('{') { return None; }
    rest = &rest[1..];
    loop {
        rest = rest.trim_start();
        if rest.starts_with('}') || rest.is_empty() { break; }
        let (key, klen) = json_string_with_len(rest)?;
        rest = &rest[klen..].trim_start();
        if !rest.starts_with(':') { break; }
        rest = &rest[1..].trim_start();
        let (val, vlen) = json_string_with_len(rest)?;
        map.insert(key, val);
        rest = &rest[vlen..].trim_start();
        if rest.starts_with(',') { rest = &rest[1..]; }
    }
    Some(map)
}

/// Cache-only lookup (never blocks the UI).
pub fn wiki_cached(title: &str) -> Option<String> {
    load_wiki_cache().get(&title.to_lowercase()).cloned()
}

/// Fetch a short Russian explanation from Wikipedia API, with English fallback.
pub fn wiki_description(title: &str) -> Option<String> {
    let cache = load_wiki_cache();
    let key = title.to_lowercase();
    if let Some(v) = cache.get(&key) { return Some(v.clone()); }
    let q = url_encode(title);
    for lang in ["ru", "en"] {
        let url = format!(
            "https://{}.wikipedia.org/w/api.php?action=query&format=json&prop=extracts&exintro=1&explaintext=1&redirects=1&exsentences=2&titles={}",
            lang, q
        );
        if let Some(json) = fetch(&url) {
            if let Some(extract) = json_extract_field(&json) {
                let text = extract.trim().to_string();
                if !text.is_empty() && text.len() > 20 {
                    let mut m = cache.clone();
                    m.insert(key.clone(), text.clone());
                    save_wiki_cache(&m);
                    return Some(text);
                }
            }
        }
    }
    None
}

fn json_extract_field(json: &str) -> Option<String> {
    // find "extract":"..." inside JSON (only one page requested)
    let pos = json.find("\"extract\"")?;
    let rest = &json[pos..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if after.starts_with('"') { Some(crate::parse_json_string(after)) } else { None }
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_' || *b == b'.' {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Known offline explanations for common XDG autostart components.
pub fn builtin_explanation(name: &str) -> Option<&'static str> {
    let n = name.to_lowercase();
    let table: &[(&str, &str)] = &[
        ("at-spi", "Служба доступности AT-SPI: передаёт события интерфейса приложениям для экранного диктора и средств помощи."),
        ("gnome-keyring", "Хранилище паролей и ключей GNOME: сохраняет пароли приложений и ключи шифрования в сеансе."),
        ("gpg-agent", "Агент GnuPG: кэширует ключи и пароли PGP, обслуживает подписи и шифрование."),
        ("ibus", "Система ввода IBus: переключение раскладок и ввод текста для нелатинских языков."),
        ("bluetooth", "Апplet Bluetooth: управляет адаптером, обнаружением и подключением устройств."),
        ("network", "Менеджер сетевых подключений и индикатор сети в панели."),
        ("printer", "Служба печати и уведомления о заданиях CUPS."),
        ("evolution", "Фоновый агент календаря и почты Evolution (напоминания, синхронизация)."),
        ("tracker", "Индексатор файлов Tracker: ускоряет поиск в GNOME, обновляет базу метаданных."),
        ("gnome-shell", "Оболочка рабочего стола GNOME Shell: панель, окна, уведомления и обзор."),
        ("xdg", "Компонент стандарта XDG: запускает фоновый сервис при старте графического сеанса."),
        ("pulseaudio", "Звуковой сервер PulseAudio/PipeWire: маршрутизация аудиопотоков."),
        ("pipewire", "Мультимедийный сервер PipeWire: звук, видео и захват экрана."),
        ("ssh", "Агент SSH: хранит расшифрованные ключи для подключения без повторного ввода пароля."),
        ("policykit", "Polkit: обрабатывает запросы прав администратора от графических приложений."),
        ("upower", "Служба управления питанием: батарея, яркость, режимы сна."),
        ("gnome-software", "Фоновые уведомления о обновлениях приложений и пакетов."),
        ("dbus", "Шина сообщений D-Bus: обмен данными между процессами рабочего стола."),
        ("fcitx", "Система ввода Fcitx: раскладки и методы ввода символов."),
        ("nm-applet", "Индикатор NetworkManager: подключение к Wi-Fi и проводным сетям."),
    ];
    table.iter().find(|(k, _)| n.contains(*k)).map(|(_, v)| *v)
}

/// Explain what a .desktop autostart file is and what it is responsible for.
pub fn desktop_explanation(content: &str, file: &str) -> String {
    let mut fields: HashMap<&str, String> = HashMap::new();
    for line in content.lines() {
        if let Some((k, v)) = line.split_once('=') {
            fields.insert(k.trim(), v.trim().to_string());
        }
    }
    let exec = fields.get("Exec").map(|s| s.as_str()).unwrap_or("(не указано)");
    let mut parts: Vec<String> = vec![format!(
        "Файл автозапуска «{}» в формате XDG .desktop: при входе в графический сеанс запускает команду {}.",
        file, exec
    )];
    if let Some(c) = fields.get("Comment").filter(|s| !s.is_empty()) {
        parts.push(format!("Комментарий разработчика: {}.", c));
    }
    if let Some(c) = fields.get("Categories").filter(|s| !s.is_empty()) {
        parts.push(format!("Категории меню: {}.", c.replace(';', ", ").trim_end_matches(',')));
    }
    if fields.get("Terminal").map(|s| s == "true").unwrap_or(false) {
        parts.push("Запускается в окне терминала.".into());
    }
    if fields.get("X-GNOME-Autostart-Phase").is_some() {
        parts.push("Запускается на ранней фазе инициализации GNOME.".into());
    }
    if fields.get("OnlyShowIn").is_some() || fields.get("NotShowIn").is_some() {
        parts.push("Ограничение по рабочей среде (OnlyShowIn/NotShowIn).".into());
    }
    parts.join(" ")
}

fn icon_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![];
    if let Ok(home) = std::env::var("HOME") {
        let h = PathBuf::from(home);
        dirs.push(h.join(".local/share/icons"));
        dirs.push(h.join(".icons"));
    }
    dirs.push(PathBuf::from("/usr/share/icons"));
    dirs.push(PathBuf::from("/usr/local/share/icons"));
    dirs.push(PathBuf::from("/usr/share/pixmaps"));
    dirs
}

/// Resolve an XDG icon name to a local PNG/SVG file.
pub fn local_icon(icon: &str) -> Option<(PathBuf, String)> {
    if icon.is_empty() { return None; }
    let p = Path::new(icon);
    if p.is_absolute() && p.is_file() {
        let mime = if p.extension().and_then(|e| e.to_str()) == Some("svg") { "image/svg+xml" } else { "image/png" };
        return Some((p.to_path_buf(), mime.into()));
    }
    let name = icon.split('.').next().unwrap_or(icon);
    let exts = ["png", "svg", "xpm"];
    let themes = ["Yaru", "hicolor", "Adwaita", "breeze", "Papirus", "locolor"];
    for dir in icon_dirs() {
        for theme in themes {
            let theme_dir = dir.join(theme);
            if !theme_dir.is_dir() { continue; }
            for size in ["48x48", "64x64", "32x32", "scalable", "128x128", "16x16"] {
                for sub in ["apps", "status", "devices", "actions", "mimetypes", "categories", "emblems"] {
                    for ext in exts {
                        let candidate = theme_dir.join(size).join(sub).join(format!("{}.{}", name, ext));
                        if candidate.is_file() {
                            let mime = if ext == "svg" { "image/svg+xml" } else { "image/png" };
                            return Some((candidate, mime.into()));
                        }
                    }
                }
            }
        }
        for ext in exts {
            let candidate = dir.join(format!("{}.{}", name, ext));
            if candidate.is_file() {
                let mime = if ext == "svg" { "image/svg+xml" } else { "image/png" };
                return Some((candidate, mime.into()));
            }
        }
    }
    None
}

/// Resolve icon via Iconify online API (SVG), caching result locally.
pub fn online_icon(icon: &str) -> Option<(Vec<u8>, String)> {
    if icon.is_empty() { return None; }
    let icon_dir = cache_dir().join("icons");
    let safe: String = icon.chars().map(|c| if c.is_ascii_alphanumeric() || "-_".contains(c) { c } else { '_' }).collect();
    let cached = icon_dir.join(format!("{}.svg", safe));
    if let Ok(bytes) = fs::read(&cached) { return Some((bytes, "image/svg+xml".into())); }

    let query = url_encode(icon.split(['-', '_', '.']).next().unwrap_or(icon));
    let search = fetch(&format!("https://api.iconify.design/search?query={}&limit=8&prefixes=mdi", query))?;
    let id = json_first_icon(&search)?;
    let svg = fetch(&format!("https://api.iconify.design/{}.svg?color=%234f8cff", id))?;
    if !svg.contains("<svg") { return None; }
    let _ = fs::create_dir_all(&icon_dir);
    let _ = fs::write(&cached, &svg);
    Some((svg.into_bytes(), "image/svg+xml".into()))
}

fn json_first_icon(s: &str) -> Option<String> {
    let pos = s.find("\"icons\"")?;
    let arr_start = s[pos..].find('[')? + pos;
    let rest = &s[arr_start + 1..];
    let first = rest.trim_start_matches([' ', '\n', '"']);
    let end = first.find('"')?;
    let icon = &first[..end];
    if icon.contains(':') { Some(icon.to_string()) } else { None }
}

/// Returns SVG monogram fallback for entries without any icon.
pub fn fallback_icon(label: &str) -> (Vec<u8>, String) {
    let ch = label.chars().find(|c| c.is_alphanumeric()).unwrap_or('A').to_ascii_uppercase();
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 48 48'><defs><linearGradient id='g' x1='0' y1='0' x2='1' y2='1'><stop stop-color='#4f8cff'/><stop-offset offset='1' stop-color='#7c3aed'/></linearGradient></defs><rect width='48' height='48' rx='11' fill='url(#g)'/><text x='24' y='32' font-family='sans-serif' font-size='24' font-weight='700' fill='#fff' text-anchor='middle'>{}</text></svg>",
        ch
    );
    (svg.into_bytes(), "image/svg+xml".into())
}

/// Background refresh of Wikipedia descriptions and icons for autostart entries.
pub fn refresh(entries: &[(String, String)]) -> (usize, usize) {
    let mut ok_desc = 0;
    let mut ok_icon = 0;
    for (name, icon) in entries.iter().take(40) {
        if wiki_description(name).is_some() { ok_desc += 1; }
        if !icon.is_empty() && online_icon(icon).is_some() { ok_icon += 1; }
    }
    (ok_desc, ok_icon)
}

/// Краткая сводка состояния кэша каталога (описания, иконки, доступность сети).
pub fn status() -> (usize, usize, bool) {
    let d = load_wiki_cache().len();
    let i = fs::read_dir(cache_dir().join("icons")).map(|e| e.flatten().count()).unwrap_or(0);
    (d, i, online_ok())
}
