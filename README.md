# moriartty

A Linux terminal for people who live in SSH sessions and paste commands from
the web: PuTTY-style saved sessions (red for production), and pastes that
can't hide what they run. Nothing leaves your machine.

![moriartty terminal window](docs/screenshots/terminal.png)

## Install

**Fedora** (updates come with `dnf upgrade`):

```sh
sudo dnf copr enable devl34n/Moriartty
sudo dnf install moriartty
```

**Fedora Silverblue, Kinoite, Bazzite, Aurora, Bluefin** (no `dnf copr` there):

```sh
release=$(rpm -E %fedora)
sudo curl -fsSLo /etc/yum.repos.d/moriartty.repo \
  "https://copr.fedorainfracloud.org/coprs/devl34n/Moriartty/repo/fedora-$release/devl34n-Moriartty-fedora-$release.repo"
rpm-ostree install moriartty    # then restart
```

**Arch Linux** (AUR):

```sh
yay -S moriartty    # or paru, or any AUR helper
```

**Debian 13+ and Ubuntu 26.04+** (updates come with `apt upgrade`):

```sh
sudo install -d -m 0755 /etc/apt/keyrings
sudo curl -fsSLo /etc/apt/keyrings/moriartty.asc https://devl34n.github.io/moriartty/apt/moriartty.asc
gpg --show-keys /etc/apt/keyrings/moriartty.asc    # compare with the fingerprint below
echo "deb [arch=amd64 signed-by=/etc/apt/keyrings/moriartty.asc] https://devl34n.github.io/moriartty/apt stable main" |
  sudo tee /etc/apt/sources.list.d/moriartty.list
sudo apt update && sudo apt install moriartty
```

