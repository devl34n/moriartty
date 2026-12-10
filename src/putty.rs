//! `moriartty -import-putty`: PuTTY's saved sessions as moriartty sessions.
//!
//! PuTTY on Linux keeps one file per session in `~/.putty/sessions` (or
//! `~/.config/putty/sessions`). PuTTY on Windows keeps them in the registry;
//! `reg export HKCU\Software\SimonTatham\PuTTY\Sessions putty.reg` writes
//! them to a file, which is read here too.
//!
//! An SSH session becomes a moriartty session that runs `ssh [-p PORT]
//! [USER@]HOST`, with PuTTY's colours, window size, scrollback, cursor,
//! window title, terminal type and Backspace key. Nothing that widens access
//! is carried over (agent or X11 forwarding, port forwardings, proxies, key
//! files), and neither is logging: the report lists those for the user to
//! set up in ~/.ssh/config. Other protocols (telnet, serial, ...) are
//! skipped, and an existing moriartty session is never replaced.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{BackspaceKey, Colours, CursorType, Rgb, Settings};
use crate::{paste, storage, validate};

/// Larger files are not PuTTY settings.
const MAX_FILE: u64 = 16 << 20;
const MAX_SESSIONS: usize = 1000;

/// One session as PuTTY stored it: its name and its values.
struct Raw {
    name: String,
    values: BTreeMap<String, String>,
}

/// What an import did, to show the user.
#[derive(Default)]
pub struct Report {
    /// Session name and the command it runs.
    pub imported: Vec<(String, String)>,
    /// Session name and why it was left out.
    pub skipped: Vec<(String, String)>,
    /// Session name and a PuTTY setting that was not carried over.
    pub not_carried: Vec<(String, String)>,
}

impl Report {
    pub fn text(&self) -> String {
        let mut out = String::new();
        let n = self.imported.len();
        if n == 0 {
            out.push_str("No PuTTY sessions were imported.\n");
        } else {
            let s = if n == 1 { "" } else { "s" };
            out.push_str(&format!("Imported {n} PuTTY session{s}:\n"));
            for (name, command) in &self.imported {
                out.push_str(&format!("  {name}  ({command})\n"));
            }
        }
        if !self.skipped.is_empty() {
            out.push_str("\nSkipped:\n");
            for (name, why) in &self.skipped {
                out.push_str(&format!("  {name}: {why}\n"));
            }
        }
        if !self.not_carried.is_empty() {
            out.push_str("\nNot carried over (set these up in ~/.ssh/config if you need them):\n");
            for (name, what) in &self.not_carried {
                out.push_str(&format!("  {name}: {what}\n"));
            }
        }
        if n > 0 {
            out.push_str(
                "\nOpen them from the \u{25be} next to the tabs, or with: moriartty -load NAME\n",
            );
        }
        out
    }
}

/// Import from `path` (a sessions folder, one session file, or a .reg file
/// exported on Windows), or from PuTTY's usual folders.
pub fn import(path: Option<&Path>) -> Result<Report, String> {
    let mut report = Report::default();
    let raws = match path {
        Some(p) => read_source(p, &mut report)?,
        None => {
            let dirs = default_dirs();
            match dirs.iter().find(|d| d.is_dir()) {
                Some(d) => read_dir(d, &mut report)?,
                None => {
                    let looked: Vec<String> =
                        dirs.iter().map(|d| d.display().to_string()).collect();
                    return Err(format!(
                        "no PuTTY sessions found in {}. Give the folder that holds them, or a \
                         file exported on Windows with:\n  \
                         reg export HKCU\\Software\\SimonTatham\\PuTTY\\Sessions putty.reg",
                        looked.join(" or ")
                    ));
                }
            }
        }
    };
    add_sessions(raws, &mut report);
    Ok(report)
}

fn default_dirs() -> Vec<PathBuf> {
    let Ok(home) = storage::home_dir() else {
        return Vec::new();
    };
    let config = match std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
        Some(p) if p.is_absolute() => p,
        _ => home.join(".config"),
    };
    vec![
        home.join(".putty").join("sessions"),
        config.join("putty").join("sessions"),
    ]
}

fn read_source(p: &Path, report: &mut Report) -> Result<Vec<Raw>, String> {
    let m = fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
    if m.is_dir() {
        return read_dir(p, report);
    }
    let bytes = read_limited(p)?;
    if looks_like_reg(&bytes) {
        return Ok(parse_reg(&decode_text(&bytes)));
    }
    let name = p
        .file_name()
        .and_then(|n| n.to_str())
        .map(unmunge)
        .unwrap_or_default();
    Ok(vec![Raw {
        name,
        values: parse_unix(&String::from_utf8_lossy(&bytes)),
    }])
}

