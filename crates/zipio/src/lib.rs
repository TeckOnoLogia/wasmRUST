use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom, Write};

pub const MAX_FILE_COUNT: usize = 4096;
pub const MAX_FILE_SIZE: u64 = 128 * 1024 * 1024;
pub const MAX_TOTAL_SIZE: u64 = 512 * 1024 * 1024;

pub type Project = BTreeMap<String, Vec<u8>>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("zip: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("leeres archiv")]
    Empty,
    #[error("ungültiger pfad im archiv: {0}")]
    BadPath(String),
    #[error("zu viele dateien im archiv (limit {0})")]
    TooManyFiles(usize),
    #[error("datei zu groß: {0}")]
    FileTooBig(String),
    #[error("archiv gesamt zu groß (limit {MAX_TOTAL_SIZE} bytes)")]
    TotalTooBig,
    #[error("kein rust projekt gefunden (Cargo.toml fehlt oder mehrdeutig)")]
    NoCargoToml,
    #[error("kein rust projekt gefunden (Cargo.toml mehrdeutig: {0:?})")]
    AmbiguousCargoToml(Vec<String>),
    #[error("doppelter eintrag im archiv: {0}")]
    DuplicateEntry(String),
    #[error("symlink-eintrag im archiv: {0}")]
    SymlinkEntry(String),
    #[error("zu langer eintragsname im archiv ({0} bytes, limit 1024)")]
    LongName(usize),
}

pub type Result<T> = std::result::Result<T, Error>;

fn sanitize(name: &str) -> Result<String> {
    let cleaned = name.replace('\\', "/");
    if cleaned.starts_with('/') {
        return Err(Error::BadPath(name.to_string()));
    }
    let cb = cleaned.as_bytes();
    if cb.len() >= 2 && cb[1] == b':' {
        return Err(Error::BadPath(name.to_string()));
    }
    if cb.len() > 1024 {
        return Err(Error::LongName(cb.len()));
    }
    let mut parts = Vec::new();
    for part in cleaned.split('/') {
        match part {
            "" | "." => continue,
            ".." => return Err(Error::BadPath(name.to_string())),
            p => parts.push(p),
        }
    }
    Ok(parts.join("/"))
}

fn rd_u16(buf: &[u8], off: usize) -> u16 {
    if off + 2 > buf.len() {
        return 0;
    }
    (buf[off] as u16) | ((buf[off + 1] as u16) << 8)
}

fn rd_u32(buf: &[u8], off: usize) -> u32 {
    if off + 4 > buf.len() {
        return 0;
    }
    (buf[off] as u32)
        | ((buf[off + 1] as u32) << 8)
        | ((buf[off + 2] as u32) << 16)
        | ((buf[off + 3] as u32) << 24)
}

fn rd_u64(buf: &[u8], off: usize) -> u64 {
    if off + 8 > buf.len() {
        return 0;
    }
    (rd_u32(buf, off) as u64) | ((rd_u32(buf, off + 4) as u64) << 32)
}

