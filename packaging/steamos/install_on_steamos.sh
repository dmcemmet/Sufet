#!/bin/sh
# Installs Sufet on a Steam Deck, or any computer with SteamOS or Steam for Linux,
# and puts it in the Steam library. Run it in Desktop Mode. --help says more.
here=$(cd "$(dirname "$0")" && pwd)
[ -f "$here/steamos/install.py" ] || here=$here/..
if ! command -v python3 >/dev/null; then
    echo "Python 3 is needed. SteamOS has it; on other systems install python3." >&2
    exit 1
fi
# Started with a double click there is nowhere to read or to answer.
if [ ! -t 0 ] && [ -z "${SUFET_WINDOW:-}" ] && [ $# -eq 0 ] && command -v konsole >/dev/null; then
    SUFET_WINDOW=1 exec konsole --hold -e "$0"
fi
exec python3 "$here/steamos/install.py" "$@"
