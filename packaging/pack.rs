// Минимальный упаковщик ZIP на чистом Rust (std), без внешних библиотек и Python.
// Использование: pack <output.zip> <dir> <file1> [file2 ...]
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn u16le(b: &mut Vec<u8>, v: u16) { b.extend_from_slice(&v.to_le_bytes()); }
fn u32le(b: &mut Vec<u8>, v: u32) { b.extend_from_slice(&v.to_le_bytes()); }

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 { eprintln!("usage: pack <out.zip> <dir> <file>..."); std::process::exit(1); }
    let out = PathBuf::from(&args[1]);
    let dir = Path::new(&args[2]);
    let mut local = Vec::new();
    let mut central = Vec::new();
    let mut offset = 0u32;

    for name in &args[3..] {
        let path = dir.join(name);
        let data = fs::read(&path).unwrap_or_else(|e| { eprintln!("{}: {}", path.display(), e); std::process::exit(1); });
        let name_bytes = name.as_bytes();
        let crc = crc32(&data);

        let mut lh = Vec::new();
        u32le(&mut lh, 0x04034b50);
        u16le(&mut lh, 20);
        u16le(&mut lh, 0);   // store (без сжатия)
        u16le(&mut lh, 0);
        u16le(&mut lh, 0);
        u16le(&mut lh, 0);
        u32le(&mut lh, crc);
        u32le(&mut lh, data.len() as u32);
        u32le(&mut lh, data.len() as u32);
        u16le(&mut lh, name_bytes.len() as u16);
        u16le(&mut lh, 0);
        local.extend_from_slice(&lh);
        local.extend_from_slice(name_bytes);
        local.extend_from_slice(&data);

        let mut ch = Vec::new();
        u32le(&mut ch, 0x02014b50);
        u16le(&mut ch, 20);
        u16le(&mut ch, 20);
        u16le(&mut ch, 0);
        u16le(&mut ch, 0);
        u16le(&mut ch, 0);
        u16le(&mut ch, 0);
        u32le(&mut ch, crc);
        u32le(&mut ch, data.len() as u32);
        u32le(&mut ch, data.len() as u32);
        u16le(&mut ch, name_bytes.len() as u16);
        u16le(&mut ch, 0);
        u16le(&mut ch, 0);
        u16le(&mut ch, 0);
        u16le(&mut ch, 0);
        u32le(&mut ch, 0);
        u32le(&mut ch, offset);
        central.extend_from_slice(&ch);
        central.extend_from_slice(name_bytes);
        offset = (local.len()) as u32;
    }

    let mut eocd = Vec::new();
    u32le(&mut eocd, 0x06054b50);
    u16le(&mut eocd, 0);
    u16le(&mut eocd, 0);
    u16le(&mut eocd, args.len() as u16 - 3);
    u16le(&mut eocd, args.len() as u16 - 3);
    u32le(&mut eocd, central.len() as u32);
    u32le(&mut eocd, local.len() as u32);
    u16le(&mut eocd, 0);

    let mut zip = Vec::with_capacity(local.len() + central.len() + eocd.len());
    zip.extend_from_slice(&local);
    zip.extend_from_slice(&central);
    zip.extend_from_slice(&eocd);
    fs::write(&out, zip).expect("write zip");
    println!("Пакет создан: {}", out.display());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
    }
    !crc
}
