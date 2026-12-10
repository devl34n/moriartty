//! "Set Up Shell Integration…" on the Features page: adds the line that
//! loads moriartty's shell integration script to the user's shell startup
//! file. The settings window shows the file and the exact lines first, and
//! nothing changes without that confirmation. A file that already loads the
//! script is left alone.

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::storage;

/// Where the packages install the scripts.
pub const SCRIPT_DIR: &str = "/usr/share/moriartty/shell-integration";
/// In every line that loads one of the scripts.
const MARKER: &str = "moriartty/shell-integration/moriartty.";
const MAX_FILE: u64 = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
}

impl Shell {
    pub fn name(self) -> &'static str {
        match self {
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Fish => "fish",
        }
    }

    fn from_program(p: &str) -> Option<Shell> {
        match Path::new(p).file_name()?.to_str()? {
            "bash" => Some(Shell::Bash),
            "zsh" => Some(Shell::Zsh),
            "fish" => Some(Shell::Fish),
            _ => None,
        }
    }
}

/// What "Set Up" would do.
pub struct Plan {
    pub shell: Shell,
    pub file: PathBuf,
    /// The lines added at the end of `file`.
    pub text: String,
    /// `file` already loads the script.
    pub done: bool,
}

/// The user's shell: the Shell setting, else $SHELL, else the passwd entry.
fn user_shell(setting: &str) -> Option<String> {
    let setting = setting.trim();
    if !setting.is_empty() {
        return Some(setting.to_string());
    }
    if let Some(s) = std::env::var_os("SHELL")
        .and_then(|s| s.into_string().ok())
        .filter(|s| !s.is_empty())
    {
        return Some(s);
    }
    nix::unistd::User::from_uid(nix::unistd::getuid())
        .ok()
        .flatten()
        .and_then(|u| u.shell.into_os_string().into_string().ok())
}

/// Work out the file and the lines for the user's shell (`shell_setting`
/// is the Shell setting, empty for the login shell).
pub fn plan(shell_setting: &str) -> Result<Plan, String> {
    let program = user_shell(shell_setting).ok_or("Your shell could not be determined.")?;
    let shell = Shell::from_program(&program).ok_or_else(|| {
        format!("Shell integration is available for bash, zsh and fish; your shell is {program}.")
    })?;
    let script = format!("{SCRIPT_DIR}/moriartty.{}", shell.name());
    if !Path::new(&script).is_file() {
        return Err(format!(
            "{script} is not installed here. The scripts come with moriartty's packages."
        ));
    }
    let home = storage::home_dir()?;
    let comment =
        "# moriartty shell integration: jump between prompts, hear when long commands end";
    let (file, text) = match shell {
        Shell::Bash => (
            home.join(".bashrc"),
            format!("\n{comment}\n[ -r {script} ] && . {script}\n"),
        ),
        Shell::Zsh => {
            let dir = std::env::var_os("ZDOTDIR")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| home.clone());
            (
                dir.join(".zshrc"),
                format!("\n{comment}\n[[ -r {script} ]] && . {script}\n"),
            )
        }
        // fish reads every file in conf.d: one of its own, nothing edited.
        Shell::Fish => {
            let config = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| home.join(".config"));
            (
                config.join("fish").join("conf.d").join("moriartty.fish"),
                format!("{comment}\ntest -r {script}; and source {script}\n"),
            )
        }
    };
    let done = read_text(&file)?.is_some_and(|t| t.contains(MARKER));
    Ok(Plan {
        shell,
        file,
        text,
        done,
    })
}

/// The file's text, None if there is no such file. Anything but a regular
/// file (a FIFO, say) is refused.
fn read_text(path: &Path) -> Result<Option<String>, String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    match fs::metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(err(e)),
        Ok(m) if !m.is_file() => return Err(format!("{} is not a regular file", path.display())),
        Ok(_) => {}
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(err)?
        .take(MAX_FILE)
        .read_to_end(&mut bytes)
        .map_err(err)?;
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

/// Add the lines, unless the file has meanwhile come to load the script.
pub fn apply(plan: &Plan) -> Result<(), String> {
    let err = |e: std::io::Error| format!("{}: {e}", plan.file.display());
    let existing = read_text(&plan.file)?;
    if existing.as_deref().is_some_and(|t| t.contains(MARKER)) {
        return Ok(());
    }
    if let Some(dir) = plan.file.parent() {
        fs::create_dir_all(dir).map_err(err)?;
    }
    let mut text = String::new();
    if existing
        .as_deref()
        .is_some_and(|t| !t.is_empty() && !t.ends_with('\n'))
    {
        text.push('\n');
    }
    text.push_str(&plan.text);
    let mut f = OpenOptions::new()
        .append(true)
        .create(true)
        .open(&plan.file)
        .map_err(err)?;
    f.write_all(text.as_bytes()).map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::test_support::fresh_dir;

    #[test]
    fn adds_the_line_once() {
        let d = fresh_dir("shell-setup");
        let rc = d.join("rc");
        fs::write(&rc, "alias ll='ls -l'").unwrap();
        let plan = Plan {
            shell: Shell::Bash,
            file: rc.clone(),
            text: format!(
                "\n[ -r {SCRIPT_DIR}/moriartty.bash ] && . {SCRIPT_DIR}/moriartty.bash\n"
            ),
            done: false,
        };
        apply(&plan).unwrap();
        apply(&plan).unwrap();
        let text = fs::read_to_string(&rc).unwrap();
        assert_eq!(text.matches(MARKER).count(), 2, "{text}");
        assert!(text.starts_with("alias ll='ls -l'\n\n[ -r "), "{text}");

        let fish = d.join("fish").join("conf.d").join("moriartty.fish");
        let plan = Plan {
            shell: Shell::Fish,
            file: fish.clone(),
            text: format!("test -r {SCRIPT_DIR}/moriartty.fish\n"),
            done: false,
        };
        apply(&plan).unwrap();
        assert!(fs::read_to_string(&fish).unwrap().contains(MARKER));
    }

    #[test]
    fn shells() {
        assert_eq!(Shell::from_program("/usr/bin/zsh"), Some(Shell::Zsh));
        assert_eq!(Shell::from_program("/bin/bash"), Some(Shell::Bash));
        assert_eq!(Shell::from_program("fish"), Some(Shell::Fish));
        assert_eq!(Shell::from_program("/usr/bin/nu"), None);
    }
}
