#!/usr/bin/env python3
"""Reads a run's log (victory-*-run.log) and tells how even the frames were.

Usage: frames.py [--skip S] [--below F] LOG [LOG...]
       frames.py --latest [N]     the newest N run logs (default 1)
       frames.py --play [N]       the newest N runs that were not --bench runs
                                  (a play session; copies them to SAVE first)

From the log's "stats: frame fps=" lines (a 5-second average each) and its
"long frame ms=" lines (every frame of 50 ms or more): how many 5 s windows
fell below 25 (or --below), how many frames took 50/100/250 ms or more per
minute, the worst ones, a per-minute timeline, and what went wrong (errors,
crash lines). The first --skip seconds after the first picture (default 30:
the load) are left out. Also the settings the run started with, from the
master log of the same start.
"""
import glob
import os
import re
import shutil
import sys
from datetime import datetime, timezone

LOGS = os.path.expanduser("~/.local/share/leonuesen/logs")
# The launcher keeps only the last 15 master logs: a play session's are copied
# here before they are read, so later bench runs cannot drop them.
SAVE = os.path.expanduser("~/.local/share/leonuesen/play-logs")
TS = re.compile(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d+)Z")
FPS = re.compile(r"stats: frame fps=([\d.]+) frame_ms=([\d.]+).*?draws=([\d.]+)")
LONG = re.compile(r"long frame ms=([\d.]+) preparing_ms=([\d.]+) gpu_wait_ms=([\d.]+) copy_ms=([\d.]+) copy_mb=([\d.]+) texture_ms=([\d.]+) texture_mb=([\d.]+)")
BAD = re.compile(r"unhandled exception|panicked|DEVICE_LOST|device lost|VK_ERROR|fatal|out of memory", re.I)
SETTINGS = re.compile(r"^\[\S+\] (quality: |graphics preset: \w+ \(|card profile|profile rdna|profile: series|Lossless Scaling FG|preset: (potato|low|medium|high|ultra) )")


def when(line):
    m = TS.match(line)
    return datetime.fromisoformat(m.group(1)[:26]).replace(tzinfo=timezone.utc).astimezone() if m else None


def master_for(run):
    # victory-<date>-<time>-<pid>-run.log  ->  master-*-<pid>.log
    pid = os.path.basename(run).split("-")[3]
    m = glob.glob(os.path.join(LOGS, f"master-*-{pid}.log"))
    return m[0] if m else None


