#!/usr/bin/env python3
"""Skin lighting matrix (symbios-avatar #500, milestone #24 step 0).

Renders the default person at four complexions (I, III, V, VI: melanin 0, 0.4,
0.75, 1) under six lights at two framings through Overlands' own render tool,
draws the engine's albedo, occlusion, baked occlusion and roughness passes
beside them, and lays both out as labelled contact sheets with a manifest of
every command.
Steps #501-#504 rerun it after each change, under their own `--label`.

    python3 scripts/skin-matrix.py --build          # patched Overlands render + engine renderer
    python3 scripts/skin-matrix.py --prepare        # records, rooms, lamp arithmetic (no GPU)
    python3 scripts/skin-matrix.py --passes         # engine passes (CPU only)
    python3 scripts/skin-matrix.py --lit            # the 48 Overlands renders (GPU)
    python3 scripts/skin-matrix.py --sheets         # contact sheets from what exists
    python3 scripts/skin-matrix.py                  # prepare, passes, lit, sheets
    python3 scripts/skin-matrix.py --label t501 --engine-env SYMBIOS_SOMETHING=0

Filters: `--lights NOON,SIDE`, `--framings CLOSE`, `--complexions I,VI`. A
shot is kept, unless `--force`, only while its manifest entry shows it drawn
cleanly (exit 0, no error line in its log) from the same binary,
`--engine-env`, command, setup files and Overlands assets, and its PNG is
still the file that run wrote; anything else is drawn again. A frame is
drawn to a `.partial.png` and renamed only once its run is clean (a failed
one is left as `.failed.png`), so a sheet never shows a frame a failed run
wrote. A sheet marks a missing, failed or changed frame as such, and says
MIXED BUILDS when its frames came from more than one binary or environment.
`--dry-run` prints the commands and writes nothing.

`--build` takes Overlands' gate lock (target/gate/lock, which
scripts/gate.sh holds for its whole run and hands to its steps) and keeps
the real Cargo.lock where gate.sh --patched keeps it
(target/gate/Cargo.lock.kept), so either tool puts back a lock the other
left behind when killed outright. The binaries count as stale once a file
they are built from (SOURCES below) differs from what that build read.

The GPU guard sees a Proton game, another Overlands render tool or the game
binary; a native game it does not see, so look at nvidia-smi first.

Everything lands under exports/skin-matrix/ (gitignored):
  bin/            the two binaries `--build` made, and built.json (their
                  sha256 and the sources they were built from)
  fixed/          seed 141's room as the render tool dumped it, frozen on
                  first use, so every label stands in the same room
  records/        the four engine records (examples/skinaudit --records)
  <label>/setup   the rigged-avatar files, the three room variants and the
                  terrain report the plan stands on
  <label>/lit     every Overlands frame (uncropped) and its log
  <label>/passes  every engine pass and its log
  <label>/sheets  one sheet per light, one per pass, and patches.png (the
                  face stats' patches on a CLOSE frame)
  <label>/manifest.json

The numbers this file stands the matrix on are the constants below; the
manifest repeats them with what each shot ran.
"""

import argparse
import datetime
import fcntl
import hashlib
import json
import math
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

WORKSPACE = Path("/home/codewright/Workspace")
ENGINE = WORKSPACE / "symbios-avatar"
ADAPTER = WORKSPACE / "bevy_symbios_avatar"
OVERLANDS = WORKSPACE / "symbios-overlands"
MATRIX = ENGINE / "exports" / "skin-matrix"
BIN = MATRIX / "bin"
FIXED = MATRIX / "fixed"
RECORDS = MATRIX / "records"
OVERLANDS_BIN = BIN / "render"
ENGINE_BIN = BIN / "engine-render"
BUILT = BIN / "built.json"
MEMGUARD = ENGINE / "scripts" / "memguard.sh"
# Overlands' gate (scripts/gate.sh) holds this lock for its whole run and its
# steps inherit it, so a step a killed run left behind still holds it.
# --build takes it too, and hands it to its own children the same way.
GATE_DIR = OVERLANDS / "target" / "gate"
GATE_LOCK = GATE_DIR / "lock"
# Where gate.sh --patched keeps the real Cargo.lock while the patched one is
# in place, with its time (Overlands' build.rs watches Cargo.lock). Either
# tool puts back one the other left behind.
KEPT = GATE_DIR / "Cargo.lock.kept"
SIGNALS = (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)
# What the two binaries are built from, per checkout: a change to any file
# here makes them stale. Overlands' assets are read at run time instead, so
# their hash is one of every lit shot's inputs.
SOURCES = {
    "symbios-avatar": (ENGINE, ["src", "examples/render", "assets", "Cargo.toml", "Cargo.lock",
                                ".cargo", "rust-toolchain.toml"]),
    "bevy_symbios_avatar": (ADAPTER, ["src", "assets", "Cargo.toml", "rust-toolchain.toml"]),
    "symbios-overlands": (OVERLANDS, ["src", "build.rs", "Cargo.toml", "Cargo.lock", ".cargo",
                                      "rust-toolchain.toml"]),
}
# One build at a time, on 8 CPUs at the lowest priority, killed if the desktop
# runs short of memory (hub rule: protect the desktop when building).
NICE = ["sh", str(MEMGUARD), "8", "taskset", "-c", "0-7", "nice", "-n", "19", "ionice", "-c", "3"]
LOW = ["taskset", "-c", "0-7", "nice", "-n", "19"]
PATCH = [
    "--config", f'patch.crates-io.symbios-avatar.path="{ENGINE}"',
    "--config", f'patch.crates-io.bevy_symbios_avatar.path="{ADAPTER}"',
]

# ---------------------------------------------------------------------------
# The body
# ---------------------------------------------------------------------------

# Complexion label -> the record examples/skinaudit wrote for it.
COMPLEXIONS = ["I", "III", "V", "VI"]
# The default person's head, metres over the feet, read off the engine's own
# mesh (`cargo run --release --example dump record_biped`, engine 0.24.8):
# the skin's crown 1.712 (the crop's hair 1.713), the eyeballs' centre 1.6035
# and 0.071 in front of the midline, the chin's underside about 1.477 (the
# midline profile turns from the neck's 0.04 m to the chin's 0.09 m there).
HEAD_TOP = 1.713
EYES = 1.6035
CHIN = 1.477
EYES_FWD = 0.071
CHIN_FWD = 0.085
NOSE = 1.56
NOSE_FWD = 0.11
# The collider the game stands this body in: the stature rule
# (Overlands src/pds/avatar/locomotion/fit.rs `person`) on the record's 1.75 m,
# radius 0.11 x 1.75 = 0.1925 and length 1.75 - 2 x 0.1925 = 1.365, so
# 1.75 m tall; the game's orbit aims at the chassis origin, its middle.
STATURE = 1.75
ORBIT_FOCUS = STATURE / 2.0

# ---------------------------------------------------------------------------
# The room
# ---------------------------------------------------------------------------

# Seed 141 (Archipelago / Tundra / Civic Campus): a neutral grade (saturation
# 1.00, temperature 0.00, the only seed of 0..199 off Berlin with both, a noon
# sun over 50 degrees and fog past 380 m), noon sun 66.6 degrees high at
# compass 42, 15276 lx, fog 435 m. Every placement but its terrain is taken
# out (its campus lamps light at night, its snow particles drift), and its
# cloud cover is set to 0: the clouds' shade is drawn into the sun's cascades
# and drifts with a clock a still does not hold, so a cloud on one face and
# not the next would be read as the skin. Sky, sun arc, fog, ambient and
# grade are the record's own. The time of day and weather come from
# `--hour` and `--weather overcast:0` per shot.
SEED = 141
# The stand point: 8 m west of the landing (-14.0, 84.9), on snow, 1.65
# degrees of slope, 0.22 m of fall within 3 m, nothing standing in the room;
# the terrain toward the low sun rises at most 1 degree over the eye.
STAND = (-22.0, 85.0)
# The rigged record's wardrobe key: any valid record key, the body is in
# the file.
RKEY = "3jzfcijpj2z2a"

# ---------------------------------------------------------------------------
# The lights
# ---------------------------------------------------------------------------

LOW_SUN_DEG = 10.0  # SIDE and BACK: the sun this high, in the evening
NIGHT_HOUR = 23.0
# Lamps: white light, so the skin is the only colour; no flicker; lit from
# dusk to dawn as a lamp is by default (on at 23:00, the moon the key light).
LAMP_COLOR = [1.0, 1.0, 1.0]
# Aimed at about 4000 lx on the lit face: under Bevy's default exposure
# (EV100 9.7, which the game keeps) a 0.6-albedo face at 4000 lx is about
# 0.76 in linear light before tone mapping - lit, short of white - and the
# deepest complexion still reads. Checked after a render by the face stats
# in the manifest (`face` per lit shot).
LAMP_BELOW = {"below_chin": 0.35, "before_chin": 0.15, "brightness": 3.5, "range": 3.0,
              "size": 0.05, "bulb": 0.01}