fn scan_central<R: Read + Seek>(reader: &mut R) -> Result<()> {
    let len: u64 = reader.seek(SeekFrom::End(0))?;
    if len < 22 {
        return Ok(());
    }
    let tail_len: usize = if len < 65557 { len as usize } else { 65557 };
    reader.seek(SeekFrom::Start(len - tail_len as u64))?;
    let mut tail: Vec<u8> = vec![0u8; tail_len];
    reader.read_exact(&mut tail)?;
    let mut eocd: i64 = -1;
    let mut i: i64 = tail_len as i64 - 22;
    while i >= 0 {
        if rd_u32(&tail, i as usize) == 0x0605_4b50 {
            eocd = i;
            break;
        }
        i -= 1;
    }
    if eocd < 0 {
        return Ok(());
    }
    let e: usize = eocd as usize;
    let mut count: u64 = rd_u16(&tail, e + 10) as u64;
    let mut cd_off: u64 = rd_u32(&tail, e + 16) as u64;
    if count == 0xFFFF || cd_off == 0xFFFF_FFFF {
        if e >= 20 {
            let l: usize = e - 20;
            if rd_u32(&tail, l) == 0x0706_4b50 {
                let z64: u64 = rd_u64(&tail, l + 8);
                reader.seek(SeekFrom::Start(z64))?;
                let mut h: Vec<u8> = vec![0u8; 56];
                reader.read_exact(&mut h)?;
                if rd_u32(&h, 0) == 0x0606_4b50 {
                    count = rd_u64(&h, 32);
                    cd_off = rd_u64(&h, 48);
                }
            }
        }
    }
    if count > MAX_FILE_COUNT as u64 {
        return Err(Error::TooManyFiles(MAX_FILE_COUNT));
    }
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut pos: u64 = cd_off;
    let mut k: u64 = 0;
    while k < count {
        reader.seek(SeekFrom::Start(pos))?;
        let mut h: Vec<u8> = vec![0u8; 46];
        reader.read_exact(&mut h)?;
        if rd_u32(&h, 0) != 0x0201_4b50 {
            break;
        }
        let nl: usize = rd_u16(&h, 28) as usize;
        let el: usize = rd_u16(&h, 30) as usize;
        let cl: usize = rd_u16(&h, 32) as usize;
        let mut nb: Vec<u8> = vec![0u8; nl];
        reader.read_exact(&mut nb)?;
        let raw: String = String::from_utf8_lossy(&nb).to_string();
        let nm: String = sanitize(&raw)?;
        if !nm.is_empty() && !seen.insert(nm.clone()) {
            return Err(Error::DuplicateEntry(nm));
        }
        pos = pos + 46 + nl as u64 + el as u64 + cl as u64;
        k += 1;
    }
    Ok(())
}

pub fn read_project<R: Read + Seek>(mut reader: R) -> Result<Project> {
    scan_central(&mut reader)?;
    let mut archive = zip::ZipArchive::new(reader)?;
    if archive.len() == 0 {
        return Err(Error::Empty);
    }
    let mut files: Project = BTreeMap::new();
    let mut total: u64 = 0;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        if files.len() >= MAX_FILE_COUNT {
            return Err(Error::TooManyFiles(MAX_FILE_COUNT));
        }
        let name = sanitize(&entry.name().map_err(Error::Zip)?)?;
        if name.is_empty() {
            continue;
        }
        if let Some(mode) = entry.unix_mode() {
            if mode & 0o170000 == 0o120000 {
                return Err(Error::SymlinkEntry(name));
            }
        }
        if files.contains_key(&name) {
            return Err(Error::DuplicateEntry(name));
        }
        if entry.size() > MAX_FILE_SIZE {
            return Err(Error::FileTooBig(name));
        }
        let mut buf = Vec::with_capacity(entry.size().min(usize::MAX as u64) as usize);
        entry.read_to_end(&mut buf)?;
        total += buf.len() as u64;
        if total > MAX_TOTAL_SIZE {
            return Err(Error::TotalTooBig);
        }
        files.insert(name, buf);
    }
    if files.is_empty() {
        return Err(Error::Empty);
    }
    Ok(strip_crate_root(files)?)
}

fn strip_crate_root(files: Project) -> Result<Project> {
    if files.contains_key("Cargo.toml") {
        return Ok(files);
    }
    let mut top: Vec<String> = Vec::new();
    let mut deep: Vec<String> = Vec::new();
    for k in files.keys() {
        let Some(prefix) = k.strip_suffix("/Cargo.toml") else {
            continue;
        };
        if prefix.contains('/') {
            deep.push(format!("{prefix}/"));
        } else {
            top.push(format!("{prefix}/"));
        }
    }
    top.sort();
    deep.sort();
    let candidates: Vec<String> = if !top.is_empty() {
        top
    } else {
        deep
    };
    if candidates.len() > 1 {
        return Err(Error::AmbiguousCargoToml(candidates));
    }
    if candidates.is_empty() {
        return Err(Error::NoCargoToml);
    }
    let prefix = candidates.into_iter().next().unwrap();
    Ok(files
        .into_iter()
        .filter_map(|(k, v)| k.strip_prefix(&prefix).map(|k| (k.to_string(), v)))
        .collect())
}

