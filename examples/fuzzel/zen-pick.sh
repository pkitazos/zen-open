#!/bin/sh
# Pick a Zen profile with fuzzel and open it.
#
#   zen-pick.sh          pick a profile and open it
#   zen-pick.sh --url    pick a profile, then type or paste a URL to open in it
#
# Esc at either step does nothing.
#
# Requires: zen-open, fuzzel, jq.
#
# Launchers and compositors often don't read your shell's rc files, so
# ~/.cargo/bin may not be on their PATH. If so, set ZEN_OPEN to an absolute path.
#
# Example niri bindings (~/.config/niri/config.kdl):
#
#   binds {
#       Mod+Z       { spawn "/path/to/zen-pick.sh"; }
#       Mod+Shift+Z { spawn "/path/to/zen-pick.sh" "--url"; }
#   }

ZEN_OPEN="${ZEN_OPEN:-zen-open}"

choice=$("$ZEN_OPEN" list --json | jq -r '.[].name' |
    fuzzel --dmenu --only-match --minimal-lines --prompt "Zen> ") || exit 0

if [ "${1-}" = "--url" ]; then
    url=$(fuzzel --dmenu --prompt-only "url ($choice)> ") || exit 0
    "$ZEN_OPEN" -p "$choice" "$url"
else
    "$ZEN_OPEN" -p "$choice"
fi
