//! "Open folders from the file manager in a new tab" (Settings, Behaviour).
//!
//! The file manager entries run `moriartty -tab -dir FOLDER`. With that
//! setting on, this second moriartty hands the folder to the one already
//! running, through a socket only the user can reach, and exits; the running
//! one opens it in a new tab (`ui::terminal::open_folder_tab`). With no
//! moriartty running, or the setting off, it opens a window of its own, as
//! it always did.
//!
//! A request carries a directory and, so the window may come to the front,
//! the desktop's activation token: no command and no settings. The listener
//! only runs, and only accepts requests, while the setting is on, and the
//! directory is checked again where it is used. A program running as the
//! user can thus open the user's shell in a folder, which it could do by
//! running `moriartty -dir` itself anyway.

use std::cell::RefCell;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::fd::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use gtk::glib;

use crate::{storage, validate};

const MAGIC: &str = "moriartty-tab 1";
const MAX_REQUEST: u64 = 8192;
/// How long the listener waits for a request's text. It runs on the main
/// thread, so this is short; the sender writes it right after connecting.
const READ_TIMEOUT: Duration = Duration::from_millis(500);
/// How long the sender waits for the tab to open.
const REPLY_TIMEOUT: Duration = Duration::from_secs(5);

/// A folder to open, from another moriartty.
pub struct Request {
    pub dir: PathBuf,
    pub activation_token: Option<String>,
}

struct Listening {
    path: PathBuf,
    source: glib::SourceId,
}

thread_local! {
    static LISTENING: RefCell<Option<Listening>> = const { RefCell::new(None) };
}

/// Whether Default Settings have the setting on. Only the saved Default
/// Settings count: the behaviour belongs to no one window.
pub fn enabled() -> bool {
    storage::load_session(storage::DEFAULT_SESSION).is_ok_and(|s| s.open_folders_in_tab)
}

/// `$XDG_RUNTIME_DIR/moriartty/tabs.sock`, in a directory that is ours alone
/// (0700, no symlink). None where there is no runtime directory.
fn socket_path() -> Option<PathBuf> {
    let run = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())?;
    let dir = run.join("moriartty");
    storage::ensure_private_dir(&dir).ok()?;
    Some(dir.join("tabs.sock"))
}

/// An activation token is plain printable ASCII.
fn valid_token(t: &str) -> bool {
    !t.is_empty() && t.len() <= 512 && t.chars().all(|c| c.is_ascii_graphic())
}

fn encode(dir: &Path, token: Option<&str>) -> Option<String> {
    let dir = dir.to_str()?;
    validate::path(dir).ok()?;
    if !Path::new(dir).is_absolute() {
        return None;
    }
    let token = token.filter(|t| valid_token(t)).unwrap_or("");
    Some(format!("{MAGIC}\n{dir}\n{token}\n"))
}

fn decode(text: &str) -> Option<Request> {
    let mut lines = text.split('\n');
    if lines.next()? != MAGIC {
        return None;
    }
    let dir = lines.next()?;
    validate::path(dir).ok()?;
    let dir = PathBuf::from(dir);
    if !dir.is_absolute() {
        return None;
    }
    let activation_token = lines.next().filter(|t| valid_token(t)).map(String::from);
    Some(Request {
        dir,
        activation_token,
    })
}

/// Hand `dir` to a running moriartty. True if it opened it; false means:
/// open a window here, as without the setting.
pub fn send(dir: &Path) -> bool {
    let token = std::env::var("XDG_ACTIVATION_TOKEN")
        .or_else(|_| std::env::var("DESKTOP_STARTUP_ID"))
        .ok();
    let (Some(path), Some(msg)) = (socket_path(), encode(dir, token.as_deref())) else {
        return false;
    };
    let Ok(mut s) = UnixStream::connect(&path) else {
        return false;
    };
    let _ = s.set_write_timeout(Some(REPLY_TIMEOUT));
    let _ = s.set_read_timeout(Some(REPLY_TIMEOUT));
    if s.write_all(msg.as_bytes()).is_err() || s.shutdown(Shutdown::Write).is_err() {
        return false;
    }
    let mut reply = String::new();
    s.take(16).read_to_string(&mut reply).is_ok() && reply == "ok\n"
}

