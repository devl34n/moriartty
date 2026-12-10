//! Hosts from the user's OpenSSH configuration, for the saved sessions menu:
//! each plain `Host` alias in `~/.ssh/config` (and in the files it includes)
//! opens with one click, as `ssh ALIAS`.
//!
//! The files are only read, never written. Patterns (`*`, `?`, `!`) are
//! left out, and so is anything that isn't a plain host name, so an entry
//! can never become an option for ssh (`-oProxyCommand=...`).

use std::fs::{self, OpenOptions};
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use crate::storage;

const MAX_HOSTS: usize = 500;
/// Files read in all, includes counted.
const MAX_FILES: usize = 64;
const MAX_DEPTH: u32 = 8;
const MAX_FILE: u64 = 1 << 20;

/// The plain host aliases, in the order the files give them.
pub fn hosts() -> Vec<String> {
    let Ok(home) = storage::home_dir() else {
        return Vec::new();
    };
    let ssh_dir = home.join(".ssh");
    let mut st = State {
        home,
        ssh_dir: ssh_dir.clone(),
        hosts: Vec::new(),
        files: 0,
    };
    st.read_file(&ssh_dir.join("config"), 0);
    st.hosts
}

/// A host name or alias that can only be a destination for ssh: letters,
/// digits and `. _ - :`, not starting with '-'.
pub fn is_plain_alias(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-:".contains(c))
}

struct State {
    home: PathBuf,
    ssh_dir: PathBuf,
    hosts: Vec<String>,
    files: usize,
}

impl State {
    fn read_file(&mut self, path: &Path, depth: u32) {
        if depth > MAX_DEPTH || self.files >= MAX_FILES {
            return;
        }
        self.files += 1;
        if let Some(text) = read_small(path) {
            self.parse(&text, depth);
        }
    }

    fn parse(&mut self, text: &str, depth: u32) {
        for line in text.lines() {
            let Some((keyword, args)) = split_line(line) else {
                continue;
            };
            if keyword.eq_ignore_ascii_case("host") {
                for alias in words(args) {
                    if self.hosts.len() < MAX_HOSTS
                        && is_plain_alias(&alias)
                        && !self.hosts.contains(&alias)
                    {
                        self.hosts.push(alias);
                    }
                }
            } else if keyword.eq_ignore_ascii_case("include") {
                for pattern in words(args) {
                    for path in self.expand(&pattern) {
                        self.read_file(&path, depth + 1);
                    }
                }
            }
        }
    }

    /// The files an `Include` names: `~/` is the home directory, a relative
    /// path is in ~/.ssh, and `*` / `?` may stand for parts of the file name
    /// (not of the directories above it).
    fn expand(&self, pattern: &str) -> Vec<PathBuf> {
        let path = if let Some(rest) = pattern.strip_prefix("~/") {
            self.home.join(rest)
        } else if pattern.starts_with('/') {
            PathBuf::from(pattern)
        } else {
            self.ssh_dir.join(pattern)
        };
        let (Some(dir), Some(name)) = (path.parent(), path.file_name().and_then(|n| n.to_str()))
        else {
            return Vec::new();
        };
        if !name.contains(['*', '?']) {
            return vec![path.clone()];
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut found: Vec<PathBuf> = entries
            .flatten()
            .filter(|e| e.file_name().to_str().is_some_and(|n| wildcard(name, n)))
            .map(|e| e.path())
            .collect();
        found.sort();
        found
    }
}

/// A small regular file's text. O_NONBLOCK: opening a FIFO must not wait,
/// or the menu would hang.
fn read_small(path: &Path) -> Option<String> {
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC | libc::O_NOCTTY)
        .open(path)
        .ok()?;
    let m = f.metadata().ok()?;
    if !m.is_file() || m.len() > MAX_FILE {
        return None;
    }
    let mut bytes = Vec::new();
    f.take(MAX_FILE).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// `Keyword args` or `Keyword=args`; None for comments and blank lines.
fn split_line(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let end = line.find(|c: char| c.is_whitespace() || c == '=')?;
    let (keyword, rest) = line.split_at(end);
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=').unwrap_or(rest).trim_start();
    Some((keyword, rest))
}

/// Arguments, split at spaces; double quotes group words.
fn words(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut quoted, mut in_word) = (false, false);
    for c in args.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                in_word = true;
            }
            c if c.is_whitespace() && !quoted => {
                if in_word {
                    out.push(std::mem::take(&mut cur));
                    in_word = false;
                }
            }
            c => {
                cur.push(c);
                in_word = true;
            }
        }
    }
    if in_word {
        out.push(cur);
    }
    out
}

/// Glob-style match of a file name: `*` is any run of characters, `?` one
/// character. Like glob(3), a leading '.' is only matched by a '.'.
fn wildcard(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    if n.first() == Some(&'.') && p.first() != Some(&'.') {
        return false;
    }
    let (mut pi, mut ni) = (0, 0);
    let (mut star, mut mark) = (None, 0);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::test_support::fresh_dir;

    #[test]
    fn plain_hosts_only() {
        let d = fresh_dir("ssh-config");
        fs::create_dir(d.join("config.d")).unwrap();
        fs::write(
            d.join("config.d").join("work.conf"),
            "Host work-db\n  HostName 10.0.0.5\n",
        )
        .unwrap();
        fs::write(d.join("config.d").join(".hidden.conf"), "Host hidden\n").unwrap();
        let mut st = State {
            home: d.clone(),
            ssh_dir: d.clone(),
            hosts: Vec::new(),
            files: 0,
        };
        st.parse(
            "# comment\n\
             Host prod staging *.example.com !bad\n\
             \x20 User admin\n\
             Host=\"quoted one\" gw\n\
             host -oProxyCommand=x a;b\n\
             Include config.d/*.conf\n\
             Match host x\n\
             Host prod\n",
            0,
        );
        assert_eq!(st.hosts, ["prod", "staging", "gw", "work-db"]);
    }

    #[test]
    fn aliases() {
        assert!(is_plain_alias("db-1.example.com"));
        assert!(is_plain_alias("gw_2"));
        assert!(!is_plain_alias("-oProxyCommand=x"));
        assert!(!is_plain_alias("a b"));
        assert!(!is_plain_alias("user@host"));
        assert!(!is_plain_alias(""));
    }

    #[test]
    fn wildcards() {
        assert!(wildcard("*.conf", "a.conf"));
        assert!(!wildcard("*.conf", "a.conf.bak"));
        assert!(wildcard("h?st*", "host-1"));
        assert!(!wildcard("*", ".hidden"));
        assert!(wildcard(".*", ".hidden"));
    }
}