SPOT = {"before_face": 2.0, "brightness": 17.5, "range": 6.0, "inner": 12.0, "outer": 20.0,
        "size": 0.05, "bulb": 0.03}
# Overlands src/world_builder/light/mod.rs: lumens = b * 4 pi * 40 lx * (0.8 r)^2,
# drawn as a Bevy light of that power (a spot as a point of that power).
FLOOR_LX = 40.0
REACH_SHARE = 0.8

LIGHTS = ["NOON", "SIDE", "BACK", "MOON", "LAMP-BELOW", "SPOT"]

# ---------------------------------------------------------------------------
# The framings
# ---------------------------------------------------------------------------

# Both look at the body from its front three-quarter: 35 degrees to its left
# of straight ahead (`--yaw 215`, measured from behind the body), so the
# face shows and its left cheek turns toward the camera. SIDE puts the sun
# on that same side (the lit cheek toward the camera, the terminator down
# the nose), BACK puts it behind the body, 35 degrees off the camera's axis.
CAM_TURN = 35.0
# CLOSE: a 20-degree portrait lens (a 45-degree one would stand 0.71 m off
# and swell the nose), the head - chin 1.477 to crown 1.713, 0.236 m - 40%
# of the frame's height, the eyes a third down from its top.
CLOSE_FOV = 20.0
CLOSE_SIZE = (1024, 1024)
CLOSE_EXTENT = (HEAD_TOP - CHIN) / 0.40
CLOSE_LIFT = EYES - CLOSE_EXTENT / 6.0
CLOSE_DIST = CLOSE_EXTENT / (2.0 * math.tan(math.radians(CLOSE_FOV / 2.0)))
CLOSE_ELEV = 3.0
# GAME: Overlands' config::camera - ORBIT_RADIUS 12 m, ORBIT_PITCH 0.4 rad,
# Bevy's default 45-degree lens (the tool's own, pinned to it), aimed at the
# chassis origin - at the play view's 1920x1080.
GAME_DIST = 12.0
GAME_ELEV = math.degrees(0.4)
GAME_FOV = 45.0
GAME_SIZE = (1920, 1080)
# The sheet's GAME tile: the frame's middle 256x256 (the body, 1.71 m at
# 1304/12 = 109 px a metre, is 186 px tall there), enlarged 3x by nearest
# neighbour, beside the CLOSE frame shrunk to 768.
GAME_CROP = 256
GAME_ZOOM = 3
TILE = GAME_CROP * GAME_ZOOM

FRAMINGS = ["CLOSE", "GAME"]

# Frames the render tool draws after its 200-frame warm-up and before the
# still, its clock held (`--bench`), so the pose and the light do not move.
# The tool compiles pipelines on the async pool, and a bare room settles at
# once: without these the first pilot's still came 0.35 s after the walker
# spawned, its skin not drawn, its hair and cloth fog-coloured silhouettes
# (depth drawn, colour not yet compiled), and the process segfaulted at exit
# under an in-flight compile, as Overlands' daemon once did (src/lib.rs, its
# synchronous_pipeline_compilation). 600 frames (1.5 s) drew the body whole
# with a warm shader cache; 1500 leaves room for a cold one.
BENCH = 1500

# The engine's passes, drawn by examples/render, each at --close head and the
# albedo also of the whole body. `baked` is the atlas's own occlusion, its ORM
# red (#501), where `ao` is the renderer's.
PASSES = [("albedo-head", ["--pass", "albedo", "--close", "head"]),
          ("ao-head", ["--pass", "ao", "--close", "head"]),
          ("baked-head", ["--pass", "baked", "--close", "head"]),
          ("roughness-head", ["--pass", "roughness", "--close", "head"]),
          ("albedo-body", ["--pass", "albedo"])]


# ---------------------------------------------------------------------------
# Small things
# ---------------------------------------------------------------------------

def log(msg):
    print(f"skin-matrix: {msg}", flush=True)


def die(msg, code=2):
    print(f"skin-matrix: {msg}", file=sys.stderr, flush=True)
    sys.exit(code)


def w(x):
    """A number on the wire: times 10 000, an integer."""
    return int(round(x * 10000))


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def now():
    return datetime.datetime.now().isoformat(timespec="seconds")


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n")


def checkout(repo):
    """HEAD, whether the tree is dirty, the paths that differ, and a hash of
    `git diff HEAD` (tracked changes) so two runs on one dirty tree can be
    told apart from two on different ones."""
    head = subprocess.run(["git", "-C", str(repo), "rev-parse", "HEAD"],
                          capture_output=True, text=True).stdout.strip()
    status = subprocess.run(["git", "-C", str(repo), "status", "--porcelain"],
                            capture_output=True, text=True).stdout.splitlines()
    diff = subprocess.run(["git", "-C", str(repo), "diff", "HEAD"], capture_output=True).stdout
    return {"path": str(repo), "head": head, "dirty": bool(status), "status": status,
            "diff_sha256": hashlib.sha256(diff).hexdigest()}


def tree_hash(repo, roots):
    """sha256 over the paths and contents of every file under `roots` (files
    or directories relative to `repo`; a missing one adds nothing), and how
    many files that was."""
    h = hashlib.sha256()
    count = 0
    for root in roots:
        path = repo / root
        if path.is_file():
            files = [path]
        elif path.is_dir():
            files = sorted(p for p in path.rglob("*") if p.is_file())
        else:
            files = []
        for p in files:
            h.update(str(p.relative_to(repo)).encode() + b"\0" + sha256(p).encode() + b"\n")
            count += 1
    return {"sha256": h.hexdigest(), "files": count}


def fingerprint():
    """What the binaries would be built from now: a tree_hash per checkout."""
    return {name: tree_hash(repo, roots) for name, (repo, roots) in SOURCES.items()}


def current_binaries():
    """The binaries in bin/ and the Overlands assets the render tool reads at
    run time, as the shots' inputs name them."""
    return {"render_sha256": sha256(OVERLANDS_BIN), "engine_render_sha256": sha256(ENGINE_BIN),
            "overlands_assets_sha256": tree_hash(OVERLANDS, ["assets"])["sha256"]}


class Interrupted(Exception):
    """A signal arrived while a build held Overlands' Cargo.lock."""


def _raise_interrupt(signum, _frame):
    raise Interrupted(f"signal {signum}")


def run_guarded(cmd, cwd, log_path, keep_fds=()):
    """Run `cmd` in its own session so a terminal's Ctrl+C reaches this script
    only; on every exit path the child is told to stop (memguard's TERM trap
    takes its process group down) and waited for, with signals held off
    meanwhile, so a second Ctrl+C cannot abandon the wait and leave a build
    running past the lock's restore. `keep_fds` go to the child: the gate
    lock, so a build this script's death leaves behind still holds it."""
    with open(log_path, "w") as out:
        child = subprocess.Popen(cmd, cwd=cwd, stdout=out, stderr=subprocess.STDOUT,
                                 start_new_session=True, pass_fds=keep_fds)
        try:
            return child.wait()
        finally:
            if child.poll() is None:
                held = {s: signal.signal(s, signal.SIG_IGN) for s in SIGNALS}
                try:
                    child.terminate()
                    try:
                        child.wait(timeout=60)
                    except subprocess.TimeoutExpired:
                        os.killpg(child.pid, signal.SIGKILL)
                        child.wait()
                finally:
                    for s, h in held.items():
                        signal.signal(s, h)


def busy_processes():
    """Other work this harness must not run beside: a build, or another
    builder's timing run."""
    found = []
    for args in (["pgrep", "-a", "^(cargo|rustc)$"], ["pgrep", "-ax", "skinaudit"],
                 ["pgrep", "-ax", "native"], ["pgrep", "-af", "node .*time\\.mjs"]):
        res = subprocess.run(args, capture_output=True, text=True)
        found += [line for line in res.stdout.splitlines() if "pgrep" not in line]
    return found


def wait_until_quiet(what):
    warned = False
    while True:
        busy = busy_processes()
        if not busy:
            return
        if not warned:
            log(f"waiting before {what}: busy with {busy}")
            warned = True
        time.sleep(30)


