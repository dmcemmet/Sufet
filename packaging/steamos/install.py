#!/usr/bin/env python3
"""Installs Sufet on SteamOS and puts it in the Steam library, among the non-Steam games.

Nothing but Python itself is needed, and no password: everything stays in the home folder.
Run install_on_steamos.sh beside the game, or this file with --help.

Steam keeps its non-Steam games in userdata/<account>/config/shortcuts.vdf. It reads the
file when it starts and writes it when it closes, so it has to be closed for a moment.
A file that is not understood to the last byte is left alone, and the old one is kept.
"""
import argparse
import os
import re
import shutil
import struct
import subprocess
import sys
import time
import zlib
from pathlib import Path

NAME = "Sufet"
HERE = Path(__file__).resolve().parent
# What Steam calls each picture, after the number of the game.
ART = {"cover.jpg": "p.jpg", "wide.jpg": ".jpg", "hero.jpg": "_hero.jpg", "logo.png": "_logo.png"}
TABLE, TEXT, NUMBER, END = 0, 1, 2, 8


class Trouble(Exception):
    """Something the player should read."""


# The file of shortcuts: tables of tables, texts and numbers. A table is a list of
# [type, name, value], so that the order and any name used twice are kept.


def parse(data):
    at = 0

    def text():
        nonlocal at
        end = data.index(b"\0", at)
        out, at = data[at:end], end + 1
        return out

    def table():
        nonlocal at
        rows = []
        while True:
            kind = data[at]
            at += 1
            if kind == END:
                return rows
            name = text()
            if kind == TABLE:
                value = table()
            elif kind == TEXT:
                value = text()
            elif kind == NUMBER:
                (value,) = struct.unpack_from("<I", data, at)
                at += 4
            else:
                raise ValueError(f"type {kind}")
            rows.append([kind, name, value])

    try:
        rows = table()
    except (ValueError, IndexError, struct.error, RecursionError) as e:
        raise Trouble(f"Steam's list of games could not be read ({e}). It was left as it is.") from e
    if write(rows) != data:
        raise Trouble("Steam's list of games holds something unknown. It was left as it is.")
    return rows


def write(rows):
    out = b""
    for kind, name, value in rows:
        out += bytes([kind]) + name + b"\0"
        if kind == TABLE:
            out += write(value)
        elif kind == TEXT:
            out += value + b"\0"
        else:
            out += struct.pack("<I", value)
    return out + bytes([END])


def get(rows, name):
    """Steam itself is not strict about capitals."""
    return next((r for r in rows if r[1].lower() == name.lower().encode()), None)


def put(rows, kind, name, value):
    row = get(rows, name)
    if row:
        row[0], row[2] = kind, value
    else:
        rows.append([kind, name.encode(), value])


def shortcuts(rows):
    row = get(rows, "shortcuts")
    if row is None:
        row = [TABLE, b"shortcuts", []]
        rows.append(row)
    return row[2]


def is_ours(entry):
    name, exe = get(entry, "AppName"), get(entry, "Exe")
    return bool(name and exe) and name[2] == NAME.encode() and exe[2].strip(b'"').endswith(b"/sufet")


def add(rows, folder):
    """Add the game, or renew its entry. Returns the number that Steam knows it by."""
    games = shortcuts(rows)
    exe = f'"{folder / "sufet"}"'
    row = next((g for g in games if is_ours(g[2])), None)
    if row is None:
        used = {int(g[1]) for g in games if g[1].isdigit()}
        row = [TABLE, str(max(used, default=-1) + 1).encode(), []]
        games.append(row)
        number = zlib.crc32((exe + NAME).encode()) | 0x80000000
        fresh = [
            (NUMBER, "appid", number),
            (TEXT, "AppName", NAME),
            (TEXT, "Exe", ""),
            (TEXT, "StartDir", ""),
            (TEXT, "icon", ""),
            (TEXT, "ShortcutPath", ""),
            (TEXT, "LaunchOptions", ""),
            (NUMBER, "IsHidden", 0),
            (NUMBER, "AllowDesktopConfig", 1),
            (NUMBER, "AllowOverlay", 1),
            (NUMBER, "OpenVR", 0),
            (NUMBER, "Devkit", 0),
            (TEXT, "DevkitGameID", ""),
            (NUMBER, "DevkitOverrideAppID", 0),
            (NUMBER, "LastPlayTime", 0),
            (TEXT, "FlatpakAppID", ""),
        ]
        for kind, name, value in fresh:
            put(row[2], kind, name, value.encode() if kind == TEXT else value)
        put(row[2], TABLE, "tags", [])
    # The player's own launch options, tags and hours are not touched.
    put(row[2], TEXT, "Exe", exe.encode())
    put(row[2], TEXT, "StartDir", f'"{folder}"'.encode())
    put(row[2], TEXT, "icon", str(folder / "sufet.png").encode())
    number = get(row[2], "appid")
    if number is None or number[2] == 0:
        put(row[2], NUMBER, "appid", zlib.crc32((exe + NAME).encode()) | 0x80000000)
    return get(row[2], "appid")[2]


