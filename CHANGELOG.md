# Changelog

All notable changes to moriartty. The packages carry the same notes
(`packaging/moriartty.spec`, AppStream metadata). A release's GitHub page
shows its section from this file, so every release needs one.

## 1.2.0 — 2026-12-19

Tabs
- Tabs can be given a colour, to tell them apart at a glance: double-click
  the tab (or press Ctrl+Shift+R) and pick one under its name. The colour
  shows at once and stays with the tab while it is open, also when it is
  dragged to another window. It is never saved: a new tab starts without
  one.

## 1.1.0 — 2026-12-10

Sessions
- Saved sessions open in a new tab of the window, not a new window. Each
  tab now has its own settings: a session's tab keeps its colours, font and
  command next to ordinary tabs, and the title bar takes the colours of the
  tab in front. The settings window changes the tab it was opened from and
  the other tabs of its session. Tabs of any session can be dragged between
  windows and keep their settings there. `-load` still opens a window.
- The ▾ menu next to the tabs also lists the hosts in `~/.ssh/config` (and
  the files it includes). Each opens a new tab running `ssh HOST`, named
  after the host, with Default Settings. Only plain host names are listed,
  so no entry can become an option for ssh.
- `moriartty -import-putty [PATH]` turns PuTTY's saved SSH sessions into
  moriartty sessions: from `~/.putty/sessions`, or from a `.reg` file
  exported on Windows. Colours, window size, scrollback, cursor, title and
  terminal type come along. Existing sessions are never replaced; other
  protocols are skipped; forwarding, proxy, key file and logging settings
  are listed rather than carried over.

Tabs
- Tabs can be renamed: double-click one, press Ctrl+Shift+R (changeable as
  `rename-tab`), or use Rename Tab in the menu. An empty name goes back to
  naming the tab after its program.
- "Open in moriartty" from Dolphin or GNOME Files can open a new tab instead
  of a new window: turn on Open folders from the file manager in a new tab
  (Behaviour page) in Default Settings. The folder opens in the window used
  last, as a tab with Default Settings, handed over through a socket in your
  private runtime directory; with no moriartty running, a window opens as
  before. Off by default. The file manager entries now run `moriartty -tab`.

Shell integration
- Settings → Features → Set Up Shell Integration… adds the line that loads
  it to your bash, zsh or fish startup file, after showing you the file and
  the line.

Look
- New colour schemes: Catppuccin Mocha and Latte, Gruvbox Dark, Nord and
  Tokyo Night.

Packages and releases
- The `.deb` can be built for Ubuntu 24.04 and the distributions based on it
  (`./build-deb.sh docker.io/library/ubuntu:24.04`), and CI builds and tests
  on Ubuntu 24.04.
- A signed APT repository for Debian and Ubuntu (`./publish-apt-repo.sh`),
  so updates come with `apt upgrade`.
- A release stays a draft until `./sign-release.sh` has signed it, and its
  notes are its section of this file.
- `./update-aur.sh` builds and tests the package from the published archive,
  as AUR users will.
- The packages link to the project's page; `docs/try-it.sh` shows what a
  terminal lets programs and pastes do.

## 1.0.1 — 2026-11-21

Security
- `-e` commands start by their full path too, as saved sessions' commands do
  since 0.9.9. A relative or empty `$PATH` entry such as `.` could make the
  directory a terminal opens in (`-dir`) decide what runs.
- A log file that is a second hard link to another file (`~/.bashrc`, say) is
  refused, instead of being emptied or appended to.
- With control characters allowed in pastes, a one-line paste that still
  contains one (Ctrl+O runs the line in bash) asks first, like a multi-line
  one.

Fixes
- A Default Settings file that can't be read no longer replaces an earlier
  `….toml.bad` when it is moved aside; later ones become `….toml.bad.1` and
  so on.

Releases
- A manually started release build is checked on the tag it publishes, not
  on the branch it was started from.

## 1.0.0 — 2026-10-31

The first stable release.

- The licence is now GPL-3.0 (GPL-3.0-only). Earlier releases stay under MIT.
- The name is now written moriartty, in lower case. Nothing else changed since
  0.9.9. The desktop ID stays `io.github.moriartty.Moriartty`, so default
  terminal settings and icons keep working.

## 0.9.9 — 2026-10-31

Security
- Output is read at low priority, below drawing and input, so a program or
  remote host that never stops printing can't freeze the window.
- `-title`, `-geometry`, `-hold`, `-ls` and `-log` are for that window. Apply
  in its settings window used to save them to Default Settings, so one `-log`
  turned logging on for every later window. It now starts with no session
  highlighted, and saves only if you highlight one.
- Other programs on the session bus can no longer trigger menu actions such
  as Copy All or Paste, or make moriartty open another window.