def gpu_busy():
    """Why the GPU is not ours: a Proton game's wineserver or its process in
    nvidia-smi, or another Overlands render tool or the game binary. A native
    game is not seen."""
    reasons = []
    for pattern in (f"^{OVERLANDS}/target/[^ ]+/(render|symbios-overlands)( |$)",
                    f"^{OVERLANDS_BIN}( |$)"):
        res = subprocess.run(["pgrep", "-af", pattern], capture_output=True, text=True)
        reasons += [f"already running: {line}" for line in res.stdout.splitlines()]
    res = subprocess.run(["pgrep", "-x", "wineserver"], capture_output=True, text=True)
    if res.stdout.strip():
        reasons.append(f"wineserver running (pid {res.stdout.split()[0]})")
    try:
        smi = subprocess.run(["nvidia-smi", "--query-compute-apps=pid,process_name",
                              "--format=csv,noheader"], capture_output=True, text=True).stdout
        smi += subprocess.run(["nvidia-smi"], capture_output=True, text=True).stdout
    except FileNotFoundError:
        smi = ""
    for name in ("dowser.exe", "Application Thr"):
        if name in smi:
            reasons.append(f"nvidia-smi lists {name}")
    return reasons


# ---------------------------------------------------------------------------
# --build
# ---------------------------------------------------------------------------

def install(src, dst):
    """Copy a built binary into bin/ under another name, then rename it, so a
    stop mid-copy never leaves half a binary under the real one."""
    part = dst.with_name(dst.name + ".part")
    shutil.copy2(src, part)
    os.replace(part, dst)


def build(logs):
    """Build the Overlands render tool against the engine and adapter
    checkouts (as scripts/gate.sh --patched does) and the engine's software
    renderer, and copy both into bin/. Overlands' Cargo.lock is restored on
    every exit path this process can catch, and by the next run of this
    script or of gate.sh after one it cannot (KEPT)."""
    logs.mkdir(parents=True, exist_ok=True)
    BIN.mkdir(parents=True, exist_ok=True)
    GATE_DIR.mkdir(parents=True, exist_ok=True)
    gate = open(GATE_LOCK, "w")
    try:
        fcntl.flock(gate, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        die(f"{GATE_LOCK} is held: Overlands' gate, another --build, or a step a killed run "
            "left behind is still going")
    keep = (gate.fileno(),)
    wait_until_quiet("building")
    lock = OVERLANDS / "Cargo.lock"
    if KEPT.exists():
        os.replace(KEPT, lock)
        log(f"put back the Cargo.lock a killed run left in {KEPT}")
    if subprocess.run(["git", "-C", str(OVERLANDS), "diff", "--quiet", "Cargo.lock"]).returncode != 0:
        die("Overlands' Cargo.lock differs from git before the build, and no kept copy explains "
            "it: look at it")
    # What this build reads, taken before it starts: a file changed while it
    # runs makes the binaries stale instead of counting as built.
    sources = fingerprint()
    old = {s: signal.signal(s, _raise_interrupt) for s in SIGNALS}
    trees = {}
    try:
        part = KEPT.with_name(KEPT.name + ".part")
        shutil.copy2(lock, part)
        os.replace(part, KEPT)
        log("patching Overlands' lock to the checkouts")
        rc = run_guarded(["cargo", "update", "--offline", "-p", "symbios-avatar",
                          "-p", "bevy_symbios_avatar"] + PATCH, OVERLANDS, logs / "update.log", keep)
        if rc != 0:
            die(f"cargo update failed ({rc}), see {logs / 'update.log'}")
        for crate in ("symbios-avatar", "bevy_symbios_avatar"):
            tree = subprocess.run(["cargo", "tree", "--offline", "-p", crate, "--depth", "0"] + PATCH,
                                  cwd=OVERLANDS, capture_output=True, text=True)
            first = (tree.stdout.splitlines() or [""])[0]
            if "(/" not in first:
                die(f"the patch for {crate} is not in the build: {first!r} {tree.stderr[-400:]}")
            trees[crate] = first
            log(f"patched: {first}")
        log("building Overlands' render tool (test-release, patched); this overwrites "
            "Overlands' target/test-release/render")
        rc = run_guarded(NICE + ["cargo", "build", "--offline", "--profile", "test-release",
                                 "--bin", "render", "-j", "8"] + PATCH,
                         OVERLANDS, logs / "build-overlands.log", keep)
        if rc != 0:
            die(f"the Overlands build failed ({rc}), see {logs / 'build-overlands.log'}")
        install(OVERLANDS / "target" / "test-release" / "render", OVERLANDS_BIN)
    finally:
        # No signal from here on: one in the middle of the restore would leave
        # the lock half written (gate.sh's `trap '' INT TERM`). The rename is
        # atomic and keeps the kept copy's time.
        for s in SIGNALS:
            signal.signal(s, signal.SIG_IGN)
        if KEPT.exists():
            os.replace(KEPT, lock)
        same = subprocess.run(["git", "-C", str(OVERLANDS), "diff", "--quiet", "Cargo.lock"]).returncode
        for s, h in old.items():
            signal.signal(s, h)
        if same != 0:
            die("Overlands' Cargo.lock differs from git after the restore: look at it")
        log("Overlands' Cargo.lock restored, identical to git")
    wait_until_quiet("building the engine renderer")
    log("building the engine's software renderer (release example)")
    rc = run_guarded(NICE + ["cargo", "build", "--offline", "--release", "--example", "render",
                             "-j", "8"], ENGINE, logs / "build-engine.log", keep)
    if rc != 0:
        die(f"the engine build failed ({rc}), see {logs / 'build-engine.log'}")
    install(ENGINE / "target" / "release" / "examples" / "render", ENGINE_BIN)
    built = {
        "when": now(),
        "overlands_render": {"path": str(OVERLANDS_BIN), "sha256": sha256(OVERLANDS_BIN),
                             "built_as": "cargo build --offline --profile test-release --bin render "
                                         "-j 8 " + " ".join(PATCH),
                             "patched": trees,
                             "note": "built in Overlands' own target dir: "
                                     "target/test-release/render was overwritten by this patched "
                                     "build, as gate.sh --patched does; Cargo.lock was restored"},
        "engine_render": {"path": str(ENGINE_BIN), "sha256": sha256(ENGINE_BIN),
                          "built_as": "cargo build --offline --release --example render -j 8"},
        "checkouts": {"symbios-avatar": checkout(ENGINE), "bevy_symbios_avatar": checkout(ADAPTER),
                      "symbios-overlands": checkout(OVERLANDS)},
        "sources": sources,
    }
    write_json(BUILT, built)
    gate.close()
    log(f"built: overlands {built['overlands_render']['sha256'][:16]}, "
        f"engine {built['engine_render']['sha256'][:16]}")


def stale_sources():
    """The checkouts whose build inputs (SOURCES) differ from what the last
    --build read."""
    if not BUILT.exists():
        return ["(never built)"]
    built = json.loads(BUILT.read_text())
    then = built.get("sources")
    if not then:
        return ["(a build that did not record its sources)"]
    current = fingerprint()
    stale = [f"{name} ({current[name]['files']} files, {then.get(name, {}).get('files')} at the build)"
             for name in SOURCES if then.get(name, {}).get("sha256") != current[name]["sha256"]]
    # A build stopped between its two copies leaves one new binary beside
    # the last build's record.
    for key, path in (("overlands_render", OVERLANDS_BIN), ("engine_render", ENGINE_BIN)):
        if built.get(key, {}).get("sha256") != sha256(path):
            stale.append(f"{path.name} (not the binary the last build recorded)")
    return stale


# ---------------------------------------------------------------------------
# The sun, as Overlands src/time_of_day.rs draws it
# ---------------------------------------------------------------------------

def _norm(v):
    n = math.sqrt(sum(c * c for c in v))
    return [c / n for c in v]


def _rotate(axis, angle, v):
    k = _norm(axis)
    c, s = math.cos(angle), math.sin(angle)
    dot = sum(a * b for a, b in zip(k, v))
    cross = [k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0]]
    return [v[i] * c + cross[i] * s + k[i] * dot * (1 - c) for i in range(3)]


def noon_toward(sun_position):
    t = _norm(sun_position)
    across = _norm([t[0], 0.0, t[2]]) if (t[0] or t[2]) else [0.0, 0.0, 1.0]
    alt = min(max(math.asin(max(-1.0, min(1.0, t[1]))), math.radians(1.0)), math.radians(89.9))
    return [across[0] * math.cos(alt), math.sin(alt), across[2] * math.cos(alt)]


def sun_toward(noon, hour):
    across = _norm([noon[0], 0.0, noon[2]])
    alt = math.asin(noon[1])
    pole = [-across[0] * math.sin(alt), math.cos(alt), -across[2] * math.sin(alt)]
    turn = -1.0 if across[2] < 0 else 1.0
    return _rotate(pole, turn * (12.0 - hour) / 24.0 * 2 * math.pi, noon)


def altitude(v):
    return math.degrees(math.asin(max(-1.0, min(1.0, v[1]))))


def compass(v):
    """Compass bearing of a direction: north (-Z) 0, east (+X) 90."""
    return math.degrees(math.atan2(v[0], -v[2])) % 360.0


def bearing_vec(deg):
    r = math.radians(deg)
    return (math.sin(r), -math.cos(r))


def wire_hour(h):
    return round(h % 24.0, 4)