def drop(rows):
    """Take the game out of the list. Returns the numbers it had."""
    games = shortcuts(rows)
    gone = [g for g in games if is_ours(g[2])]
    games[:] = [g for g in games if not is_ours(g[2])]
    for i, g in enumerate(games):
        g[1] = str(i).encode()
    return [get(g[2], "appid")[2] for g in gone if get(g[2], "appid")]


# Steam


def find_steam(home):
    """Steam's folder, and the command that starts it."""
    flat = home / ".var/app/com.valvesoftware.Steam"
    for folder, command in [
        (home / ".local/share/Steam", ["steam"]),
        (home / ".steam/steam", ["steam"]),
        (flat / ".local/share/Steam", ["flatpak", "run", "com.valvesoftware.Steam"]),
        (flat / "data/Steam", ["flatpak", "run", "com.valvesoftware.Steam"]),
    ]:
        if (folder / "userdata").is_dir():
            return folder, command
    raise Trouble("No Steam was found that somebody has signed in to. Start Steam once, then try again.")


def account(steam):
    """The folder of whoever used Steam last."""
    all_ = [p for p in (steam / "userdata").iterdir() if p.name.isdigit() and p.name != "0" and p.is_dir()]
    if not all_:
        raise Trouble("Nobody has signed in to Steam yet. Do so once, then try again.")
    try:
        text = (steam / "config/loginusers.vdf").read_text(errors="replace")
    except OSError:
        text = ""
    for number, block in re.findall(r'"(\d{17})"\s*\{([^}]*)\}', text):
        if re.search(r'"MostRecent"\s*"1"', block, re.I):
            # A long number is a fixed one plus the short one that names the folder.
            short = str(int(number) - 76561197960265728)
            for p in all_:
                if p.name == short:
                    return p
    return max(all_, key=lambda p: (p / "config").stat().st_mtime if (p / "config").is_dir() else 0)


def steam_runs():
    for p in Path("/proc").glob("[0-9]*/comm"):
        try:
            if p.read_text().strip() == "steam" and p.stat().st_uid == os.getuid():
                return True
        except OSError:
            pass  # It ended while we looked.
    return False


