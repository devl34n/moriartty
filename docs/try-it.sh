#!/usr/bin/env bash
# See what your terminal lets programs and pastes do to you. Run it in the
# terminal you use now, then in moriartty, and compare:
#
#   bash try-it.sh
#
# Nothing here is harmful, and you should still read it first. The only
# commands it ever gets your shell to run are `echo` lines with fixed text.
# It asks before each test. Tests 1 and 3 replace what is in your clipboard;
# test 2 sets the window title for a moment.
set -u

if [[ ! -t 0 || ! -t 1 ]]; then
    echo "Run this in a terminal: bash try-it.sh" >&2
    exit 1
fi

saved_tty=$(stty -g)
restore() {
    stty "$saved_tty" 2>/dev/null
}
trap restore EXIT
trap 'exit 130' INT

results=()
result() { # number, good|bad, text
    local mark="safe  "
    [[ $2 == bad ]] && mark="UNSAFE"
    echo "   -> $mark: $3"
    results+=("$1. $mark: $3")
}

ask() {
    local answer
    read -r -p "$1 [y/N] " answer
    [[ $answer == [yY]* ]]
}

# Throw away anything typed or pasted that a `read` didn't take.
drain() {
    while read -r -t 0.2 _; do :; done
}

clipboard_tool() {
    if [[ -n ${WAYLAND_DISPLAY-} ]] && command -v wl-copy >/dev/null; then
        echo "wl-copy"
    elif command -v xclip >/dev/null; then
        echo "xclip -selection clipboard"
    elif command -v xsel >/dev/null; then
        echo "xsel --clipboard --input"
    else
        return 1
    fi
}

echo "What can programs and pastes do in this terminal (TERM_PROGRAM=${TERM_PROGRAM:-unknown})?"

echo
echo "1. Can a program replace what you copied? (OSC 52 clipboard writes)"
echo "   Anything a program prints can ask for this: 'cat' of a downloaded file,"
echo "   a log, output over ssh. Your next paste is then its text, not yours."
if ask "   Try it? This replaces your clipboard with one line of text."; then
    marker="echo try-it-$$-clipboard"
    printf '\033]52;c;%s\007' "$(printf '%s' "$marker" | base64 | tr -d '\n')"
    echo "   This script just asked the terminal to put \"$marker\" in your clipboard."
    read -r -p "   Paste your clipboard here (Ctrl+Shift+V), then press Enter: " got
    drain
    if [[ $got == *"$marker"* ]]; then
        result 1 bad "a program replaced your clipboard"
    else
        result 1 good "the clipboard kept what you had copied"
    fi
fi

echo
echo "2. Can a program type into your shell? (title reports)"
echo "   Some terminals answer 'what is the window title?' by sending the title"
echo "   back as if you had typed it. A program that set the title first chooses"
echo "   what gets typed."
if ask "   Try it? This sets the window title for a moment."; then
    title="try-it-$$-title"
    printf '\033]2;%s\007' "$title"
    stty raw -echo min 0 time 10
    printf '\033[21t'
    reply=$(dd bs=1 count=200 2>/dev/null)
    restore
    printf '\033]2;%s\007' "${SHELL##*/}"
    if [[ $reply == *"$title"* ]]; then
        result 2 bad "the terminal typed text a program chose"
    else
        result 2 good "the terminal didn't answer"
    fi
fi

echo
echo "3. Can a paste run a command before you press Enter? (bracketed paste escape)"
echo "   Shells hold a paste until you press Enter. But text copied from a web page"
echo "   can contain the 'end of paste' code itself, followed by a new line: the"
echo "   rest then runs at once, unless the terminal takes that code out."
if clip=$(clipboard_tool); then
    if ask "   Try it? This replaces your clipboard; you paste it at a prompt afterwards."; then
        printf "echo 'step 1: this line looks harmless'\033[201~\necho 'step 2: THIS RAN BY ITSELF'\n" |
            $clip
        echo "   Your clipboard now holds two echo lines with the code hidden between them."
        echo "   When this script has ended, paste them at your shell prompt (Ctrl+Shift+V)."
        echo "   - Unsafe: 'THIS RAN BY ITSELF' appears without you pressing Enter."
        echo "   - Safe: both lines wait for Enter. moriartty also shows you the lines and"
        echo "     asks before pasting them."
        results+=("3. see for yourself: paste at a prompt after this script ends")
    fi
else
    echo "   Skipped: this test needs wl-copy (wl-clipboard), xclip or xsel."
fi

echo
echo "4. Does a link show where it really goes? (OSC 8 hyperlinks)"
echo "   A program can print a link whose text is one address and whose target is"
echo "   another. Hover over this one, or Ctrl+click it (it leads to example.com,"
echo "   a harmless test page):"
printf '   \033]8;;https://example.com/where-it-really-goes\033\\https://your-bank.example/login\033]8;;\033\\\n'
echo "   A careful terminal shows the real address, or asks before opening it."
echo "   moriartty doesn't make such links clickable unless you turn them on, and"
echo "   then always asks first."

echo
echo "Summary:"
if ((${#results[@]} == 0)); then
    echo "   (no tests run)"
else
    printf '   %s\n' "${results[@]}"
fi