# ---------------------------------------------------------------------------
# The fixed room and terrain
# ---------------------------------------------------------------------------

def render_env():
    env = dict(os.environ)
    env["BEVY_ASSET_ROOT"] = str(OVERLANDS)
    env["CARGO_MANIFEST_DIR"] = str(OVERLANDS)
    env.setdefault("WGPU_BACKEND", "vulkan")
    return env


def fixed_room(dry_run=False):
    """Seed 141's record as the render tool dumps it, frozen on first use."""
    path = FIXED / f"room-{SEED}.json"
    if not path.exists():
        if dry_run:
            die(f"{path} is not frozen yet, and --dry-run writes nothing: run --prepare first")
        res = subprocess.run([str(OVERLANDS_BIN), "--world", str(SEED), "--dump"],
                             capture_output=True, text=True, env=render_env(), cwd=OVERLANDS)
        if res.returncode != 0 or check_log(res.stderr)[0]:
            die(f"--dump failed: {res.stderr[-800:]}")
        FIXED.mkdir(parents=True, exist_ok=True)
        path.write_text(res.stdout)
        log(f"froze seed {SEED}'s room into {path}")
    return json.loads(path.read_text())


def bare_room(room):
    """The room with nothing in it but its terrain, and no cloud shade."""
    bare = json.loads(json.dumps(room))
    keep = "base_terrain"
    bare["placements"] = [p for p in bare["placements"] if p.get("generator_ref") == keep]
    bare["generators"] = {keep: bare["generators"][keep]}
    bare["traits"] = {k: v for k, v in bare.get("traits", {}).items() if k == keep}
    bare["environment"]["cloud_cover"] = 0
    return bare


def terrain_report(room_path, points):
    """Ground heights the game stands things on (`--terrain-report`, which
    stands up no render app), at `points`."""
    args = [str(OVERLANDS_BIN), "--world", str(SEED), "--world-record", str(room_path),
            "--terrain-report", "--footprint", "3"]
    args += [f"--at={x:.3f},{z:.3f}" for x, z in points]
    res = subprocess.run(args, capture_output=True, text=True, env=render_env(), cwd=OVERLANDS)
    if res.returncode != 0 or re.search(r"Path not found|ERROR|panicked", res.stderr):
        die(f"--terrain-report failed: {res.stderr[-800:]}")
    return json.loads(res.stdout)


# ---------------------------------------------------------------------------
# --prepare: the plan every shot is drawn from
# ---------------------------------------------------------------------------

def plan_matrix(dry_run=False):
    """Every number of the matrix, worked out from the constants and the
    frozen room."""
    room = fixed_room(dry_run)
    env = room["environment"]
    sun_position = [v / 10000.0 for v in env["sun_position"]]
    noon = noon_toward(sun_position)
    noon_alt = altitude(noon)
    # The evening hour the sun stands LOW_SUN_DEG high: sin(alt) = sin(noon)
    # cos(15 degrees an hour from noon) on this arc (time_of_day.rs).
    hour_angle = math.degrees(math.acos(math.sin(math.radians(LOW_SUN_DEG)) / math.sin(math.radians(noon_alt))))
    low_hour = wire_hour(12.0 + hour_angle / 15.0)
    low = sun_toward(noon, low_hour)
    night = sun_toward(noon, NIGHT_HOUR)
    moon = [-c for c in night]  # time_of_day.rs: by night the key light is -sun
    noon_c, low_c, moon_c = compass(noon), compass(low), compass(moon)
    lights = {
        "NOON": {"hour": 12.0, "facing": noon_c, "key": "sun", "key_alt": altitude(noon),
                 "key_compass": noon_c, "why": "facing the noon sun's bearing: lit from above and ahead"},
        "SIDE": {"hour": low_hour, "facing": (low_c + 90.0) % 360.0, "key": "sun",
                 "key_alt": altitude(low), "key_compass": low_c,
                 "why": "the low sun square to the body's left, the camera's side"},
        "BACK": {"hour": low_hour, "facing": (low_c + 180.0) % 360.0, "key": "sun",
                 "key_alt": altitude(low), "key_compass": low_c,
                 "why": "the low sun behind the body, toward the camera"},
        "MOON": {"hour": NIGHT_HOUR, "facing": moon_c, "key": "moon", "key_alt": altitude(moon),
                 "key_compass": moon_c, "why": "facing the moon's bearing"},
        "LAMP-BELOW": {"hour": NIGHT_HOUR, "facing": (moon_c + 180.0) % 360.0, "key": "lamp",
                       "key_alt": altitude(moon), "key_compass": moon_c,
                       "why": "the moon behind the body, so the lamp lights the face"},
        "SPOT": {"hour": NIGHT_HOUR, "facing": (moon_c + 180.0) % 360.0, "key": "spot",
                 "key_alt": altitude(moon), "key_compass": moon_c,
                 "why": "the moon behind the body, so the spot lights the face"},
    }
    for spec in lights.values():
        spec["facing"] = round(spec["facing"], 2)
    # Lamp positions, in the frame of the body that stands facing `facing`.
    sx, sz = STAND
    for name in ("LAMP-BELOW", "SPOT"):
        fx, fz = bearing_vec(lights[name]["facing"])
        if name == "LAMP-BELOW":
            fwd = CHIN_FWD + LAMP_BELOW["before_chin"]
            up = CHIN - LAMP_BELOW["below_chin"]
        else:
            fwd = NOSE_FWD + SPOT["before_face"]
            up = EYES
        lights[name]["lamp_xz"] = (sx + fx * fwd, sz + fz * fwd)
        lights[name]["lamp_fwd"] = fwd
        lights[name]["lamp_over_feet"] = up
    # One terrain report for the stand point, the lamps' feet and the rays
    # toward the low sun, over the bare room in a scratch file.
    rays = []
    for d in (5, 10, 20, 30, 45, 60, 80, 100, 130, 160, 200, 250, 300, 400):
        vx, vz = bearing_vec(low_c)
        rays.append((sx + vx * d, sz + vz * d))
    points = [STAND, lights["LAMP-BELOW"]["lamp_xz"], lights["SPOT"]["lamp_xz"]] + rays
    with tempfile.TemporaryDirectory(prefix="skin-matrix-") as scratch:
        bare = Path(scratch) / f"room-{SEED}-bare.json"
        write_json(bare, bare_room(room))
        report = terrain_report(bare, points)
    pts = report["points"]
    ground = pts[0]["ground_m"]
    horizon = max(math.degrees(math.atan2(p["ground_m"] - (ground + EYES), d))
                  for p, d in zip(pts[3:], (5, 10, 20, 30, 45, 60, 80, 100, 130, 160, 200, 250, 300, 400)))
    if horizon > LOW_SUN_DEG - 3.0:
        die(f"the terrain toward the low sun rises {horizon:.1f} degrees over the eye: pick another stand")
    for name in ("LAMP-BELOW", "SPOT"):
        x, z = lights[name]["lamp_xz"]
        lights[name]["lamp_world"] = [round(x, 3), round(ground + lights[name]["lamp_over_feet"], 3), round(z, 3)]
    return {
        "seed": SEED, "room_noon": {"sun_position": sun_position, "noon_alt": noon_alt,
                                    "noon_compass": noon_c,
                                    "sun_illuminance": env["sun_illuminance"] / 10000.0,
                                    "ambient_brightness": env["ambient_brightness"] / 10000.0,
                                    "fog_visibility": env["fog_visibility"] / 10000.0,
                                    "grade_saturation": env.get("grade_saturation", 10000) / 10000.0,
                                    "grade_temperature": env.get("grade_temperature", 0) / 10000.0,
                                    "cloud_cover_record": env.get("cloud_cover", 0) / 10000.0},
        "stand": {"xz": STAND, "ground_m": ground, "slope_deg": pts[0]["slope_deg"],
                  "footprint_3m": pts[0].get("footprint"),
                  "horizon_toward_low_sun_deg": round(horizon, 2)},
        "low_sun": {"hour": low_hour, "altitude": altitude(low), "compass": low_c},
        "moon_at_23": {"altitude": altitude(moon), "compass": moon_c},
        "lights": lights,
        "terrain_report": report,
    }


def avatar_file(cx):
    """The rigged-avatar file `--walker-avatar` reads: `{record, body, worn}`,
    the body our engine record, nothing worn, the locomotion the stature rule
    gives a 1.75 m person over the preset's defaults."""
    body = json.loads((RECORDS / f"skin-{cx}.json").read_text())
    radius = round(STATURE * 0.11, 4)
    record = {
        "$type": "network.symbios.overlands.avatar",
        "body": {"$type": "network.symbios.overlands.avatar#rigged", "avatar": RKEY, "attachments": []},
        "locomotion": {"$type": "network.symbios.locomotion.humanoid",
                       "capsule_radius": w(radius), "capsule_length": w(STATURE - 2 * radius),
                       "mass": w(80.0), "linear_damping": w(0.3), "walk_speed": w(5.0),
                       "acceleration": w(12.0), "jump_impulse": w(450.0), "swim_speed": w(2.5),
                       "swim_vertical_speed": w(1.8), "wading_speed_factor": w(0.5),
                       "stop_damping": w(20.0), "turn_rate": w(12.0)},
    }
    return {"record": record, "body": body, "worn": []}


