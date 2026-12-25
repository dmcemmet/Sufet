"""python3 -m unittest discover -s packaging/steamos"""
import contextlib
import io
import os
import struct
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import install as i


def other(name=b"Chess"):
    """A game of the player's, with a field that we do not know."""
    tags = [[i.TEXT, b"0", b"Board games"]]
    rows = [[i.NUMBER, b"appid", 7], [i.TEXT, b"appname", name], [i.TEXT, b"exe", b'"/usr/bin/chess"']]
    return rows + [[i.TEXT, b"Later", b"\xc5\xbc"], [i.TABLE, b"tags", tags]]


class Files(unittest.TestCase):
    def test_reads_and_writes_the_same_bytes(self):
        raw = b"\0shortcuts\0" + b"\0" + b"0\0" + b"\x02appid\0" + struct.pack("<I", 0xF0000001)
        raw += b"\x01AppName\0Chess\0" + b"\0tags\0\x08" + b"\x08\x08\x08"
        self.assertEqual(i.write(i.parse(raw)), raw)

    def test_leaves_alone_what_it_does_not_understand(self):
        for raw in [b"\0shortcuts\0", b"text", b"\x07what\0\0\x08", b"\x08more"]:
            with self.assertRaises(i.Trouble):
                i.parse(raw)

    def test_adds_once_and_keeps_the_rest(self):
        rows = [[i.TABLE, b"shortcuts", [[i.TABLE, b"0", other()]]]]
        first = i.add(rows, Path("/home/deck/Games/Sufet"))
        ours = i.shortcuts(rows)[1]
        self.assertEqual((ours[1], first >> 31), (b"1", 1))
        i.put(ours[2], i.TEXT, "LaunchOptions", b"--software")
        # A second time, into another folder: the same game, with the player's options.
        self.assertEqual(i.add(rows, Path("/mnt/card/Sufet")), first)
        self.assertEqual(len(i.shortcuts(rows)), 2)
        self.assertEqual(i.get(ours[2], "launchoptions")[2], b"--software")
        self.assertEqual(i.get(ours[2], "Exe")[2], b'"/mnt/card/Sufet/sufet"')
        self.assertEqual(i.shortcuts(rows)[0][2], other())
        self.assertEqual(i.parse(i.write(rows)), rows)
        self.assertEqual(i.drop(rows), [first])
        self.assertEqual(i.shortcuts(rows), [[i.TABLE, b"0", other()]])


class Whole(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.home = Path(t.name)
        self.steam = self.home / ".local/share/Steam"
        for who in ["0", "11", "12"]:
            (self.steam / "userdata" / who / "config").mkdir(parents=True)
        self.config = self.steam / "userdata/12/config"
        (self.steam / "config").mkdir()
        users = ""
        for short, last in [(11, 0), (12, 1)]:
            users += f'"{short + 76561197960265728}"\n{{\n"MostRecent" "{last}"\n}}\n'
        (self.steam / "config/loginusers.vdf").write_text(f'"users"\n{{\n{users}}}\n')
        self.program = self.home / "download"
        self.program.write_bytes(b"the game")
        for patch in [
            mock.patch.dict(os.environ, {"HOME": str(self.home), "XDG_CURRENT_DESKTOP": "KDE"}),
            mock.patch.object(i, "steam_runs", lambda: self.running),
            mock.patch.object(i.subprocess, "run", self.shut),
            mock.patch.object(i.subprocess, "Popen", lambda *a, **k: self.opened.append(a[0])),
        ]:
            patch.start()
            self.addCleanup(patch.stop)
        self.running, self.opened = False, []

    def shut(self, command, **_):
        self.assertEqual(command, ["steam", "-shutdown"])
        self.running = False

    def go(self, *args):
        self.said = io.StringIO()
        with contextlib.redirect_stdout(self.said), contextlib.redirect_stderr(self.said):
            return i.main(["--program", str(self.program), *args])

    def test_installs_twice_and_removes(self):
        list_ = self.config / "shortcuts.vdf"
        before = i.write([[i.TABLE, b"shortcuts", [[i.TABLE, b"0", other()]]]])
        list_.write_bytes(before)
        self.running = True
        self.assertEqual(self.go("--yes"), 0, self.said.getvalue())
        self.assertEqual(self.opened, [["steam"]])
        game = self.home / "Games/Sufet/sufet"
        self.assertTrue(os.access(game, os.X_OK))
        self.assertEqual(self.go(), 0)
        rows = i.parse(list_.read_bytes())
        self.assertEqual(len(i.shortcuts(rows)), 2)
        number = i.get(i.shortcuts(rows)[1][2], "appid")[2]
        pictures = sorted(p.name for p in (self.config / "grid").iterdir())
        self.assertEqual(pictures, sorted(f"{number}{e}" for e in i.ART.values()))
        self.assertFalse((self.steam / "userdata/11/config/shortcuts.vdf").exists())
        self.assertEqual(self.go("--remove"), 0)
        self.assertEqual(list_.read_bytes(), before)
        self.assertEqual([*(self.config / "grid").iterdir(), *(self.home / "Games").iterdir()], [])

    def test_a_damaged_list_is_not_touched(self):
        (self.config / "shortcuts.vdf").write_bytes(b"\0short")
        self.running = True
        self.assertEqual(self.go("--yes"), 1)
        self.assertTrue(self.running, "Steam was closed for nothing")
        self.assertEqual((self.config / "shortcuts.vdf").read_bytes(), b"\0short")

    def test_asks_before_it_closes_steam_and_not_in_gaming_mode(self):
        self.running = True
        with mock.patch("builtins.input", return_value="n"):
            self.assertEqual(self.go(), 1)
        with mock.patch.dict(os.environ, {"XDG_CURRENT_DESKTOP": "gamescope"}):
            self.assertEqual(self.go("--yes"), 1)
        self.assertTrue(self.running)
        self.assertFalse((self.home / "Games").exists())


if __name__ == "__main__":
    unittest.main()