fn read_limited(p: &Path) -> Result<Vec<u8>, String> {
    let err = |e: std::io::Error| format!("{}: {e}", p.display());
    let m = fs::metadata(p).map_err(err)?;
    if !m.is_file() {
        return Err(format!("{} is not a regular file", p.display()));
    }
    if m.len() > MAX_FILE {
        return Err(format!("{} is too large to be PuTTY settings", p.display()));
    }
    fs::read(p).map_err(err)
}

/// PuTTY's folder of session files, one per session, named after it.
fn read_dir(dir: &Path, report: &mut Report) -> Result<Vec<Raw>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.sort();
    let mut raws = Vec::new();
    for f in files.into_iter().take(MAX_SESSIONS) {
        let Some(fname) = f.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        // Editor backups and the like; PuTTY never starts a name with '.'.
        if fname.starts_with('.') || f.is_dir() {
            continue;
        }
        let name = unmunge(fname);
        match read_limited(&f) {
            Ok(bytes) => raws.push(Raw {
                name,
                values: parse_unix(&String::from_utf8_lossy(&bytes)),
            }),
            Err(e) => report.skipped.push((clean(&name, 80), clean(&e, 300))),
        }
    }
    Ok(raws)
}

/// `Key=Value` lines.
fn parse_unix(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim_end_matches('\r').to_string()))
        .collect()
}

/// PuTTY writes session names with %XX for spaces, slashes and the like.
fn unmunge(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok();
            if let Some(v) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `reg export` writes UTF-16 with a byte order mark; REGEDIT4 files are
/// 8-bit text.
fn decode_text(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], le: bool| -> String {
        let units = rest.chunks_exact(2).map(|c| {
            if le {
                u16::from_le_bytes([c[0], c[1]])
            } else {
                u16::from_be_bytes([c[0], c[1]])
            }
        });
        char::decode_utf16(units)
            .map(|r| r.unwrap_or('\u{FFFD}'))
            .collect()
    };
    if let Some(rest) = bytes.strip_prefix(b"\xFF\xFE") {
        utf16(rest, true)
    } else if let Some(rest) = bytes.strip_prefix(b"\xFE\xFF") {
        utf16(rest, false)
    } else {
        let rest = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        String::from_utf8_lossy(rest).into_owned()
    }
}

fn looks_like_reg(bytes: &[u8]) -> bool {
    let head: String = decode_text(&bytes[..bytes.len().min(512)])
        .chars()
        .take(64)
        .collect();
    let head = head.trim_start();
    head.starts_with("Windows Registry Editor") || head.starts_with("REGEDIT")
}

/// The sessions in a registry export.
fn parse_reg(text: &str) -> Vec<Raw> {
    let mut raws: Vec<Raw> = Vec::new();
    let mut current: Option<usize> = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(key) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = session_key_name(key).map(|name| {
                raws.push(Raw {
                    name,
                    values: BTreeMap::new(),
                });
                raws.len() - 1
            });
            continue;
        }
        let Some(i) = current else {
            continue;
        };
        if let Some((k, v)) = parse_reg_value(line) {
            raws[i].values.insert(k, v);
        }
    }
    raws.truncate(MAX_SESSIONS);
    raws
}

/// `HKEY_CURRENT_USER\Software\SimonTatham\PuTTY\Sessions\NAME` → NAME.
fn session_key_name(key: &str) -> Option<String> {
    // "[-HKEY_...]" deletes a key.
    if key.starts_with('-') {
        return None;
    }
    // ASCII lowercase keeps every byte where it was, so `at` fits `key` too.
    let lower = key.to_ascii_lowercase();
    let marker = "\\simontatham\\putty\\sessions\\";
    let at = lower.rfind(marker)?;
    let name = &key[at + marker.len()..];
    (!name.is_empty() && !name.contains('\\')).then(|| unmunge(name))
}

/// `"Key"="text"` or `"Key"=dword:0000001f`; other kinds aren't needed.
fn parse_reg_value(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix('"')?;
    let (key, rest) = rest.split_once("\"=")?;
    if let Some(hex) = rest.strip_prefix("dword:") {
        let n = u32::from_str_radix(hex.trim(), 16).ok()?;
        return Some((key.to_string(), n.to_string()));
    }
    let body = rest.strip_prefix('"')?;
    let mut value = String::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => value.push(chars.next()?),
            '"' => return Some((key.to_string(), value)),
            c => value.push(c),
        }
    }
    None
}