def lamp_generator(kind, plan):
    spec = plan["lights"][kind]
    if kind == "LAMP-BELOW":
        p = LAMP_BELOW
        light = {"color": [w(c) for c in LAMP_COLOR], "brightness": w(p["brightness"]),
                 "range": w(p["range"]), "size": w(p["size"])}
    else:
        p = SPOT
        fx, fz = bearing_vec(spec["facing"])
        # From the lamp to the nose: back along the facing, a little down.
        aim = _norm([-fx * (spec["lamp_fwd"] - NOSE_FWD), NOSE - EYES, -fz * (spec["lamp_fwd"] - NOSE_FWD)])
        light = {"shape": {"$type": "network.symbios.light.spot", "aim": [w(c) for c in aim],
                           "inner": w(p["inner"]), "outer": w(p["outer"])},
                 "color": [w(c) for c in LAMP_COLOR], "brightness": w(p["brightness"]),
                 "range": w(p["range"]), "size": w(p["size"])}
        spec["aim"] = [round(c, 4) for c in aim]
    bulb = {"$type": "network.symbios.gen.sphere", "radius": w(p["bulb"]), "resolution": 2,
            "solid": False,
            "material": {"base_color": [w(c) for c in LAMP_COLOR], "emission_color": [w(c) for c in LAMP_COLOR],
                         "emission_strength": w(4.0), "roughness": w(0.5)},
            "light": light}
    return bulb


def expected_lux(kind, plan):
    """The illuminance the lamp gives at the nose by its own arithmetic
    (Bevy's inverse square with its range window), to set beside the face
    stats a render gives."""
    spec = plan["lights"][kind]
    p = LAMP_BELOW if kind == "LAMP-BELOW" else SPOT
    reach = p["range"] * REACH_SHARE
    intensity = p["brightness"] * FLOOR_LX * reach * reach  # candela: lumens / 4 pi
    dy = NOSE - spec["lamp_over_feet"]
    dh = spec["lamp_fwd"] - NOSE_FWD
    d = math.hypot(dy, dh)
    window = max(0.0, 1.0 - (d / p["range"]) ** 4) ** 2
    return {"distance_to_nose_m": round(d, 3), "candela": round(intensity, 1),
            "lux_at_nose": round(intensity / (d * d) * window, 0)}


def prepare(out, plan):
    setup = out / "setup"
    setup.mkdir(parents=True, exist_ok=True)
    for cx in COMPLEXIONS:
        write_json(setup / f"avatar-{cx}.json", avatar_file(cx))
    room = fixed_room()
    day = bare_room(room)
    write_json(setup / "room-plain.json", day)
    for kind, name in (("LAMP-BELOW", "room-lamp-below.json"), ("SPOT", "room-spot.json")):
        lit = json.loads(json.dumps(day))
        ref = "skin_matrix_" + kind.lower().replace("-", "_")
        lit["generators"][ref] = lamp_generator(kind, plan)
        x, y, z = plan["lights"][kind]["lamp_world"]
        lit["placements"].append({"$type": "network.symbios.place.absolute", "generator_ref": ref,
                                  "snap_to_terrain": False,
                                  "transform": {"translation": [w(x), w(y), w(z)]}})
        write_json(setup / name, lit)
        plan["lights"][kind]["expected"] = expected_lux(kind, plan)
    # The sanitiser's view of the lamp rooms: `--dump` with a record prints
    # it sanitised, so a clamped brightness shows here rather than in a picture.
    for name in ("room-lamp-below.json", "room-spot.json"):
        res = subprocess.run([str(OVERLANDS_BIN), "--world", str(SEED), "--world-record",
                              str(setup / name), "--dump"], capture_output=True, text=True,
                             env=render_env(), cwd=OVERLANDS)
        if res.returncode != 0 or check_log(res.stderr)[0]:
            die(f"the render tool will not read {name}: {res.stderr[-800:]}")
        kept = json.loads(res.stdout)
        mine = json.loads((setup / name).read_text())
        for ref, gen in mine["generators"].items():
            if not ref.startswith("skin_matrix_"):
                continue
            got = kept["generators"].get(ref, {})
            # Defaults are left off the wire, so only what differs from one
            # (and every key the sanitiser kept) is compared.
            for key, value in gen["light"].items():
                if key in got.get("light", {}) and got["light"][key] != value:
                    die(f"{name}: the sanitiser changed the lamp's {key}: wrote {value}, "
                        f"kept {got['light'][key]}")
            for key in ("brightness", "range"):
                if got.get("light", {}).get(key) != gen["light"][key]:
                    die(f"{name}: the lamp's {key} did not survive the sanitiser: {got.get('light')}")
            if got.get("radius") != gen["radius"]:
                die(f"{name}: the bulb's radius became {got.get('radius')}")
            placed = [p for p in kept["placements"] if p.get("generator_ref") == ref]
            if len(placed) != 1 or placed[0]["transform"]["translation"] != \
                    [p for p in mine["placements"] if p.get("generator_ref") == ref][0]["transform"]["translation"]:
                die(f"{name}: the lamp's placement did not survive the sanitiser: {placed}")
    return plan


# ---------------------------------------------------------------------------
# The shots
# ---------------------------------------------------------------------------

def room_for(light):
    return {"LAMP-BELOW": "room-lamp-below.json", "SPOT": "room-spot.json"}.get(light, "room-plain.json")


def lit_command(out, plan, light, framing, cx):
    spec = plan["lights"][light]
    fx, fz = bearing_vec(spec["facing"])
    sx, sz = STAND
    to = (sx + fx * 10.0, sz + fz * 10.0)
    if framing == "CLOSE":
        dist, elev, lift, size, fov = CLOSE_DIST, CLOSE_ELEV, CLOSE_LIFT, CLOSE_SIZE, CLOSE_FOV
    else:
        dist, elev, lift, size, fov = GAME_DIST, GAME_ELEV, ORBIT_FOCUS, GAME_SIZE, None
    png = out / "lit" / f"{light}-{framing}-{cx}.png"
    # Drawn under another name, renamed once the run is clean.
    part = png.with_name(png.stem + ".partial.png")
    args = [str(OVERLANDS_BIN), "--world", str(SEED),
            "--world-record", str(out / "setup" / room_for(light)),
            f"--hour={spec['hour']:.4f}", "--weather", "overcast:0",
            "--walker-avatar", str(out / "setup" / f"avatar-{cx}.json"),
            "--walker-pace", "0", f"--walk-from={sx:.3f},{sz:.3f}", f"--walk-to={to[0]:.3f},{to[1]:.3f}",
            "--focus", "walker", f"--dist={dist:.4f}", f"--elev={elev:.4f}",
            f"--yaw={180.0 + CAM_TURN:.1f}", f"--lift={lift:.4f}", "--sweep", "0",
            "--width", str(size[0]), "--height", str(size[1]), "--bench", str(BENCH)]
    if fov is not None:
        args += [f"--fov={fov:.1f}"]
    args += ["--out", str(part)]
    return args, png, part


def camera_pose(plan, light, framing):
    """Where the tool's rig stands the camera (rig.rs `pose_at` with the
    walker's yaw base), for projecting the face into the frame."""
    spec = plan["lights"][light]
    fx, fz = bearing_vec(spec["facing"])
    ground = plan["stand"]["ground_m"]
    if framing == "CLOSE":
        dist, elev, lift, size, fov = CLOSE_DIST, CLOSE_ELEV, CLOSE_LIFT, CLOSE_SIZE, CLOSE_FOV
    else:
        dist, elev, lift, size, fov = GAME_DIST, GAME_ELEV, ORBIT_FOCUS, GAME_SIZE, GAME_FOV
    look = [STAND[0], ground + lift, STAND[1]]
    yaw = math.radians(math.degrees(math.atan2(-fx, -fz)) + 180.0 + CAM_TURN)
    e = math.radians(elev)
    pos = [look[0] + dist * math.cos(e) * math.sin(yaw), look[1] + dist * math.sin(e),
           look[2] + dist * math.cos(e) * math.cos(yaw)]
    return pos, look, size, fov