- More invisible characters are caught in pastes, links and titles: Unicode
  tag characters, Hangul fillers, line and paragraph separators and others.
- Programs in a tab no longer inherit descriptors the launcher left open.
- A FIFO at a settings path can no longer hang moriartty at startup.
- A saved session's command starts by its full path, so a relative `$PATH`
  entry such as `.` can't change what runs.
- Shift+Middle-click and VTE's own paste keys (Shift+Insert with its shortcut
  changed, Ctrl+Shift+Insert) no longer go around the paste filter and its
  question.

Fixes
- A tab closes when its shell exits, even with a job still running in the
  background (`firefox &`, then `exit`).
- A saved session keeps its command while that program is missing. It used to
  be replaced by the fallback, and Apply then saved that for good.
- Keyboard shortcuts work on Greek, Cyrillic and other non-Latin layouts.
- Backspace erases a whole character in programs that leave line editing to
  the terminal (`cat`, `read`, password prompts), and follows the Backspace
  setting there too.
- `$PWD` is right for a program started in another directory, such as
  `-dir ~/src -e make` with a Makefile that uses `$(PWD)`.
- "Printable output" logs lose the stray text of sequences such as `ESC ( B`,
  which `tput sgr0` sends, and the UTF-8 form of C1 control characters.
- A program that ignores the hangup is also killed when closing its tab ends
  moriartty.
- Switching tabs while searching takes the highlight off the old tab; Restart
  Shell starts reading shell integration marks afresh; "Paste 1 line" instead
  of "1 lines"; one Event Log window per tab, which keeps updating.

Look
- Larger title bar icons (18 px, 16 px for a tab's ×), which also makes the bar
  about 3 px taller on themes where it was at its slimmest.
- About no longer ends with GTK's "See the The MIT License (MIT) for details".

Command line
- `-config` keeps `-e` and `-dir`: the terminal opened afterwards uses them.
- Options count wherever they stand: `-title x -load prod` keeps the title.
- `-help` and `-version` no longer touch the settings directory.

Releases
- A release is only published once every CI check has passed.
- `./check.sh` runs the CI checks locally.

## 0.9.8 — 2026-10-31

- **Detach and reattach tabs.** Drag a tab out of the title bar and it opens
  in a window of its own; drag it onto another window and it joins that one.
  The program keeps running and the scrollback, log file and Event Log stay
  with it. The menu's **Detach Tab** and Ctrl+Shift+D (with two or more tabs;
  changeable as `detach-tab`) do the same without dragging. A window closes
  when its last tab leaves.
