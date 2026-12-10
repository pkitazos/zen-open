#!/bin/sh
# Pick a Zen profile with fuzzel and open it.
#
#   zen-pick.sh              pick a profile and open it
#   zen-pick.sh --url        pick a profile, then type or paste a URL to open in it
#   zen-pick.sh --url URL    pick a profile, then open URL in it (used for clicked links)
#
# Esc at either step does nothing.
#
# Requires: zendo, fuzzel.
#
# Launchers and compositors often don't read your shell's rc files, so
# ~/.cargo/bin may not be on their PATH. If so, set ZENDO to an absolute path.
#
# Example niri bindings (~/.config/niri/config.kdl):
#
#   binds {
#       Mod+Z       { spawn "/path/to/zen-pick.sh"; }
#       Mod+Shift+Z { spawn "/path/to/zen-pick.sh" "--url"; }
#   }
#
# To pick a profile for links clicked in other apps, see adapters/xdg/zen-pick.desktop.

# In my case Zen is installed as a Flatpak so I can just set both,
# which lets zendo skip looking for it.
# Totally optional because zendo can find the install by itself, so these only skip that check.
# Uncomment both or neither: they must be set together.
# export ZEN_CMD="flatpak run app.zen_browser.zen"
# export ZEN_PROFILES_DIR="$HOME/.var/app/app.zen_browser.zen/.zen"

ZENDO="${ZENDO:-zendo}"

choice=$("$ZENDO" list |
    fuzzel --dmenu --only-match --minimal-lines --prompt "Zen> ") || exit 0

if [ "${1-}" = "--url" ]; then
    url=${2-}
    if [ -z "$url" ]; then
        url=$(fuzzel --dmenu --prompt-only "url ($choice)> ") || exit 0
    fi
    "$ZENDO" -p "$choice" "$url"
else
    "$ZENDO" -p "$choice"
fi