def project(plan, light, framing, point):
    pos, look, (wd, ht), fov = camera_pose(plan, light, framing)
    f = _norm([look[i] - pos[i] for i in range(3)])
    r = _norm([-f[2], 0.0, f[0]])  # f x Y
    u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]]
    v = [point[i] - pos[i] for i in range(3)]
    depth = sum(a * b for a, b in zip(v, f))
    fpx = (ht / 2.0) / math.tan(math.radians(fov) / 2.0)
    return (wd / 2.0 + fpx * sum(a * b for a, b in zip(v, r)) / depth,
            ht / 2.0 - fpx * sum(a * b for a, b in zip(v, u)) / depth)


# The face stats' patches, in the body's frame: (name, metres to the body's
# left, metres over the feet, metres in front of its axis, half the patch's
# side in metres). CLOSE samples skin only, on the camera's side of the face
# (the body's left; at this angle the far cheek hides behind the nose, and a
# patch there read the snow): the cheekbone under the eye, the lower cheek
# beside the mouth, the forehead under the fringe. Placed on the pilot's
# frames (sheets/patches.png). In GAME the face is about 10 px across, so its
# one patch is indicative only.
CLOSE_PATCHES = [("cheekbone", 0.034, EYES - 0.026, 0.075, 0.007),
                 ("lower cheek", 0.045, EYES - 0.062, 0.066, 0.007),
                 ("forehead", 0.0, EYES + 0.035, 0.088, 0.007)]
GAME_PATCHES = [("face", 0.0, EYES - 0.03, 0.08, 0.05)]


def face_patches(plan, light, framing):
    """Each face patch's box in the frame, projected through the rig's
    camera."""
    spec = plan["lights"][light]
    fx, fz = bearing_vec(spec["facing"])
    lx, lz = fz, -fx  # the body's left (compass bearing minus 90)
    ground = plan["stand"]["ground_m"]
    pos, _look, (_wd, ht), fov = camera_pose(plan, light, framing)
    fpx = (ht / 2.0) / math.tan(math.radians(fov) / 2.0)
    boxes = {}
    for name, side, up, fwd, half in (CLOSE_PATCHES if framing == "CLOSE" else GAME_PATCHES):
        world = [STAND[0] + fx * fwd + lx * side, ground + up, STAND[1] + fz * fwd + lz * side]
        x, y = project(plan, light, framing, world)
        r = max(1.0, half * fpx / math.dist(world, pos))
        boxes[name] = [int(round(x - r)), int(round(y - r)), int(round(x + r)), int(round(y + r))]
    return boxes