/// A host or user name ssh takes as one plain argument: no spaces, quotes or
/// control characters, and no leading '-' that would make it an option.
fn ssh_word(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-@:%[]".contains(c))
}

/// PuTTY's 22 colours are moriartty's in another order. PuTTY's bold
/// background has no counterpart. None unless all of them are readable.
fn colours(v: &BTreeMap<String, String>) -> Option<Colours> {
    let c = |i: usize| -> Option<Rgb> {
        let text = v.get(&format!("Colour{i}"))?;
        let mut parts = text.split(',').map(|p| p.trim().parse::<u8>().ok());
        let rgb = [parts.next()??, parts.next()??, parts.next()??];
        parts.next().is_none().then_some(rgb)
    };
    let mut ansi = [[0u8; 3]; 16];
    for i in 0..8 {
        ansi[i] = c(6 + 2 * i)?;
        ansi[8 + i] = c(7 + 2 * i)?;
    }
    Some(Colours {
        foreground: c(0)?,
        bold_foreground: c(1)?,
        background: c(2)?,
        cursor_text: c(4)?,
        cursor: c(5)?,
        ansi,
    })
}

/// One PuTTY session as moriartty settings, with the command line to show
/// and the PuTTY settings that were left behind; or why it can't be used.
fn convert(raw: &Raw) -> Result<(Settings, String, Vec<String>), String> {
    let v = &raw.values;
    let get = |k: &str| v.get(k).map(|s| s.trim()).filter(|s| !s.is_empty());

    let protocol = get("Protocol").unwrap_or("ssh");
    if !protocol.eq_ignore_ascii_case("ssh") {
        return Err(format!("uses {protocol}; moriartty sessions run ssh"));
    }
    let host = get("HostName").ok_or("no host name")?;
    if !ssh_word(host) {
        return Err("its host name isn't one plain word ssh can take".into());
    }
    let mut dest = host.to_string();
    if let Some(user) = get("UserName") {
        if !host.contains('@') {
            if !ssh_word(user) || user.contains('@') {
                return Err("its user name isn't one plain word ssh can take".into());
            }
            dest = format!("{user}@{host}");
        }
    }
    let mut command = vec!["ssh".to_string()];
    if let Some(port) = get("PortNumber").and_then(|p| p.parse::<u16>().ok()) {
        if port != 22 && port != 0 {
            command.push("-p".into());
            command.push(port.to_string());
        }
    }
    command.push(dest);

    let mut s = Settings {
        command,
        ..Settings::default()
    };
    if let Some(c) = colours(v) {
        s.auto_colours = false;
        s.colours = c;
    }
    if let Some(n) = get("TermWidth").and_then(|x| x.parse::<u16>().ok()) {
        s.columns = n;
    }
    if let Some(n) = get("TermHeight").and_then(|x| x.parse::<u16>().ok()) {
        s.rows = n;
    }
    if let Some(n) = get("ScrollbackLines").and_then(|x| x.parse::<u32>().ok()) {
        s.scrollback = n;
    }
    match get("CurType") {
        Some("1") => s.cursor = CursorType::Underline,
        Some("2") => s.cursor = CursorType::Vertical,
        _ => {}
    }
    s.cursor_blink = get("BlinkCur") == Some("1");
    if let Some(t) = get("WinTitle") {
        s.wintitle = clean(t, 200);
    }
    // "xterm" is PuTTY's default, and would give fewer colours than ours.
    if let Some(t) = get("TerminalType") {
        if t != "xterm" && validate::term_type(t).is_ok() {
            s.term_type = t.to_string();
        }
    }
    match get("BackspaceIsDelete") {
        Some("0") => s.backspace = BackspaceKey::ControlH,
        Some("1") => s.backspace = BackspaceKey::ControlQuestion,
        _ => {}
    }

    let mut left = Vec::new();
    match get("Font") {
        // PuTTY on Linux: a Pango font, as moriartty uses.
        Some(f) if f.starts_with("client:") => {
            let f = f["client:".len()..].trim();
            if !f.is_empty() && !f.chars().any(char::is_control) {
                s.font = f.to_string();
            }
        }
        // A Windows font (Consolas, ...) or an X server font. A missing font
        // isn't replaced by a monospaced one, so Monospace is used instead,
        // at the session's size.
        Some(f) => {
            let size = get("FontHeight")
                .and_then(|h| h.parse::<u32>().ok())
                .filter(|h| (6..=72).contains(h));
            if let Some(size) = size {
                s.font = format!("Monospace {size}");
            }
            left.push(format!("font {f} (Monospace is used)"));
        }
        None => {}
    }
    if let Some(k) = get("PublicKeyFile") {
        left.push(format!(
            "key file {k} (convert it with: puttygen KEY.ppk -O private-openssh -o ~/.ssh/KEY)"
        ));
    }
    if get("AgentFwd") == Some("1") {
        left.push("agent forwarding".into());
    }
    if get("X11Forward") == Some("1") {
        left.push("X11 forwarding".into());
    }
    if get("PortForwardings").is_some() {
        left.push("port forwardings".into());
    }
    if get("ProxyMethod").is_some_and(|m| m != "0") {
        left.push("proxy".into());
    }
    if get("RemoteCommand").is_some() {
        left.push("remote command".into());
    }
    if get("LogType").is_some_and(|t| t != "0") {
        left.push("session logging (turn it on in Settings, Logging)".into());
    }
    s.sanitize();
    let shown = s.command.join(" ");
    Ok((s, shown, left))
}

