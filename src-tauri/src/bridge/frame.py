# Runs the script beside this file, keeps it in its folder and writes down how it went.
import bpy
import ctypes
import json
import os
import runpy
import sys
import traceback

import numpy

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")
IN = os.path.join(HERE, "in")
SCRIPT = os.path.join(HERE, "script.py")
said = {"ok": False, "why": "", "line": 0, "said": ""}


def under(path, homes):
    p = os.path.normcase(os.path.realpath(path))
    return any(p == h or p.startswith(h + os.sep) for h in homes)


real = lambda p: os.path.normcase(os.path.realpath(p))
OURS = [real(HERE), real(bpy.app.tempdir)]
READS = OURS + [real(os.path.dirname(bpy.app.binary_path)), real(sys.prefix)]
FILES = {"os.remove", "os.rename", "os.rmdir", "os.mkdir", "os.link", "os.symlink", "os.truncate", "os.chmod", "os.utime", "shutil.rmtree", "shutil.move"}
NEVER = ("socket.", "subprocess.", "os.system", "os.exec", "os.spawn", "os.posix_spawn", "os.startfile", "webbrowser.", "winreg.", "ftplib.", "smtplib.", "http.", "urllib.", "_winapi.CreateProcess", "ctypes.", "sys.setprofile", "sys.settrace")


# A hook that Python cannot take off again. Blender's own commands do not all come by here, which is why
# TCursor looks at the script before and a person reads it.
def watch(event, args):
    if event == "open":
        path, mode, flags = args
        if not isinstance(path, (str, bytes)):
            return
        path = os.fsdecode(path)
        writes = isinstance(mode, str) and any(c in mode for c in "wax+") or bool((flags or 0) & (os.O_WRONLY | os.O_RDWR | os.O_CREAT))
        if path.lower() != "nul" and not under(path, OURS if writes else READS):
            raise PermissionError(f"TCursor does not allow this script to open {path}")
    elif event in FILES:
        for p in args:
            if isinstance(p, (str, bytes)) and not under(os.fsdecode(p), OURS):
                raise PermissionError(f"TCursor does not allow this script to change {os.fsdecode(p)}")
    elif event == "ctypes.dlopen":
        if args[0] and not under(str(args[0]), READS):
            raise PermissionError("TCursor does not allow this script to load other programs")
    elif event.startswith(NEVER) and not event.startswith("ctypes."):
        raise PermissionError(f"TCursor does not allow this script to use {event}")


told = []


# Only what the script itself says counts. Blender writes a lot, and names of folders with it.
def tell(*words, sep=" ", **_):
    told.append(sep.join(str(w) for w in words))


class Deaf:
    def write(self, t):
        return len(t)

    def flush(self):
        pass


sys.path.insert(0, HERE)
sys.stdout = sys.stderr = Deaf()
bpy.context.preferences.filepaths.use_scripts_auto_execute = False
sys.addaudithook(watch)
try:
    runpy.run_path(SCRIPT, init_globals={"bpy": bpy, "OUT": OUT, "IN": IN, "print": tell}, run_name="__main__")
    said["ok"] = True
except SystemExit as e:
    said["ok"] = not e.code
    said["why"] = "" if not e.code else f"The script ended with {e.code}"
except BaseException as e:
    said["why"] = f"{type(e).__name__}: {e}"
    lines = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename == SCRIPT]
    if isinstance(e, SyntaxError) and e.filename == SCRIPT:
        lines.append(e.lineno or 0)
    said["line"] = lines[-1] if lines else 0
said["said"] = "\n".join(told)[-2000:]
for k in ("why", "said"):
    said[k] = said[k].replace(HERE + os.sep, "").replace(os.path.expanduser("~"), "~")
with open(os.path.join(HERE, "said.json"), "w", encoding="utf-8") as f:
    json.dump(said, f)