def close_steam(command, sure, wait=60):
    """Returns whether it was open."""
    if not steam_runs():
        return False
    if os.environ.get("XDG_CURRENT_DESKTOP", "").lower() == "gamescope":
        raise Trouble("Switch to Desktop Mode first: in Gaming Mode Steam cannot be closed.")
    if not sure:
        print("Steam has to close for a moment, together with any game that is running.")
        try:
            answer = input("Close it now? [y/N] ")
        except EOFError:
            answer = ""
        if answer.strip().lower() not in ("y", "yes", "t", "tak"):
            raise Trouble("Nothing was changed.")
    print("Closing Steam ...")
    subprocess.run(command + ["-shutdown"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
    end = time.monotonic() + wait
    while steam_runs():
        if time.monotonic() > end:
            raise Trouble("Steam is still open. Close it yourself, then try again.")
        time.sleep(0.5)
    return True


def open_steam(command):
    print("Opening Steam again ...")
    quiet = subprocess.DEVNULL
    subprocess.Popen(command, stdin=quiet, stdout=quiet, stderr=quiet, start_new_session=True)


# Files


def save(path, data):
    """All of it or nothing, and the old one is kept beside it."""
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        shutil.copy2(path, path.with_name(path.name + ".before_sufet"))
    fresh = path.with_name(path.name + ".new")
    fresh.write_bytes(data)
    os.replace(fresh, path)


def find(name, *folders):
    for f in folders:
        if (f / name).is_file():
            return f / name
    raise Trouble(f"{name} is missing. Unpack the whole download, and run this from there.")


def copy(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.exists() and source.samefile(target):
        return
    # A program that is running cannot be written over, but it can be replaced.
    fresh = target.with_name(target.name + ".new")
    shutil.copy2(source, fresh)
    os.replace(fresh, target)


def desktop_entry(folder):
    return (
        "[Desktop Entry]\nType=Application\nName=Sufet\nComment=Build the cities of the Phoenicians\n"
        "Comment[pl]=Buduj miasta Fenicjan\n"
        f'Exec="{folder / "sufet"}"\nIcon={folder / "sufet.png"}\n'
        "Terminal=false\nCategories=Game;StrategyGame;Simulation;\nStartupWMClass=sufet\n"
    )


def list_of(home):
    steam, command = find_steam(home)
    config = account(steam) / "config"
    return config / "shortcuts.vdf", config / "grid", command


def read(path):
    return parse(path.read_bytes()) if path.exists() and path.stat().st_size else []


def install(home, folder, program, sure, reopen):
    root = HERE.parent
    program = program or find("sufet", root, root.parent / "target/release")
    icon = find("sufet.png" if (root / "sufet.png").is_file() else "512.png", root, root.parent / "assets/icon")
    art = {to: find(name, HERE / "art", root.parent / "assets/steam") for name, to in ART.items()}
    path, grid, command = list_of(home)
    read(path)  # Better to find trouble before Steam is closed.
    was_open = close_steam(command, sure)
    try:
        rows = read(path)
        copy(program, folder / "sufet")
        (folder / "sufet").chmod(0o755)
        copy(icon, folder / "sufet.png")
        entry = home / ".local/share/applications/sufet.desktop"
        entry.parent.mkdir(parents=True, exist_ok=True)
        entry.write_text(desktop_entry(folder))
        number = add(rows, folder)
        save(path, write(rows))
        for to, source in art.items():
            copy(source, grid / f"{number}{to}")
    finally:
        if was_open and reopen:
            open_steam(command)
    print(f"{NAME} is in {folder}, and in the Steam library under Non-Steam.")
    print("In its controller settings choose the template 'Gamepad with Mouse Trackpad'.")


def remove(home, folder, sure, reopen):
    path, grid, command = list_of(home)
    was_open = close_steam(command, sure)
    try:
        rows = read(path)
        for number in drop(rows):
            for to in ART.values():
                (grid / f"{number}{to}").unlink(missing_ok=True)
        if path.exists():
            save(path, write(rows))
        for f in [folder / "sufet", folder / "sufet.png", home / ".local/share/applications/sufet.desktop"]:
            f.unlink(missing_ok=True)
        if folder.is_dir() and not any(folder.iterdir()):
            folder.rmdir()
    finally:
        if was_open and reopen:
            open_steam(command)
    print(f"{NAME} is gone from this computer and from the Steam library. Your saved cities are still there.")


def main(args=None):
    p = argparse.ArgumentParser(description="Install Sufet on SteamOS and add it to the Steam library.")
    p.add_argument("--remove", action="store_true", help="take it off again; saved cities stay")
    p.add_argument("--folder", type=Path, help="where to put the game (default: ~/Games/Sufet)")
    p.add_argument("--program", type=Path, help="the program to install, if it is not beside this script")
    p.add_argument("--yes", action="store_true", help="close Steam without asking")
    p.add_argument("--leave-closed", action="store_true", help="do not open Steam again")
    a = p.parse_args(args)
    home = Path.home()
    folder = (a.folder or home / "Games/Sufet").expanduser().absolute()
    try:
        if a.remove:
            remove(home, folder, a.yes, not a.leave_closed)
        else:
            install(home, folder, a.program, a.yes, not a.leave_closed)
    except (Trouble, OSError) as e:
        print(e, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