/// A moriartty session name for a PuTTY one: moriartty's are file names
/// with a few safe characters (`validate::session_name`); others become '-'.
fn session_name(raw: &str) -> Option<String> {
    let mapped: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || " ._-@+()".contains(c) {
                c
            } else {
                '-'
            }
        })
        .take(64)
        .collect();
    let name = mapped.trim().trim_start_matches('.').trim().to_string();
    validate::session_name(&name).ok().map(|()| name)
}

/// Text from the files, safe to print in a terminal.
fn clean(s: &str, max: usize) -> String {
    s.chars()
        .map(|c| {
            if c.is_control() || paste::is_invisible(c) {
                '?'
            } else {
                c
            }
        })
        .take(max)
        .collect()
}

fn add_sessions(raws: Vec<Raw>, report: &mut Report) {
    let mut taken = storage::list_sessions();
    for raw in raws {
        let shown_name = clean(&raw.name, 80);
        if raw.name == storage::DEFAULT_SESSION {
            report
                .skipped
                .push((shown_name, "PuTTY's own defaults are not imported".into()));
            continue;
        }
        let Some(name) = session_name(&raw.name) else {
            report
                .skipped
                .push((shown_name, "no usable session name".into()));
            continue;
        };
        if taken.contains(&name) {
            report.skipped.push((
                name,
                "a moriartty session with this name already exists".into(),
            ));
            continue;
        }
        match convert(&raw) {
            Err(why) => report.skipped.push((name, clean(&why, 200))),
            Ok((s, shown, left)) => match storage::save_session(&name, &s) {
                Ok(()) => {
                    for what in left {
                        report.not_carried.push((name.clone(), clean(&what, 300)));
                    }
                    report.imported.push((name.clone(), shown));
                    taken.push(name);
                }
                Err(e) => report.skipped.push((name, clean(&e, 300))),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(name: &str, text: &str) -> Raw {
        Raw {
            name: name.into(),
            values: parse_unix(text),
        }
    }

    #[test]
    fn linux_session() {
        let r = raw(
            &unmunge("prod%20db"),
            "HostName=db.example.com\nPortNumber=2222\nUserName=admin\nProtocol=ssh\n\
             TermWidth=120\nTermHeight=40\nScrollbackLines=5000\nCurType=2\nBlinkCur=1\n\
             Font=client:DejaVu Sans Mono 11\nAgentFwd=1\nTerminalType=xterm\n",
        );
        assert_eq!(r.name, "prod db");
        let (s, shown, left) = convert(&r).unwrap();
        assert_eq!(s.command, ["ssh", "-p", "2222", "admin@db.example.com"]);
        assert_eq!(shown, "ssh -p 2222 admin@db.example.com");
        assert_eq!((s.columns, s.rows, s.scrollback), (120, 40, 5000));
        assert_eq!(s.cursor, CursorType::Vertical);
        assert!(s.cursor_blink);
        assert_eq!(s.font, "DejaVu Sans Mono 11");
        assert_eq!(s.term_type, "xterm-256color");
        assert!(s.auto_colours);
        assert_eq!(left, ["agent forwarding"]);
    }

    #[test]
    fn colours_map_to_moriartty_order() {
        let mut text = String::from("HostName=h\n");
        for i in 0..22 {
            text.push_str(&format!("Colour{i}={i},{},{}\n", i + 100, 200 - i));
        }
        let (s, _, _) = convert(&raw("c", &text)).unwrap();
        assert!(!s.auto_colours);
        assert_eq!(s.colours.foreground, [0, 100, 200]);
        assert_eq!(s.colours.bold_foreground, [1, 101, 199]);
        assert_eq!(s.colours.background, [2, 102, 198]);
        assert_eq!(s.colours.cursor_text, [4, 104, 196]);
        assert_eq!(s.colours.cursor, [5, 105, 195]);
        // ANSI red is Colour8, bold red Colour9.
        assert_eq!(s.colours.ansi[1], [8, 108, 192]);
        assert_eq!(s.colours.ansi[9], [9, 109, 191]);
        assert_eq!(s.colours.ansi[15], [21, 121, 179]);
    }

    const REG: &str = "Windows Registry Editor Version 5.00\r\n\r\n\
        [HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\router%20(telnet)]\r\n\
        \"HostName\"=\"192.0.2.1\"\r\n\
        \"Protocol\"=\"telnet\"\r\n\r\n\
        [HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\web]\r\n\
        \"HostName\"=\"web.example.com\"\r\n\
        \"PortNumber\"=dword:00000016\r\n\
        \"Font\"=\"Consolas\"\r\n\
        \"FontHeight\"=dword:0000000a\r\n\
        \"PublicKeyFile\"=\"C:\\\\Users\\\\me\\\\web.ppk\"\r\n";

    #[test]
    fn windows_export() {
        let mut bytes = vec![0xFF, 0xFE];
        for unit in REG.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        assert!(looks_like_reg(&bytes));
        let raws = parse_reg(&decode_text(&bytes));
        assert_eq!(raws.len(), 2);
        assert_eq!(raws[0].name, "router (telnet)");
        assert!(convert(&raws[0]).unwrap_err().contains("telnet"));
        let (s, shown, left) = convert(&raws[1]).unwrap();
        // Port 22 (0x16) is ssh's own default.
        assert_eq!(shown, "ssh web.example.com");
        assert_eq!(s.font, "Monospace 10");
        assert!(left.iter().any(|l| l.contains("Consolas")), "{left:?}");
        assert!(
            left.iter().any(|l| l.contains(r"C:\Users\me\web.ppk")),
            "{left:?}"
        );
    }

    #[test]
    fn unsafe_values_are_refused() {
        for host in ["-oProxyCommand=evil", "a b", "x\ny", "", "h;rm"] {
            let r = Raw {
                name: "x".into(),
                values: BTreeMap::from([("HostName".to_string(), host.to_string())]),
            };
            assert!(convert(&r).is_err(), "{host:?}");
        }
        let r = raw("x", "HostName=h\nUserName=-l\n");
        assert!(convert(&r).is_err());
    }

    #[test]
    fn names() {
        assert_eq!(
            session_name("prod/db:5432").as_deref(),
            Some("prod-db-5432")
        );
        assert_eq!(session_name("  .hidden ").as_deref(), Some("hidden"));
        assert_eq!(session_name("..."), None);
        assert_eq!(unmunge("a%2Fb%zz"), "a/b%zz");
        assert_eq!(clean("a\u{1b}[31mb\u{202e}", 80), "a?[31mb?");
    }

    #[test]
    fn import_never_replaces() {
        let d = storage::test_support::fresh_dir("putty-import");
        fs::write(d.join("PuTTY%20import%20test"), "HostName=example.com\n").unwrap();
        fs::write(
            d.join("telnet%20import%20test"),
            "HostName=example.com\nProtocol=telnet\n",
        )
        .unwrap();
        let r = import(Some(d.as_path())).unwrap();
        assert_eq!(r.imported.len(), 1, "{}", r.text());
        assert_eq!(
            storage::load_session("PuTTY import test").unwrap().command,
            ["ssh", "example.com"]
        );
        let again = import(Some(d.as_path())).unwrap();
        assert!(again.imported.is_empty());
        assert!(again
            .skipped
            .iter()
            .any(|(n, why)| n == "PuTTY import test" && why.contains("exists")));
        storage::delete_session("PuTTY import test").unwrap();
    }
}