- A tab only joins a window with the same settings (zoom, starting size and
  session name don't count), so a session's colours and command stay with
  it; dropped on any other window, it gets a new one. Windows started by
  running `moriartty` again are separate programs and can't exchange tabs.
- Reordering tabs by dragging now uses the same drag, with the tab following
  the pointer as an icon.

## 0.9.7 — 2026-10-25

(0.9.6 was never released; its changes are here.)

- **Open in moriartty** from the file manager: right-click a folder, or the
  empty space in one, in Dolphin (KDE) or GNOME Files. GNOME Files needs
  nautilus-python (`nautilus-python` on Fedora, `python3-nautilus` on
  Debian), which the packages suggest but don't require. The folder is
  passed to `-dir` as one argument, never through a shell.
- **Arch Linux:** an AUR package (`yay -S moriartty`) and a prebuilt
  `.pkg.tar.zst` on the Releases page, covered by the signed `SHA256SUMS`.
  `./build-arch.sh` builds it in an Arch container; `./update-aur.sh`
  prepares the AUR files after a release. It depends on `ttf-dejavu`, so
  the default "Monospace" font looks right on a minimal Arch install.

## 0.9.5 — 2026-10-24

The first regular (non pre-release) release.

Sessions
- A saved session can run a command instead of the shell (Session page:
  "Command to run instead"), e.g. `ssh admin@prod.example.com` or
  `toolbox enter dev`. It is started directly, never through a shell; a
  command that can't be found falls back to the shell with a notice. `-e`
  still wins over it.
- A ▾ next to the + button, Ctrl+Shift+S and the menu's Saved Sessions list
  the saved sessions; picking one opens it in a new window with all of its
  settings (colours included).
- Settings window: the "Save as Default Settings" tick is gone. Apply saves
  to the session highlighted on the Session page, which starts as the
  window's own session (or Default Settings). Clicking a session only
  highlights it; double-click loads it into the form, without applying or
  closing. The window is always titled "moriartty Configuration".

Shell integration
- Scripts for bash, zsh and fish (`/usr/share/moriartty/shell-integration/`,
  opt-in: source one from your shell's startup file) mark prompts and
  commands with OSC 133.
- Ctrl+Shift+Up / Ctrl+Shift+Down jump to the previous / next prompt.
  Without the script the keys go to the program as before.
- When a command that ran 10 s or more (Features page; 0 turns it off) ends
  in a background tab, the tab's name turns bold and the desktop shows a
  notice with the tab's number and the exit status, never the command or
  its output.
- Programs see `TERM_PROGRAM=moriartty` and `TERM_PROGRAM_VERSION`.

Keyboard
- Every shortcut can be changed or turned off on the Keyboard page (new
  `keys` settings table). Bad entries are reported in the Event Log and
  skipped; the other shortcuts keep working.

Releases
- Only `-rc` tags are published as pre-releases now.

## 0.9.0 — 2026-10-21 (release candidate)

Includes the 0.7 and 0.8 work, which was not released separately.

Lightweight and robust
- Idle tabs no longer wake up: a tab's name ("program: directory") is re-read
  shortly after output, Enter or a directory change reported by the shell
  (OSC 7), instead of every second. The directory itself always comes from
  the shell (`/proc`), never from OSC 7.
- The link pattern is compiled once and shared by all tabs.
- Fixed: Ctrl+click did not open links. Links now go straight to the
  desktop's default browser through GIO instead of GTK's launcher, which can
  use the portal (and the portal refuses non-dumpable processes); failures
  are shown and logged.
- Fixed: background opacity showed a darker colour instead of the desktop
  when the GTK theme paints backgrounds on stacks or boxes. moriartty's
  widgets between the window and the terminal are now kept clear.
- Fixed: a colour scheme picked in Settings was only kept after pressing
  Try. Picking it now applies it at once (live preview, Cancel undoes it);
  the Try button is gone.
- No settings borrow is held while VTE is reconfigured.
- Built with gtk-rs 0.22 (gtk4 0.11, vte4 0.10), nix 0.31 and toml 1; the
  duplicate toml 0.8 crates are gone. Building needs Rust 1.92; on Debian 13
  the `.deb` build takes it from trixie-backports.

Assurance
- Tests for settings and log files: symlinks, other users' files, permission
  repair, oversized files, FIFOs and devices, append and overwrite. They run
  in a private temporary directory; tests no longer read or write the real
  `~/.config` (before, they could move an unreadable Default Settings aside).
- `tests/evil_bytes.rs` feeds hostile output (OSC 52, title reports, DECRQSS,
  XTGETTCAP, answerback, paste markers) into VTE and checks that no answer
  carries attacker-chosen text and the clipboard never changes.
- CI: formatting check, wider clippy lints, a minimum-Rust-version job, the
  evil bytes test under a virtual display, Dependabot.
- Releases never replace files already published.
- Settings saved by a newer moriartty keep their format version.

Release candidate
- Man page and bash, zsh and fish completions in both packages.
- `docs/THREAT_MODEL.md`, `docs/SETTINGS_FORMAT.md` (format frozen at
  version 2), `CONTRIBUTING.md` and this changelog.
- New screenshots, with tabs and the new look.

## 0.6.0 — 2026-10-20

- New default colours, moriartty Dark and Light, following the desktop's light
  or dark style; dialogs and menus follow it too.
- The title bar takes the terminal's colours (not with high contrast).
- Tabs: underline on the current tab, close button on hover, drag to reorder,
  mouse-wheel scrolling when they don't fit.
- 6 px default gap between text and window edge; optional background opacity.
- One settings window per terminal window, with a live colour preview that
  Cancel undoes.
- Square app icons and a symbolic icon; screen readers see tabs as tabs.

## 0.5.0 — 2026-10-20

- Selected text goes to PRIMARY only; copying it to the clipboard too is an
  option, off by default.
- Ask before opening OSC 8 links and international domain names; refuse links
  with invisible or direction-changing characters or a backslash in the host.
- Paste preview also for single lines with hidden characters; Copy All asks
  before copying a large scrollback.
- A tab shows when its output is being logged.
- An unreadable Default Settings file is moved aside to `.toml.bad`.
- Settings files carry a format version; the Event Log is capped.
- A program that ignores the hangup is killed when its tab closes.

## 0.4.x — 2026-10-19

- Tabs with keyboard shortcuts, one slim title bar, tabs named after what
  runs in them.
- Bad saved shell, terminal type or log file no longer stop moriartty
  starting; safer paste confirmation; links with a user name are refused.

## 0.3.0 — 2026-10-18

- Usable as the desktop's default terminal (`-dir`, `-hold`); AppStream
  metadata; zoom remembered.

## 0.2.0 — 2026-10-18

- Find in scrollback, font zoom, Ctrl+click links, colour schemes.

## 0.1.0 — 2026-10-18

- First release.
