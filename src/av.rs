// Встроенный антивирусный сканер: сигнатуры + эвристики, без внешних программ и рекламы.
// Работает только по кнопке, не создаёт фоновых служб и не нагружает ПК в простое.
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

// Встроенная база сигнатур (строковые маркеры известного вредоносного ПО и подозрительных действий).
pub const SIGNATURES: &[(&str, &str)] = &[
    ("X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*", "EICAR (тестовый вирус)"),
    ("stratum+tcp://", "Майнер: пул Stratum"),
    ("stratum+ssl://", "Майнер: пул Stratum"),
    ("cryptonight", "Майнер: CryptoNight"),
    ("xmrig", "Майнер: XMRig"),
    ("coinhive", "Браузерный майнер CoinHive"),
    ("deepminer", "Браузерный майнер"),
    ("FromBase64String", "Подозрительный PowerShell: Base64"),
    ("powershell -enc", "Скрытый запуск PowerShell"),
    ("powershell -nop -w hidden", "Скрытый запуск PowerShell"),
    ("cmd.exe /c powershell", "Запуск PowerShell из cmd"),
    ("reg add HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", "Изменение автозагрузки"),
    ("vssadmin delete shadows", "Удаление теневых копий (шифровальщик)"),
    ("bcdedit /deletevalue", "Саботаж восстановления (шифровальщик)"),
    ("Taskkill /IM", "Массовое завершение процессов"),
    ("CreateRemoteThread", "Внедрение кода в процесс"),
    ("WriteProcessMemory", "Внедрение кода в процесс"),
    ("AutoIt3.exe", "Упакованный AutoIt-скрипт"),
    ("HackTool", "Инструмент взлома"),
    ("Mimikatz", " Кракер паролей Mimikatz"),
    ("eval(base64_decode", "Обфускация PHP"),
];

const MAX_FILE_SIZE: u64 = 4 * 1024 * 1024;
const MAX_READ: usize = 512 * 1024;
const SUSP_EXT: &[&str] = &[".exe", ".scr", ".pif", ".com", ".bat", ".cmd", ".vbs", ".js", ".hta", ".ps1", ".lnk", ".dll"];
const DOUBLE_EXT: &[&str] = &[".pdf.exe", ".doc.exe", ".docx.exe", ".xls.exe", ".jpg.exe", ".png.exe", ".zip.exe", ".pdf.scr", ".jpg.js", ".txt.vbs", ".doc.vbs", ".pdf.lnk"];

fn suspicious_name(name: &str) -> Option<&'static str> {
    let n = name.to_lowercase();
    for e in DOUBLE_EXT { if n.ends_with(e) { return Some("Подозрительное двойное расширение"); } }
    for e in SUSP_EXT {
        if n.ends_with(e) && (n.contains("temp") || n.contains("cache") || n.contains("download")) {
            return Some("Исполняемый файл во временной папке");
        }
    }
    None
}

fn skip_dir(name: &str) -> bool {
    matches!(name, "proc" | "sys" | "dev" | "run" | ".git" | "node_modules" | "WinSxS" | "Windows" | "$Recycle.Bin")
}

fn scan_one(p: &Path, found: &mut Vec<(String, String)>) -> bool {
    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if let Some(reason) = suspicious_name(name) {
        found.push((p.to_string_lossy().to_string(), reason.to_string()));
        return true;
    }
    let Ok(meta) = fs::metadata(p) else { return false; };
    if !meta.is_file() || meta.len() > MAX_FILE_SIZE || meta.len() == 0 { return false; }
    let Ok(bytes) = fs::read(p) else { return false; };
    let sample = &bytes[..bytes.len().min(MAX_READ)];
    let printable = sample.iter().filter(|&&b| b == b'\n' || b == b'\r' || b == b'\t' || (0x20..0x7f).contains(&b)).count() as f64 / sample.len().max(1) as f64;
    let text = String::from_utf8_lossy(sample);
    let lower = text.to_lowercase();
    for (sig, desc) in SIGNATURES {
        let eicar = sig.starts_with("X5O!");
        if eicar || printable > 0.80 {
            if lower.contains(&sig.to_lowercase()) {
                found.push((p.to_string_lossy().to_string(), (*desc).to_string()));
                return true;
            }
        }
    }
    false
}

/// Сканирование по требованию. Возвращает JSON с количеством проверенных файлов и находками.
pub fn scan(full: bool) -> String {
    let started = Instant::now();
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
    let root = if full {
        if cfg!(windows) { "C:\\".to_string() } else { "/".to_string() }
    } else {
        if home.is_empty() { ".".into() } else { home }
    };
    let limit = if full { 40000usize } else { 12000usize };
    let mut stack: Vec<PathBuf> = vec![PathBuf::from(&root)];
    let mut found: Vec<(String, String)> = Vec::new();
    let mut scanned = 0usize;

    while let Some(dir) = stack.pop() {
        if scanned >= limit || found.len() >= 50 { break; }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            let nm = e.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if !skip_dir(&nm) { stack.push(p); }
            } else { scan_one(&p, &mut found); scanned += 1; }
        }
    }

    let mut lines = Vec::new();
    lines.push(format!("Проверено файлов: {} | Сигнатур: {} | Время: {} с", scanned, SIGNATURES.len(), started.elapsed().as_secs()));
    if found.is_empty() {
        lines.push("Угроз и подозрительных объектов не обнаружено.".into());
    } else {
        lines.push(format!("НАЙДЕНО ПОДОЗРИТЕЛЬНЫХ: {}", found.len()));
        for (path, reason) in &found {
            lines.push(format!("• {} — {}", reason, path));
        }
        lines.push("Файлы не удаляются автоматически — проверьте список вручную.".into());
    }
    crate::json_obj(vec![
        ("ok".into(), "true".into()),
        ("output".into(), crate::jstr(&lines.join("\n"))),
    ])
}