pub fn write_zip_store<W: Write + Seek>(
    files: &BTreeMap<String, Vec<u8>>,
    writer: W,
) -> Result<()> {
    let mut zip = zip::ZipWriter::new(writer);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .large_file(true);
    for (name, data) in files {
        zip.start_file(name.clone(), options)?;
        zip.write_all(data)?;
    }
    zip.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn zip_of(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            for (name, data) in entries {
                w.start_file(*name, options).unwrap();
                w.write_all(data.as_bytes()).unwrap();
            }
            w.finish().unwrap();
        }
        buf.into_inner()
    }

    fn read(entries: &[(&str, &str)]) -> Result<Project> {
        read_project(Cursor::new(zip_of(entries)))
    }

    #[test]
    fn root_manifest_bleibt_unveraendert() {
        let p = read(&[
            ("Cargo.toml", "[package]\nname = \"a\"\n"),
            ("src/lib.rs", "pub fn f() {}\n"),
            ("crates/sub/Cargo.toml", "[package]\nname = \"sub\"\n"),
        ])
        .unwrap();
        assert!(p.contains_key("Cargo.toml"));
        assert!(p.contains_key("crates/sub/Cargo.toml"));
    }

    #[test]
    fn ein_top_level_ordner_mit_nested_manifest_wird_gestrippt() {
        let p = read(&[
            ("app/Cargo.toml", "[package]\nname = \"app\"\n"),
            ("app/src/lib.rs", "pub fn f() {}\n"),
            ("app/crates/util/Cargo.toml", "[package]\nname = \"util\"\n"),
        ])
        .unwrap();
        assert!(p.contains_key("Cargo.toml"));
        assert!(p.contains_key("src/lib.rs"));
        assert!(p.contains_key("crates/util/Cargo.toml"));
        assert!(!p.keys().any(|k| k.starts_with("app/")));
    }

    #[test]
    fn zwei_top_level_ordner_sind_mehrdeutig() {
        let err = read(&[
            ("a/Cargo.toml", "[package]\nname = \"a\"\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\n"),
        ])
        .unwrap_err();
        match err {
            Error::AmbiguousCargoToml(c) => assert_eq!(c, vec!["a/", "b/"]),
            other => panic!("falscher fehler: {other}"),
        }
    }

    #[test]
    fn manifest_nur_tief_ohne_top_level_bleibt_fallback() {
        let p = read(&[
            ("app/sub/Cargo.toml", "[package]\nname = \"s\"\n"),
            ("app/sub/src/lib.rs", "pub fn f() {}\n"),
        ])
        .unwrap();
        assert!(p.contains_key("Cargo.toml"));
        assert!(p.contains_key("src/lib.rs"));
    }

    #[test]
    fn dbg_dup_laenge() {
        let b = std::fs::read("/tmp/dup.zip").unwrap();
        let z = zip::ZipArchive::new(std::io::Cursor::new(b)).unwrap();
        println!("archiv-len={}", z.len());
        let names: Vec<String> = z.file_names().filter_map(|s| s.ok().map(|c| c.to_string())).collect();
        println!("names={:?}", names);
    }

    fn put16(v: &mut Vec<u8>, x: u16) {
        v.push(x as u8);
        v.push((x >> 8) as u8);
    }

    fn put32(v: &mut Vec<u8>, x: u32) {
        v.push(x as u8);
        v.push((x >> 8) as u8);
        v.push((x >> 16) as u8);
        v.push((x >> 24) as u8);
    }

    fn raw_zip(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        let mut central: Vec<u8> = Vec::new();
        for (name, data) in entries {
            let off: u32 = out.len() as u32;
            let nlen: u16 = name.len() as u16;
            let dlen: u32 = data.len() as u32;
            put32(&mut out, 0x0403_4b50);
            put16(&mut out, 20);
            put16(&mut out, 0);
            put16(&mut out, 0);
            put16(&mut out, 0);
            put16(&mut out, 0);
            put32(&mut out, 0);
            put32(&mut out, dlen);
            put32(&mut out, dlen);
            put16(&mut out, nlen);
            put16(&mut out, 0);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(data.as_bytes());
            put32(&mut central, 0x0201_4b50);
            put16(&mut central, 20);
            put16(&mut central, 20);
            put16(&mut central, 0);
            put16(&mut central, 0);
            put16(&mut central, 0);
            put16(&mut central, 0);
            put32(&mut central, 0);
            put32(&mut central, dlen);
            put32(&mut central, dlen);
            put16(&mut central, nlen);
            put16(&mut central, 0);
            put16(&mut central, 0);
            put16(&mut central, 0);
            put16(&mut central, 0);
            put32(&mut central, 0);
            put32(&mut central, off);
            central.extend_from_slice(name.as_bytes());
        }
        let cd_off: u32 = out.len() as u32;
        let cd_len: u32 = central.len() as u32;
        out.extend_from_slice(&central);
        put32(&mut out, 0x0605_4b50);
        put16(&mut out, 0);
        put16(&mut out, 0);
        put16(&mut out, entries.len() as u16);
        put16(&mut out, entries.len() as u16);
        put32(&mut out, cd_len);
        put32(&mut out, cd_off);
        put16(&mut out, 0);
        out
    }

    #[test]
    fn doppelte_eintraege_lehnen_ab() {
        let raw = raw_zip(&[("Cargo.toml", ""), ("Cargo.toml", "")]);
        let err = read_project(Cursor::new(raw)).unwrap_err();
        match err {
            Error::DuplicateEntry(n) => assert_eq!(n, "Cargo.toml"),
            other => panic!("falscher fehler: {other}"),
        }
    }

    #[test]
    fn viele_duplikate_umgehen_das_dateilimit_nicht() {
        let mut entries: Vec<(&str, &str)> = Vec::new();
        let mut i = 0;
        while i < 4097 {
            entries.push(("src/lib.rs", ""));
            i += 1;
        }
        let raw = raw_zip(&entries);
        let err = read_project(Cursor::new(raw)).unwrap_err();
        match err {
            Error::TooManyFiles(n) => assert_eq!(n, MAX_FILE_COUNT),
            other => panic!("falscher fehler: {other}"),
        }
    }

    #[test]
    fn absolute_pfade_lehnen_ab() {
        let err = read(&[
            ("/Cargo.toml", "[package]\nname = \"a\"\n"),
            ("src/lib.rs", "pub fn f() {}\n"),
        ])
        .unwrap_err();
        match err {
            Error::BadPath(_) => {}
            other => panic!("falscher fehler: {other}"),
        }
    }

    #[test]
    fn langer_eintragsname_lehnt_ab() {
        let long = "a".repeat(1100) + ".rs";
        let err = read(&[
            ("Cargo.toml", "[package]\nname = \"a\"\n"),
            (long.as_str(), "x"),
        ])
        .unwrap_err();
        match err {
            Error::LongName(n) => assert!(n > 1024),
            other => panic!("falscher fehler: {other}"),
        }
    }

    #[test]
    fn kein_manifest_lehnt_ab() {
        let err = read(&[("src/lib.rs", "pub fn f() {}\n")]).unwrap_err();
        match err {
            Error::NoCargoToml => {}
            other => panic!("falscher fehler: {other}"),
        }
    }
}