**Ubuntu 24.04, Linux Mint 22, Pop!_OS, Zorin OS, elementary OS:** build the
package for 24.04 with podman, as described in
[Build packages](#build-packages-from-any-linux-distribution):
`./build-deb.sh docker.io/library/ubuntu:24.04`.

Packages for all of these are also on the
[Releases page](https://github.com/devl34n/moriartty/releases); see
[Check a download](#check-a-download). If you install one by hand, watch the
repository's releases (**Watch → Custom → Releases** on GitHub): moriartty
never checks for updates itself, and only the latest release gets security
fixes.

## Why moriartty

* **Pastes can't hide what they run.** Escape codes are stripped, and so is
  the "end of paste" code that would let a paste run before you press
  Enter. A paste with several lines, or with invisible or direction-changing
  characters, is shown to you first, with those characters spelled out.
* **PuTTY's saved sessions, on Linux.** A session can run
  `ssh admin@prod.example.com` or `toolbox enter dev` with its own colours
  and title: red for production, if you like. The hosts in your
  `~/.ssh/config` are listed next to your sessions, and
  `moriartty -import-putty` brings over your PuTTY sessions, colours
  included.
* **Programs only get to draw.** They can't write to your clipboard, read
  the window title back into your shell, or "type" answers for you. Links
  never open by themselves, and addresses that could fool you ask first and
  show where they really go.
* **Nothing leaves your machine.** No network access, no telemetry, no
  update checks. Other programs can't dump or trace moriartty to read your
  scrollback. Releases are signed, and there is a written
  [threat model](docs/THREAT_MODEL.md).

![A paste with a hidden second line, shown and spelled out before anything runs](docs/screenshots/paste-warning.png)

Also: tabs you can rename, colour and drag between windows, find in scrollback,
zoom, shell integration (jump between prompts, hear when a long command
ends), shortcuts you can change, Catppuccin, Gruvbox, Nord, Tokyo Night,
Dracula and more, light and dark themes that follow your desktop. A tab with
no new output does no work at all.

## Try it

Run [docs/try-it.sh](docs/try-it.sh) in the terminal you use now, then in
moriartty, and compare. It checks four ways a program's output or a paste
can turn against you. It is short and harmless; read it before you run it.

```sh
bash docs/try-it.sh
```

## Not for you if…

* **you want split panes.** moriartty has tabs and windows; run tmux or
  zellij inside it.
* **you want font ligatures.** VTE, the GTK terminal engine moriartty uses,
  doesn't draw them.
* **you want a Flatpak.** A sandboxed terminal has to run your shell outside
  the sandbox (`flatpak-spawn --host`), which makes the sandbox misleading.
  Native packages only.
* **you want a built-in SSH client.** Sessions run your own `ssh`, with your
  keys, agent and `~/.ssh/config`. There is no SSH code in moriartty to
  trust.
* **you're on Windows or macOS.** moriartty is for Linux; on Windows, PuTTY
  is right there.

## Features

* Launching opens a terminal running your shell straight away.
* **Tabs**, in a single slim title bar. Click the **+** right after the
  tabs for a new one (or Ctrl+Shift+T); middle-click a tab to close it. Tabs
  are named like kitty's: the title the program sets, otherwise "program:
  directory" (`bash: ~/src`, `vim: ~/src`). A bell in a background tab makes
  its name bold.
* **Rename a tab** by double-clicking it, with Ctrl+Shift+R or from the
  menu. An empty name goes back to naming it after its program.
* **Colour a tab** to tell it apart at a glance: double-click it (or press
  Ctrl+Shift+R) and pick red, orange, yellow, green, blue or purple under
  its name. The colour stays with the tab while it is open, also in another
  window, and is never saved; for a colour every time, give a saved session
  its own colours.
* **Saved sessions**: the **▾** next to **+** lists them, and picking one
  opens it in a new tab, with its own colours and command (see
  [Saved sessions](#saved-sessions)). The same menu lists the hosts in your
  `~/.ssh/config`.
* **Select to copy, right-click to paste** (PuTTY's "Compromise" mouse
  mode). Selections go to the PRIMARY selection only, so clipboard managers
  don't see them. Ctrl+Shift+C copies to the clipboard, and Settings →
  Selection can send every selection there too.
* The title bar has the tabs, a **⚙ Settings** button and a **☰ menu**; the
  two buttons can be hidden for a minimal look. The same menu opens with
  **Ctrl+Right-click**: Copy, Paste, Copy All, Find, Zoom, New Tab, Rename
  Tab, New Window, Saved Sessions, Close Tab, Detach Tab, Restart Shell,
  Settings, Event Log, Clear Scrollback, Reset Terminal, Full Screen, About.
* **Find in scrollback** (Ctrl+Shift+F) and **font zoom** (Ctrl+= / Ctrl+- /
  Ctrl+0). New windows inherit the zoom level, and it can be saved as the
  default.
* **Jump between prompts** and get a **notice when a long command ends** in
  a background tab, with [shell integration](#shell-integration).
* **Works as your desktop's default terminal**, for "Open in Terminal" and
  apps that need a terminal (see below).
* **Open in moriartty** from the right-click menu of a folder in Dolphin or
  GNOME Files, in a new window or, if you like, a new tab (see
  [below](#open-in-moriartty-from-your-file-manager)).
* **Ctrl+click opens web links** in your default browser. Only
  `http`/`https` links are opened, and the full address is shown in a
  tooltip first. If a link can't be opened, moriartty says why.
* **Follows your desktop's light or dark style** with the moriartty Dark
  and Light colours, and the title bar takes the terminal's colours.
  Other schemes: Catppuccin Mocha and Latte, Gruvbox Dark, Nord, Tokyo
  Night, Dracula, Solarized dark/light, Tango dark/light, PuTTY classic.
  Picking a scheme, or any single colour, shows in the terminal at once;
  Cancel undoes it. Optional background transparency (Appearance →
  Background opacity).
* **Drag tabs** to reorder them; the mouse wheel scrolls through them when
  they don't all fit.
* **Detach and reattach tabs:** drag a tab out of the title bar (onto its own
  terminal or off the window) and it gets a window of its own; drag it onto
  another window and it joins that one. Its program and scrollback carry on.
  **Detach Tab** in the menu and Ctrl+Shift+D work without dragging. A tab
  keeps its own settings wherever it goes, so a production session's red
  background stays red, and the title bar takes the colours of the tab in
  front. Windows from another `moriartty` command are separate programs and
  can't exchange tabs; those from New Window can.
* **Keyboard shortcuts you can change** (Terminal → Keyboard).
* The settings follow PuTTY's tree: Session (shell, command, saved
  sessions, close on exit) · Logging · Terminal (Keyboard, Bell, Features) ·
  Window (Appearance, Behaviour, Selection, Colours).
* "Default Settings" applies to every new window. The settings window
  changes the tab it was opened from (and the other tabs of its session),
  and **Apply** also saves the settings to the session highlighted on the
  Session page: the tab's own session to begin with, or Default Settings.
  Clicking a session only highlights it; double-click loads it.

## Saved sessions

![moriartty settings window](docs/screenshots/settings.png)

A saved session is a set of settings with a name: font, colours, logging,
and optionally a **command to run instead of the shell**.

1. Open Settings (Ctrl+Shift+P). On the Session page, type a command such as
   `ssh admin@prod.example.com` in **Command to run instead**, and change
   anything else you like (a red background for production, say).
2. Type a name in **Saved Sessions** and click **Save**.
3. Open it any time from the **▾** next to the **+** button, with
   **Ctrl+Shift+S**, from the menu's **Saved Sessions**, or with
   `moriartty -load "prod"`.

A session opens in a new tab of the window, with all of its settings: its
colours, font and command. While it is in front, the title bar takes its
colours too, so a red production tab is hard to miss among ordinary ones.
New tabs and windows opened from that tab run the same command, and
Ctrl+Shift+D moves it to a window of its own; `moriartty -load` opens it in
a new window. Each tab keeps its own settings: the settings window changes
the tab it was opened from and the other tabs of the same session.

The command is started directly, never through a shell: quotes group
words, but `$variables`, pipes and `;` are not interpreted. Run
`sh -c '...'` if you need them. If the program can't be found, the shell
starts instead and the tab says why.

**Hosts from `~/.ssh/config`** are listed in the same menu, under the saved
sessions: each opens a new tab running `ssh HOST`, named after the host,
with your Default Settings. Only plain host names are listed (no `*` or
`?` patterns), from your config and the files it includes. The file is only
read.

**Coming from PuTTY?** One command turns its saved SSH sessions into
moriartty sessions:

```sh
moriartty -import-putty                 # from ~/.putty/sessions (PuTTY on Linux)
moriartty -import-putty putty.reg       # exported from PuTTY on Windows
```

On Windows, export the sessions with
`reg export HKCU\Software\SimonTatham\PuTTY\Sessions putty.reg` and copy
the file over. Each session gets PuTTY's host, port, user name, colours,
window size, scrollback and cursor, and runs `ssh`. Existing moriartty
sessions are never replaced. Telnet and serial sessions are skipped, and
forwarding, proxy, key file and logging settings are listed for you to set
up in `~/.ssh/config` rather than carried over.

## Shell integration

On the **Features** page of the settings, **Set Up Shell Integration…** adds
the line that loads it to your shell's startup file, after showing you the
file and the line. Or add it yourself; the scripts mark each prompt and
command with invisible OSC 133 escape sequences, and only do so inside
moriartty:

```sh
# ~/.bashrc (at the end)
[ -r /usr/share/moriartty/shell-integration/moriartty.bash ] && . /usr/share/moriartty/shell-integration/moriartty.bash

# ~/.zshrc (at the end)
[[ -r /usr/share/moriartty/shell-integration/moriartty.zsh ]] && . /usr/share/moriartty/shell-integration/moriartty.zsh

# ~/.config/fish/config.fish
test -r /usr/share/moriartty/shell-integration/moriartty.fish; and source /usr/share/moriartty/shell-integration/moriartty.fish
```

Then:

* **Ctrl+Shift+Up / Ctrl+Shift+Down** scroll to the previous / next prompt.
  Prompts are forgotten when the window's width changes, because the lines
  are rewrapped.
* When a command that ran **10 seconds or more** ends in a tab you aren't
  looking at, the tab's name turns bold and the desktop shows a notice such
  as "A command in tab 2 failed with status 1 after 4 min 3 s". The notice
  never contains the command, its output or the tab's title. Change the time,
  or turn it off with 0, on the Features page.

Without the scripts nothing changes: those keys go to the program as before.

## Command line

```
moriartty                     # terminal with your shell
moriartty -config             # settings window first
moriartty -load "big font"    # use a saved session (and run its command)
moriartty -geometry 120x40 -title build -e make -j8
moriartty -dir ~/src -e make  # start in a directory
moriartty -hold -e ./test.sh  # keep the window open after the program exits
moriartty -ls                 # login shell
moriartty -log ~/term.log     # log all output
moriartty -import-putty       # copy PuTTY's saved sessions, then exit
```

`-e` wins over a saved session's command. `man moriartty` has the details;
bash, zsh and fish complete the options and saved session names.

`-title`, `-geometry`, `-hold`, `-ls` and `-log` are for that window and any
New Window from it. Its settings window starts with no session highlighted, so
Apply saves them nowhere unless you highlight a session.

## Check a download

Each release has a `SHA256SUMS` file signed by the author
(`SHA256SUMS.asc`) and the public key (`signing-key.asc`). The key's
fingerprint is:

```
DA8A DAA9 F8C1 EEA1 3C31  C3DC 02F5 0009 0563 E778
```

(ed25519, created 2026-10-19, expires 2028-10-18.)

It is also in [SECURITY.md](SECURITY.md) and on the author's GitHub
profile. Download the package, both checksum files and `signing-key.asc`,
then:

```sh
gpg --import signing-key.asc                # once; compare its fingerprint with the one above
gpg --verify SHA256SUMS.asc SHA256SUMS
sha256sum -c SHA256SUMS --ignore-missing
sudo dnf install ./moriartty-*.rpm          # Fedora
sudo apt install ./moriartty_*.deb          # Debian 13+ / Ubuntu 26.04+
sudo pacman -U ./moriartty-*.pkg.tar.zst    # Arch Linux
```

## Build packages (from any Linux distribution)

The packages are built inside containers of their target distribution, so
the only thing you need is **podman** (or docker). Rust, GTK and the
packaging tools are installed inside the container, not on your machine.

```sh
./build-rpm.sh     # Fedora container    -> dist/rpm/moriartty-<version>-1.fc*.x86_64.rpm
./build-deb.sh     # Debian 13 container -> dist/deb/moriartty_<version>-1_amd64.deb
./build-arch.sh    # Arch container      -> dist/arch/moriartty-<version>-1-x86_64.pkg.tar.zst
```

You can pass a different image to target another release:

```sh
./build-rpm.sh registry.fedoraproject.org/fedora:42
./build-deb.sh docker.io/library/ubuntu:24.04    # Ubuntu 24.04, Mint 22, Pop!_OS, ...
./build-deb.sh docker.io/library/ubuntu:26.04
```

Targets need GTK ≥ 4.12 and VTE (GTK 4) ≥ 0.76; building needs Rust ≥ 1.92
(for the gtk-rs 0.22 bindings). Current Fedora has all of them. On Debian 13
`build-deb.sh` takes the compiler from trixie-backports, because Debian 13's
own Rust (1.85) is too old; on Ubuntu 24.04 it installs Rust 1.92 with
rustup, for the build only. Either way the package only needs the target's
own libraries.

For development with a local toolchain: `cargo run`, `cargo test`.

## Documentation

* [CHANGELOG.md](CHANGELOG.md): what changed in each release
* [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md): what moriartty protects
  against, and what it doesn't
* [docs/SETTINGS_FORMAT.md](docs/SETTINGS_FORMAT.md): the saved settings
  files, and the compatibility promise
* [CONTRIBUTING.md](CONTRIBUTING.md): how to build, test and contribute

## Make moriartty the default terminal

**Newer GNOME, KDE and others (`xdg-terminal-exec`):** put moriartty's
desktop ID first in `~/.config/xdg-terminals.list`:

```sh
echo io.github.moriartty.Moriartty.desktop > ~/.config/xdg-terminals.list
```

**Debian / Ubuntu (`x-terminal-emulator`):** the `.deb` registers moriartty
as an alternative. To select it:

```sh
sudo update-alternatives --config x-terminal-emulator
```

## Open in moriartty from your file manager

Right-click a folder, or the empty space inside one, and pick **Open in
moriartty**: a terminal opens in that folder.

* **Dolphin (KDE):** works as soon as the package is installed.
* **GNOME Files (Nautilus):** needs nautilus-python, then a restart of
  Files:

  ```sh
  sudo dnf install nautilus-python      # Fedora
  sudo apt install python3-nautilus     # Debian / Ubuntu
  nautilus -q
  ```

* **Other file managers:** make moriartty the
  [default terminal](#make-moriartty-the-default-terminal); their own "Open
  in Terminal" then uses it.

The folder is handed to `moriartty -dir` as one argument, never through a
shell, so a folder's name can't run anything.

**A new tab instead of a new window:** turn on **Open folders from the file
manager in a new tab** (Settings → Window → Behaviour) and save it to
Default Settings. The folder then opens in a new tab of the moriartty window
you used last, with Default Settings (never a saved session's colours or
command). If moriartty isn't running, a new window opens as before. The
folder reaches the running moriartty through a socket in your private
runtime directory, and nothing but the folder is passed.

## Shortcuts

These are the defaults. Change or turn off any of them in Settings →
Terminal → Keyboard: several keys are separated by commas, and `none`
turns a shortcut off.

| Shortcut | Action |
|---|---|
| Ctrl+Shift+C, Ctrl+Insert | Copy |
| Ctrl+Shift+V, Shift+Insert | Paste |
| Ctrl+Shift+F | Find in scrollback. Enter goes to older matches, Ctrl+G to newer ones, Escape closes. |
| Ctrl+= / Ctrl+- / Ctrl+0 | Zoom in / out / back to normal |
| Ctrl+Shift+Up / Ctrl+Shift+Down | Previous / next prompt (with shell integration) |
| Ctrl+click | Open the web link under the pointer |
| Ctrl+Shift+T | New tab in the same directory |
| Ctrl+Shift+W | Close tab (asks first if a program is running) |
| Ctrl+Shift+R | Rename or colour the tab (or double-click it) |
| Ctrl+PgUp / Ctrl+PgDn, Ctrl+Shift+Tab / Ctrl+Tab | Previous / next tab (with two or more tabs) |
| Ctrl+Shift+PgUp / Ctrl+Shift+PgDn | Move tab left / right |
| Ctrl+Shift+D | Detach the tab into a new window (with two or more tabs) |
| Alt+1 … Alt+9 | Go to tab 1–9 (with two or more tabs) |
| Ctrl+Shift+N | New window in the same directory |
| Ctrl+Shift+S | Saved sessions menu |
| Ctrl+Shift+P | Settings |
| Alt+Enter | Full screen, if enabled on the Behaviour page |

## Security design

* **Paste:** escape and other control characters are stripped. The
  bracketed-paste terminator is always removed, so pasted text can't escape
  bracketed-paste mode. Pastes with several lines, or with invisible or
  direction-changing characters, ask for confirmation (Cancel is the
  default button); the preview spells those characters out and says how
  much is not shown. A paste is dropped if the shell was restarted in the
  meantime. Middle-click and Shift+Middle-click (PRIMARY selection) pastes go
  through the same filter, and VTE's own paste keys are blocked, so nothing
  goes around it.
* **What programs can do to the terminal:** no answerback, no title
  reporting, and no clipboard writes (OSC 52). Window titles set by programs
  have control characters stripped and their length capped. OSC 8 hyperlinks
  are off by default. Shell integration marks are only read, never
  answered, and the notices they trigger show nothing from the output.
* **Links:** only `http://` and `https://` URLs can be opened, never `file:`
  or custom schemes, and never links with a user name before the host
  (`https://bank.example@evil.example/`), invisible or direction-changing
  characters, or a backslash in the host. Opening one always takes a
  Ctrl+click, and the tooltip shows the full address first. OSC 8 links,
  whose text the program chooses, and international host names, which can
  imitate other sites letter for letter, ask before opening and show the
  real address (the `xn--` host for international names).
* **Clipboard and logs:** selections stay out of the clipboard unless you
  turn that on, and Copy All asks before copying a large scrollback. A red
  dot on a tab shows that its output is being logged; hover it for the
  file.
* **Files:** the config directory is 0700 and session files are 0600, written
  atomically through an unpredictable temporary name. Symlinks and files
  owned by other users are refused. A Default Settings file that can't be
  read is moved aside to `Default Settings.toml.bad` and the window says
  so, instead of it being overwritten. Log files must have an absolute path,
  are 0600, are opened with `O_NOFOLLOW` and without blocking on FIFOs, and
  are only emptied after those checks pass.
* **Bad settings never lock you out:** if a saved shell, command, terminal
  type or log file becomes invalid, the terminal falls back to a safe value
  and says so, instead of refusing to start. A shortcut that can't be read
  is skipped and reported in the Event Log.
* **Running programs:** the shell, a session's command and `-e` commands
  are started directly, never through an extra `sh -c`. A custom shell must
  be an absolute path to an executable. The pty is created close-on-exec
  from the start, and launcher variables such as `XDG_ACTIVATION_TOKEN` are
  not passed on. A program that ignores the hangup when its tab closes is
  killed two seconds later.
* **Imported and listed hosts:** only plain host names are taken from
  `~/.ssh/config` and from PuTTY's sessions, so none can turn into an option
  for `ssh`. Importing never replaces a session, and nothing that widens
  access (agent or X11 forwarding, port forwardings, proxies) is carried
  over.
* **Process:** moriartty is non-dumpable (`PR_SET_DUMPABLE=0`), so there are
  no core dumps of your scrollback and other programs running as you can't
  ptrace it. Menu actions aren't offered on the session bus, so those programs
  can't trigger Copy All or Paste either. All `unsafe` code is in `src/sys.rs`.
  Release builds keep overflow checks on and abort on panic.

## Differences from PuTTY

moriartty keeps what PuTTY users rely on: the settings tree, saved sessions,
pterm's command-line options and the mouse model. On purpose, it also:

* has **tabs**, named after the program and directory they run in, or
  whatever you rename them to, and coloured if you like;
* lets a saved session **run a command** (your `ssh` sessions, without an
  SSH client built in), opened from a drop-down next to the tabs, which also
  lists your `~/.ssh/config` hosts;
* can **import PuTTY's saved sessions** (`-import-putty`);
* adds **find in scrollback**, **font zoom**, **Ctrl+click web links**,
  **shell integration** and **changeable shortcuts**;
* has no answerback string and never answers window-title queries (see
  [Security design](#security-design));
* can be the desktop's **default terminal**.

Not available:

* **Not exposed by VTE:** function-key and Home/End sequence variants,
  initial keypad and cursor-key modes, disabling mouse reporting or the
  alternate screen, and font quality.
* **Character sets:** the terminal is UTF-8 only.
* **Shift+click:** Shift+Right-click goes to the terminal application, for
  mouse-aware programs like vim or htop. Shift+Middle-click pastes, like
  Middle-click.

## Licence

Copyright (C) 2026 moriartty contributors. moriartty is free software under
the GNU General Public License, version 3 only; see [LICENSE](LICENSE).