def face_stats(png, boxes):
    """Luma (Rec. 709 weights over the frame's sRGB values) of each patch, and
    its share of pixels with a channel at 250 or over."""
    from PIL import Image
    img = Image.open(png).convert("RGB")
    stats = {}
    for name, (x0, y0, x1, y1) in boxes.items():
        x0, y0 = max(0, x0), max(0, y0)
        x1, y1 = min(img.width, x1), min(img.height, y1)
        if x1 <= x0 or y1 <= y0:
            stats[name] = None
            continue
        crop = img.crop((x0, y0, x1, y1))
        flat = getattr(crop, "get_flattened_data", None)  # Pillow 14 drops getdata
        px = list(flat() if flat else crop.getdata())
        lum = sorted(0.2126 * r + 0.7152 * g + 0.0722 * b for r, g, b in px)
        n = len(lum)
        clipped = sum(1 for p in px if max(p) >= 250)
        stats[name] = {"box": [x0, y0, x1, y1], "pixels": n, "mean_luma": round(sum(lum) / n, 1),
                       "p05": round(lum[n // 20], 1), "p50": round(lum[n // 2], 1),
                       "p95": round(lum[(n * 19) // 20], 1), "clipped_share": round(clipped / n, 4)}
    return stats


def pick(chosen, valid, flag):
    """The names a filter keeps, in their own order; an unknown one stops the
    run."""
    if not chosen:
        return list(valid)
    unknown = [c for c in chosen if c not in valid]
    if unknown:
        die(f"{flag}: no {', '.join(unknown)} here; choose from {','.join(valid)}")
    return [v for v in valid if v in chosen]


def shots(args):
    return [(l, f, c) for l in pick(args.lights, LIGHTS, "--lights")
            for f in pick(args.framings, FRAMINGS, "--framings")
            for c in pick(args.complexions, COMPLEXIONS, "--complexions")]


def drawn_state(entry, png):
    """'drawn' when a shot's PNG is the file a clean run of this harness
    wrote, as its manifest entry records; otherwise why not."""
    if entry and "inputs" in entry and not entry.get("ok"):
        return "failed"
    if not png.exists():
        return "missing"
    if not entry or "inputs" not in entry:
        return "unrecorded"
    if entry.get("sha256") != sha256(png):
        return "changed"
    return "drawn"


def keeps(entry, png, inputs, force):
    """Whether a shot stands for this run: drawn, from exactly `inputs`."""
    return not force and drawn_state(entry, png) == "drawn" and entry["inputs"] == inputs


def lit_inputs(out, light, cx, argv, extra, bins):
    """What a lit shot is drawn from. JSON-shaped, so it compares equal to its
    copy in the manifest."""
    return {"render_sha256": bins["render_sha256"], "engine_env": extra, "argv": argv,
            "room_sha256": sha256(out / "setup" / room_for(light)),
            "avatar_sha256": sha256(out / "setup" / f"avatar-{cx}.json"),
            "overlands_assets_sha256": bins["overlands_assets_sha256"]}


def pass_inputs(argv, extra, bins):
    return {"engine_render_sha256": bins["engine_render_sha256"], "engine_env": extra, "argv": argv}


def build_tag(inputs, *keys):
    """A short name for the build and environment that drew a shot."""
    picked = [inputs.get(k) for k in keys] + [inputs.get("engine_env")]
    return hashlib.sha256(json.dumps(picked, sort_keys=True).encode()).hexdigest()[:8]


def _text(value):
    if value is None:
        return ""
    return value.decode(errors="replace") if isinstance(value, bytes) else value


def engine_env(args):
    pairs = {}
    for item in args.engine_env:
        if "=" not in item:
            die(f"--engine-env {item!r}: expected KEY=VALUE")
        k, v = item.split("=", 1)
        pairs[k] = v
    return pairs


def shell_line(env, argv):
    return " ".join([f"{k}={v}" for k, v in env.items()] + [sh_quote(a) for a in argv])


def sh_quote(s):
    return s if re.fullmatch(r"[A-Za-z0-9_./=:,+-]+", s) else "'" + s.replace("'", "'\\''") + "'"


def check_log(text):
    bad = [line for line in text.splitlines() if re.search(r"Path not found|ERROR|panicked", line)]
    notes = [line.strip() for line in text.splitlines()
             if re.search(r"not as written|will not wear|walker .*: from|unworn|cropped", line)]
    return bad, notes


def run_lit(out, plan, manifest, args, bins):
    """Draw the Overlands shots; False, drawing nothing, while the GPU is in
    use."""
    reasons = gpu_busy()
    if reasons and not args.dry_run:
        log("the GPU is in use (" + "; ".join(reasons) + "): READY TO RENDER, no Overlands shot "
            "drawn. Rerun with --lit when the game has closed.")
        return False
    extra = engine_env(args)
    env = render_env()
    env.update(extra)
    shown = {k: env[k] for k in ("BEVY_ASSET_ROOT", "CARGO_MANIFEST_DIR", "WGPU_BACKEND")}
    shown.update(extra)
    if not args.dry_run:
        (out / "lit").mkdir(parents=True, exist_ok=True)
    for light, framing, cx in shots(args):
        argv, png, part = lit_command(out, plan, light, framing, cx)
        key = f"{light}/{framing}/{cx}"
        command = shell_line(shown, LOW + argv)
        if args.dry_run:
            print(command)
            continue
        inputs = lit_inputs(out, light, cx, argv, extra, bins)
        if keeps(manifest["lit"].get(key), png, inputs, args.force):
            continue
        reasons = gpu_busy()
        if reasons:
            die("the GPU became busy (" + "; ".join(reasons) + "); stopped before " + key, 3)
        wait_until_quiet(f"rendering {key}")
        log(f"rendering {key}")
        part.unlink(missing_ok=True)
        t0 = time.time()
        try:
            res = subprocess.run(LOW + argv, capture_output=True, text=True, env=env, cwd=OVERLANDS,
                                 timeout=1200)
            code, text = res.returncode, res.stdout + res.stderr
        except subprocess.TimeoutExpired as e:
            code, text = "timeout after 1200 s", _text(e.stdout) + _text(e.stderr)
        (out / "lit" / f"{light}-{framing}-{cx}.log").write_text(text)
        bad, notes = check_log(text)
        ok = code == 0 and not bad and part.exists()
        entry = {"command": command, "png": str(png), "inputs": inputs, "ok": ok, "exit": code,
                 "seconds": round(time.time() - t0, 1), "log_errors": bad[:20],
                 "log_notes": notes[:20], "when": now()}
        if not ok:
            framed = part.exists()
            if framed:
                os.replace(part, png.with_name(png.stem + ".failed.png"))
            manifest["lit"][key] = entry
            write_manifest(out, manifest)
            die(f"{key} failed (exit {code}, {len(bad)} error lines, "
                f"{'a frame, kept as .failed.png' if framed else 'no frame'}): see its log")
        os.replace(part, png)
        entry["sha256"] = sha256(png)
        manifest["lit"][key] = entry
        write_manifest(out, manifest)
    if not args.dry_run:
        measure_faces(out, plan, manifest)
    return True


def measure_faces(out, plan, manifest):
    """The face stats of every lit frame of the label that stands drawn."""
    for light in LIGHTS:
        for framing in FRAMINGS:
            for cx in COMPLEXIONS:
                key = f"{light}/{framing}/{cx}"
                png = out / "lit" / f"{light}-{framing}-{cx}.png"
                entry = manifest["lit"].get(key)
                if drawn_state(entry, png) == "drawn":
                    entry["face"] = face_stats(png, face_patches(plan, light, framing))


def run_passes(out, manifest, args, bins):
    extra = engine_env(args)
    shown = {"SYMBIOS_AVATAR_DUMP_DIR": "<tmp>", **extra}
    if not args.dry_run:
        (out / "passes").mkdir(parents=True, exist_ok=True)
    for name, flags in PASSES:
        for cx in pick(args.complexions, COMPLEXIONS, "--complexions"):
            body = json.loads((RECORDS / f"skin-{cx}.json").read_text())["skin"]
            skin = ",".join(f"{body[k] / 1000.0:g}" for k in ("melanin", "undertone", "blush", "freckles"))
            argv = [str(ENGINE_BIN)] + flags + ["--skin", skin]
            png = out / "passes" / f"{name}-{cx}.png"
            key = f"{name}/{cx}"
            command = shell_line(shown, LOW + argv)
            if args.dry_run:
                print(command)
                continue
            inputs = pass_inputs(argv, extra, bins)
            if keeps(manifest["passes"].get(key), png, inputs, args.force):
                continue
            with tempfile.TemporaryDirectory(prefix="skin-matrix-") as tmp:
                env = dict(os.environ, SYMBIOS_AVATAR_DUMP_DIR=tmp, **extra)
                res = subprocess.run(LOW + argv, capture_output=True, text=True, env=env, cwd=ENGINE)
                text = res.stdout + res.stderr
                (out / "passes" / f"{name}-{cx}.log").write_text(text)
                bad, _notes = check_log(text)
                made = [p for p in Path(tmp).glob("*.png") if not p.stem.endswith("_blink")]
                ok = res.returncode == 0 and not bad and len(made) == 1
                entry = {"command": command, "png": str(png), "inputs": inputs, "ok": ok,
                         "exit": res.returncode, "log_errors": bad[:20], "when": now()}
                if not ok:
                    manifest["passes"][key] = entry
                    write_manifest(out, manifest)
                    die(f"pass {key} failed (exit {res.returncode}, {len(bad)} error lines, "
                        f"made {[p.name for p in made]})")
                part = png.with_name(png.stem + ".partial.png")
                shutil.copy2(made[0], part)
                os.replace(part, png)
            entry["sha256"] = sha256(png)
            manifest["passes"][key] = entry
    if not args.dry_run:
        write_manifest(out, manifest)


# ---------------------------------------------------------------------------
# --sheets
# ---------------------------------------------------------------------------

def _font(size):
    from PIL import ImageFont
    try:
        return ImageFont.load_default(size=size)
    except TypeError:
        return ImageFont.load_default()


def _labelled(img, text):
    from PIL import Image, ImageDraw
    bar = 34
    tile = Image.new("RGB", (img.width, img.height + bar), (24, 24, 24))
    tile.paste(img, (0, bar))
    ImageDraw.Draw(tile).text((8, 6), text, fill=(235, 235, 235), font=_font(20))
    return tile


def _srgb_byte(value):
    x = value / 255.0
    y = x * 12.92 if x <= 0.0031308 else 1.055 * x ** (1 / 2.4) - 0.055
    return int(round(255 * y))


# examples/render writes a pass as its raw buffer (light.rs `to_view` undoes
# the encoding that writing applies), so an albedo pass's PNG holds LINEAR
# albedo and looks far darker than the skin: VI's (49,38,31) arrives as
# (8,5,3). The sheet re-encodes it to sRGB for the eye, beside the lit frames;
# the PNG in passes/ keeps the raw values. AO and roughness are data and stay
# raw.
SRGB_FROM_LINEAR = [_srgb_byte(v) for v in range(256)]


def _missing(size, text):
    from PIL import Image, ImageDraw
    img = Image.new("RGB", size, (60, 0, 0))
    ImageDraw.Draw(img).text((12, size[1] // 2), text, fill=(255, 200, 200), font=_font(20))
    return img


def _mixed(tags):
    """The title's note on which build drew a sheet's frames."""
    if not tags:
        return ""
    if len(set(tags)) == 1:
        return f"  [build {tags[0]}]"
    return f"  MIXED BUILDS: {', '.join(sorted(set(tags)))}"


def _grid(tiles, cols, title):
    from PIL import Image, ImageDraw
    tw = max(t.width for t in tiles)
    th = max(t.height for t in tiles)
    head = 44
    rows = (len(tiles) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * tw + (cols + 1) * 6, head + rows * th + (rows + 1) * 6), (12, 12, 12))
    ImageDraw.Draw(sheet).text((10, 10), title, fill=(255, 255, 255), font=_font(24))
    for i, t in enumerate(tiles):
        r, c = divmod(i, cols)
        sheet.paste(t, (6 + c * (tw + 6), head + 6 + r * (th + 6)))
    return sheet


def game_crop(png):
    from PIL import Image
    img = Image.open(png).convert("RGB")
    cx, cy = img.width // 2, img.height // 2
    h = GAME_CROP // 2
    return img.crop((cx - h, cy - h, cx + h, cy + h)).resize((TILE, TILE), Image.NEAREST)


def make_sheets(out, plan, label, manifest):
    """The sheets of what the label holds: a frame only where its entry shows
    it drawn cleanly and the file is the one that run wrote, and the build
    that drew the frames in each title."""
    from PIL import Image
    sheets = out / "sheets"
    sheets.mkdir(parents=True, exist_ok=True)
    made = []
    for light in LIGHTS:
        spec = plan["lights"][light]
        tiles, tags = [], []
        for cx in COMPLEXIONS:
            for framing in FRAMINGS:
                png = out / "lit" / f"{light}-{framing}-{cx}.png"
                entry = manifest["lit"].get(f"{light}/{framing}/{cx}")
                state = drawn_state(entry, png)
                text = f"{cx}  {light}  {framing}"
                if state != "drawn":
                    img = _missing((TILE, TILE), f"{state}: {png.name}")
                else:
                    tags.append(build_tag(entry["inputs"], "render_sha256", "overlands_assets_sha256",
                                          "room_sha256"))
                    if framing == "CLOSE":
                        img = Image.open(png).convert("RGB").resize((TILE, TILE), Image.LANCZOS)
                    else:
                        img = game_crop(png)
                        text += f"  (centre {GAME_CROP}px x{GAME_ZOOM})"
                tiles.append(_labelled(img, text))
        title = (f"{label}: {light}  hour {spec['hour']:.4f}, key {spec['key']} at "
                 f"{spec['key_alt']:.1f} deg, compass {spec['key_compass']:.1f}; "
                 f"body faces {spec['facing']:.1f}{_mixed(tags)}")
        path = sheets / f"light-{light}.png"
        _grid(tiles, 2, title).save(path)
        made.append(path)
    for name, _flags in PASSES:
        tiles, tags = [], []
        for cx in COMPLEXIONS:
            png = out / "passes" / f"{name}-{cx}.png"
            entry = manifest["passes"].get(f"{name}/{cx}")
            state = drawn_state(entry, png)
            if state == "drawn":
                tags.append(build_tag(entry["inputs"], "engine_render_sha256"))
                img = Image.open(png).convert("RGB")
                if name.startswith("albedo"):
                    img = img.point(SRGB_FROM_LINEAR * 3)
                img = img.resize((img.width // 2, img.height // 2), Image.LANCZOS)
            else:
                img = _missing((512, 512), f"{state}: {png.name}")
            tiles.append(_labelled(img, f"{cx}  {name}"))
        shown = ("its linear values re-encoded to sRGB" if name.startswith("albedo")
                 else "raw buffer values")
        path = sheets / f"pass-{name}.png"
        _grid(tiles, 4, f"{label}: engine pass {name} (examples/render), {shown}{_mixed(tags)}").save(path)
        made.append(path)
    overlay = patch_overlay(out, plan, manifest, sheets)
    if overlay:
        made.append(overlay)
    log(f"wrote {len(made)} sheets to {sheets}")
    return [str(p) for p in made]


def patch_overlay(out, plan, manifest, sheets):
    """The first drawn CLOSE frame with the face stats' patches outlined on
    it, so a reader sees what the numbers sample."""
    from PIL import Image, ImageDraw
    for light in LIGHTS:
        for cx in COMPLEXIONS:
            png = out / "lit" / f"{light}-CLOSE-{cx}.png"
            if drawn_state(manifest["lit"].get(f"{light}/CLOSE/{cx}"), png) != "drawn":
                continue
            img = Image.open(png).convert("RGB")
            draw = ImageDraw.Draw(img)
            for name, box in face_patches(plan, light, "CLOSE").items():
                draw.rectangle(box, outline=(0, 255, 0), width=2)
                draw.text((box[0], box[3] + 4), name, fill=(0, 255, 0), font=_font(16))
            draw.text((10, 10), f"face stats' patches on {png.name}", fill=(0, 255, 0), font=_font(20))
            path = sheets / "patches.png"
            img.save(path)
            return path
    return None


# ---------------------------------------------------------------------------
# The manifest
# ---------------------------------------------------------------------------

def load_manifest(out):
    path = out / "manifest.json"
    if path.exists():
        m = json.loads(path.read_text())
    else:
        m = {}
    m.setdefault("lit", {})
    m.setdefault("passes", {})
    return m


def write_manifest(out, manifest):
    write_json(out / "manifest.json", manifest)


def describe(plan, label, args, bins):
    built = json.loads(BUILT.read_text()) if BUILT.exists() else {}
    return {
        "label": label,
        "issue": "symbios-avatar #500 (milestone #24 step 0)",
        "written": now(),
        "script": {"path": str(Path(__file__).resolve()), "sha256": sha256(Path(__file__).resolve())},
        "engine_env": engine_env(args),
        "binaries": {
            "now": "the binaries in bin/ at this run; each shot's own entry names, under "
                   "'inputs', the binary and everything else it was drawn from",
            "overlands_render": {"path": str(OVERLANDS_BIN), "sha256": bins["render_sha256"]},
            "engine_render": {"path": str(ENGINE_BIN), "sha256": bins["engine_render_sha256"]},
            "overlands_assets_sha256": bins["overlands_assets_sha256"],
            "as_built": built,
        },
        "checkouts_now": {"symbios-avatar": checkout(ENGINE), "bevy_symbios_avatar": checkout(ADAPTER),
                          "symbios-overlands": checkout(OVERLANDS)},
        "body": {"records": {cx: str(RECORDS / f"skin-{cx}.json") for cx in COMPLEXIONS},
                 "worn": "nothing: the engine record's own outfit (top and trousers) and its hair, "
                         "no attachments",
                 "head_m": {"top": HEAD_TOP, "eyes": EYES, "chin": CHIN},
                 "locomotion": f"humanoid preset, capsule by the stature rule on {STATURE} m"},
        "plan": {k: v for k, v in plan.items() if k != "terrain_report"},
        "framings": {
            "CLOSE": {"fov": CLOSE_FOV, "size": CLOSE_SIZE, "dist": CLOSE_DIST, "elev": CLOSE_ELEV,
                      "lift_over_feet": CLOSE_LIFT, "yaw_from_behind": 180.0 + CAM_TURN,
                      "frame_height_m_at_body": CLOSE_EXTENT},
            "GAME": {"fov": GAME_FOV, "size": GAME_SIZE, "dist": GAME_DIST, "elev": GAME_ELEV,
                     "lift_over_feet": ORBIT_FOCUS, "yaw_from_behind": 180.0 + CAM_TURN,
                     "px_per_m": GAME_SIZE[1] / (2 * math.tan(math.radians(GAME_FOV / 2)) * GAME_DIST),
                     "sheet_tile": f"centre {GAME_CROP}x{GAME_CROP} px of the frame, x{GAME_ZOOM} nearest"},
        },
        "lamps": {"LAMP-BELOW": LAMP_BELOW, "SPOT": SPOT, "color": LAMP_COLOR},
        "notes": [
            "A --world still is not bit-reproducible (water glitter, light drift; Overlands memory "
            "project_render_tool): compare runs by the face stats and by eye, not by bytes.",
            "Placed lamps cast no shadows: Overlands spawns every node light with "
            "shadow_maps_enabled false (src/world_builder/light/mod.rs), so LAMP-BELOW and SPOT "
            "shade by facing alone; the sun and the moon cast the game's cascades.",
            "The body idles as a standing player does (AvatarDriver seeded with the record's seed 0) "
            "and blinks; a shot that caught a blink shows it.",
            "Overlands builds the body with its own settled atlas and far hair tier; the engine "
            "passes use examples/render's own config. Both paint from the same complexion "
            "(src/avatar.rs: config.complexion or record.skin, the only read of record.skin).",
            "The face stats sample skin patches (CLOSE: the cheekbone, the lower cheek and the "
            "forehead, on the camera's side of the face) projected through the rig's camera from "
            "the engine dump's head measurements; "
            "sheets/patches.png shows where they fall. The idle moves the head a few "
            "centimetres. In GAME the face is about 10 px across, so its one patch is indicative "
            "only. Luma is Rec. 709 weights over the frame's sRGB values.",
            "A lamp's expected lux at the nose is its own arithmetic at full level: it leaves out "
            "the fade-in (FADE_S 0.6 s, inside the world's 40 settled frames) and the night "
            "factor of a dusk-to-dawn lamp (weather uniforms.lights).",
        ],
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--build", action="store_true", help="build both binaries into bin/")
    ap.add_argument("--prepare", action="store_true", help="write the records and rooms (no GPU)")
    ap.add_argument("--passes", action="store_true", help="draw the engine passes (CPU)")
    ap.add_argument("--lit", action="store_true", help="draw the Overlands shots (GPU)")
    ap.add_argument("--sheets", action="store_true", help="lay out the contact sheets")
    ap.add_argument("--label", default="baseline")
    ap.add_argument("--engine-env", action="append", default=[], metavar="KEY=VALUE",
                    help="an environment variable both instruments run with (repeatable)")
    ap.add_argument("--lights", type=lambda s: s.upper().split(","))
    ap.add_argument("--framings", type=lambda s: s.upper().split(","))
    ap.add_argument("--complexions", type=lambda s: s.upper().split(","))
    ap.add_argument("--force", action="store_true", help="redraw shots that exist")
    ap.add_argument("--dry-run", action="store_true", help="print the commands, draw nothing")
    ap.add_argument("--stale-ok", action="store_true",
                    help="draw with binaries older than the engine or adapter sources")
    args = ap.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9_.-]+", args.label):
        die(f"--label {args.label!r}: letters, digits, '.', '_' and '-' only")
    shots(args)  # an unknown filter name stops here, before any work
    if args.build and args.dry_run:
        die("--dry-run does not build: run --build on its own")
    if args.build:
        try:
            build(MATRIX / "logs")
        except Interrupted as e:
            die(f"interrupted ({e}); Overlands' Cargo.lock was restored", 130)
        if not (args.prepare or args.passes or args.lit or args.sheets):
            return
    steps = [s for s in ("prepare", "passes", "lit", "sheets") if getattr(args, s)]
    if not steps:
        steps = ["prepare", "passes", "lit", "sheets"]
    for b in (OVERLANDS_BIN, ENGINE_BIN):
        if not b.exists():
            die(f"{b} is missing: run --build first")
    stale = stale_sources()
    if stale and not (args.stale_ok or args.dry_run) and ("passes" in steps or "lit" in steps):
        die(f"the binaries are stale, built from other sources than {', '.join(stale)} hold now: "
            "run --build, or pass --stale-ok")
    out = MATRIX / args.label
    if not args.dry_run:
        out.mkdir(parents=True, exist_ok=True)
        held = open(out / ".lock", "w")  # open until the process ends
        try:
            fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            die(f"another skin-matrix run is using {out}")
    manifest = load_manifest(out)
    plan = plan_matrix(args.dry_run)
    bins = current_binaries()
    if not args.dry_run:
        prepare(out, plan)
        manifest.update(describe(plan, args.label, args, bins))
        write_manifest(out, manifest)
        write_json(out / "setup" / "terrain-report.json", plan["terrain_report"])
    if "passes" in steps:
        run_passes(out, manifest, args, bins)
    drawn = True
    if "lit" in steps:
        drawn = run_lit(out, plan, manifest, args, bins)
        if not args.dry_run:
            write_manifest(out, manifest)
    if "sheets" in steps and not args.dry_run:
        measure_faces(out, plan, manifest)
        manifest["sheets"] = make_sheets(out, plan, args.label, manifest)
        write_manifest(out, manifest)
    if not args.dry_run:
        log(f"manifest: {out / 'manifest.json'}")
    if not drawn:
        sys.exit(3)


if __name__ == "__main__":
    main()