/// Take requests, if the setting is on and no other moriartty takes them
/// already. `open` opens a folder, and says whether it could. Called whenever
/// a window opens or settings are applied; does nothing if already listening.
pub fn listen(open: impl Fn(Request) -> bool + 'static) {
    if LISTENING.with_borrow(Option::is_some) || !enabled() {
        return;
    }
    let Some(path) = socket_path() else {
        return;
    };
    // Another moriartty answers there: it takes the requests.
    if UnixStream::connect(&path).is_ok() {
        return;
    }
    // Left behind by a moriartty that ended without removing it.
    let _ = std::fs::remove_file(&path);
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(e) => {
            crate::ui::debug(format!(
                "folder tabs: cannot listen at {}: {e}",
                path.display()
            ));
            return;
        }
    };
    if listener.set_nonblocking(true).is_err() {
        let _ = std::fs::remove_file(&path);
        return;
    }
    let fd = listener.as_raw_fd();
    let source = crate::sys::unix_fd_add_local(
        fd,
        glib::IOCondition::IN,
        glib::Priority::DEFAULT,
        move |_, _| {
            loop {
                match listener.accept() {
                    Ok((stream, _)) => answer(stream, &open),
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    // WouldBlock: all taken.
                    Err(_) => break,
                }
            }
            glib::ControlFlow::Continue
        },
    );
    match source {
        Some(source) => LISTENING.set(Some(Listening { path, source })),
        None => {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// Read one request and say whether it was opened.
fn answer(mut stream: UnixStream, open: &impl Fn(Request) -> bool) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let _ = stream.set_write_timeout(Some(READ_TIMEOUT));
    let mut buf = Vec::new();
    let read = (&mut stream)
        .take(MAX_REQUEST)
        .read_to_end(&mut buf)
        .is_ok();
    let opened = read
        && enabled()
        && std::str::from_utf8(&buf)
            .ok()
            .and_then(decode)
            .is_some_and(open);
    let _ = stream.write_all(if opened { b"ok\n" } else { b"no\n" });
}

/// Stop listening and remove the socket, as this moriartty ends, so the next
/// request opens a window of its own at once.
pub fn stop() {
    if let Some(l) = LISTENING.take() {
        l.source.remove();
        let _ = std::fs::remove_file(&l.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_round_trip() {
        let msg = encode(Path::new("/tmp/a folder"), Some("token-1.2")).unwrap();
        let r = decode(&msg).unwrap();
        assert_eq!(r.dir, PathBuf::from("/tmp/a folder"));
        assert_eq!(r.activation_token.as_deref(), Some("token-1.2"));

        assert!(encode(Path::new("relative"), None).is_none());
        assert!(encode(Path::new("/tmp/x\ny"), None).is_none());
        assert!(decode("something else\n/tmp\n\n").is_none());
        assert!(decode("moriartty-tab 1\nrelative\n\n").is_none());
        assert!(decode("moriartty-tab 1\n/tmp\u{1b}[31m\n\n").is_none());
        // A token that isn't plain text is left out; the request stands.
        let r = decode("moriartty-tab 1\n/tmp\nbad token\n").unwrap();
        assert_eq!(r.activation_token, None);
    }

    #[test]
    fn refused_while_the_setting_is_off() {
        // The tests' Default Settings have it off, as everyone's do at first.
        let (mut client, server) = UnixStream::pair().unwrap();
        client
            .write_all(encode(Path::new("/tmp"), None).unwrap().as_bytes())
            .unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        answer(server, &|_: Request| -> bool {
            panic!("must not open anything")
        });
        let mut reply = String::new();
        client.read_to_string(&mut reply).unwrap();
        assert_eq!(reply, "no\n");
    }
}
