# Security policy

moriartty is a terminal emulator, so bugs in paste handling, escape-sequence
handling, file permissions or process handling can be security bugs.

## Reporting a vulnerability

Please **do not open a public issue**. Report it privately instead: open the
repository's **Security** tab and click **Report a vulnerability** (GitHub
private vulnerability reporting).

Please include the moriartty version, your distribution, and steps to
reproduce. A proof of concept, such as text to paste or bytes to `cat`, helps
a lot.

## In scope

* Pasted text reaching the shell with control or escape sequences, or
  breaking out of bracketed-paste mode.
* Output from a program causing anything beyond what is displayed on screen:
  clipboard writes, title reports, answerback, file access.
* Settings or log files being created with broken permissions, through
  symlinks, or in places owned by other users.
* Crashes or memory-safety issues, including anything in `src/sys.rs`, the
  only module with `unsafe` code.

* Hosts read from `~/.ssh/config`, or sessions imported from PuTTY, turning
  into options for `ssh` or anything other than a plain destination.
* The folder hand-over socket (`$XDG_RUNTIME_DIR/moriartty/tabs.sock`)
  doing anything but opening a shell tab in a folder, or being reachable
  by another user.

## Supported versions

Only the latest release gets security fixes. moriartty never checks for
updates itself, so install it from a repository that brings them: Fedora
COPR, the AUR, or the APT repository (see the README). If you install a
package by hand, watch the repository's releases on GitHub.

## Release signing key

Every release's `SHA256SUMS` is signed (`SHA256SUMS.asc`), and so is the
APT repository. The key's fingerprint:

```
DA8A DAA9 F8C1 EEA1 3C31  C3DC 02F5 0009 0563 E778
```

ed25519, created 2026-10-19, expires 2028-10-18. The same key signs each
release's `SHA256SUMS` and the APT repository; the public key is
`signing-key.asc` on each release and `moriartty.asc` in the APT
repository.