def one(path, skip, below):
    wins, longs, bad, errors = [], [], [], 0
    with open(path, errors="replace") as f:
        for line in f:
            t = when(line)
            if t is None:
                continue
            m = FPS.search(line)
            if m:
                wins.append((t, float(m.group(1)), float(m.group(3))))
                continue
            m = LONG.search(line)
            if m:
                longs.append((t, *map(float, m.groups())))
                continue
            if " ERROR " in line:
                errors += 1
            if BAD.search(line) and len(bad) < 12:
                bad.append(line.strip()[:220])
    print(f"== {os.path.basename(path)}")
    mp = master_for(path)
    if mp:
        seen = set()
        for line in open(mp, errors="replace"):
            if SETTINGS.search(line) and len(seen) < 10:
                s = re.sub(r"^\[\S+\] ", "", line.strip())[:160]
                if s not in seen:
                    seen.add(s)
                    print("   ", s)
    first = next((t for t, fps, _ in wins if fps >= 10), None)
    if first is None:
        print("   no picture (no 5 s window of 10 fps or more)")
        return
    start = first.timestamp() + skip
    w = [(t, fps, d) for t, fps, d in wins if t.timestamp() >= start]
    lg = [x for x in longs if x[0].timestamp() >= start]
    if not w:
        print("   too short after the skip")
        return
    mins = (w[-1][0].timestamp() - start) / 60 or 1
    fps = sorted(x[1] for x in w)
    n = len(fps)
    lowc = sum(1 for x in fps if x < below)
    print(f"   {mins:.1f} min counted ({skip} s after the first picture left out), {n} windows of 5 s")
    print(f"   fps 5 s windows: median {fps[n // 2]:.1f}, lowest {fps[0]:.1f}, highest {fps[-1]:.1f}; "
          f"below {below:g}: {lowc} ({100 * lowc / n:.0f} %), below 20: {sum(1 for x in fps if x < 20)}")
    for lim in (50, 100, 250):
        c = sum(1 for x in lg if x[1] >= lim)
        print(f"   frames >= {lim} ms: {c} ({c / mins:.1f}/min)")
    if lg:
        worst = sorted(lg, key=lambda x: -x[1])[:5]
        print("   worst: " + ", ".join(
            f"{x[1]:.0f} ms @{x[0].strftime('%H:%M:%S')} (tex {x[6]:.0f} ms/{x[7]:.0f} MB, copy {x[4]:.0f} ms, wait {x[3]:.0f} ms)"
            for x in worst))
        tex = sum(1 for x in lg if x[6] >= 10 or x[7] >= 20)
        print(f"   long frames with texture loading (>=10 ms or >=20 MB): {tex} of {len(lg)}")
    print("   per minute (clock | fps avg | lowest 5 s | frames >=50 ms | >=100 ms | draws):")
    by = {}
    for t, f_, d in w:
        by.setdefault(int((t.timestamp() - start) // 60), []).append((f_, d))
    lby, hby = {}, {}
    for x in lg:
        k = int((x[0].timestamp() - start) // 60)
        lby[k] = lby.get(k, 0) + 1
        if x[1] >= 100:
            hby[k] = hby.get(k, 0) + 1
    clock = {}
    for t, _, _ in w:
        clock.setdefault(int((t.timestamp() - start) // 60), t.strftime("%H:%M"))
    for k in sorted(by):
        v = by[k]
        print(f"     {clock[k]} | {sum(a for a, _ in v) / len(v):5.1f} | {min(a for a, _ in v):5.1f} | {lby.get(k, 0):3d} | {hby.get(k, 0):3d} | {sum(d for _, d in v) / len(v):6.0f}")
    print(f"   ERROR lines: {errors}")
    for b in bad:
        print("   !", b)


def main(a):
    skip, below, files = 30, 25.0, []
    i = 0
    while i < len(a):
        if a[i] == "--skip":
            skip = int(a[i + 1]); i += 2
        elif a[i] == "--below":
            below = float(a[i + 1]); i += 2
        elif a[i] == "--play":
            n = int(a[i + 1]) if i + 1 < len(a) and a[i + 1].isdigit() else 1
            i += 2 if i + 1 < len(a) and a[i + 1].isdigit() else 1
            play = []
            for r in sorted(glob.glob(os.path.join(LOGS, "victory-*-run.log")), reverse=True):
                m = master_for(r)
                if m and "benchmark:" not in open(m, errors="replace").read():
                    play.append(r)
                if len(play) == n:
                    break
            os.makedirs(SAVE, exist_ok=True)
            for r in reversed(play):
                for f in (r, master_for(r)):
                    dst = os.path.join(SAVE, os.path.basename(f))
                    if not os.path.exists(dst):
                        shutil.copy2(f, dst)
                files.append(r)
            print(f"(play logs kept in {SAVE})" if play else "no play session in the logs (all newer runs were --bench)")
            if not play:
                return 1
        elif a[i] == "--latest":
            n = int(a[i + 1]) if i + 1 < len(a) and a[i + 1].isdigit() else 1
            files += sorted(glob.glob(os.path.join(LOGS, "victory-*-run.log")))[-n:]
            i += 2 if n != 1 or (i + 1 < len(a) and a[i + 1].isdigit()) else 1
        else:
            files.append(a[i]); i += 1
    if not files:
        print(__doc__)
        return 1
    for f in files:
        one(f, skip, below)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
