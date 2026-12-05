#!/usr/bin/env python3
"""bench/bench.xtl's result lines and an environment (xetal-gfx bench
--environment) as one bench JSON file (schema 1, as xetal-gfx bench
writes it) on stdout.

Usage: scripts/bench-xtl-json.py ENVIRONMENT.json BENCH.out
A result line: result CASE FRAMES MS_A_FRAME DRAW_CALLS BYTES"""

import json
import sys


def entry(fields):
    case, frames, ms, draws, size = fields
    _, count, rows = case.split("-")
    ms = float(ms)
    return {
        "case": case,
        "scene": "instancing",
        "count": int(count),
        "rows": rows,
        "frames": int(frames),
        "fps": 1000.0 / ms,
        "mean_ms": ms,
        # bench.xtl times frames together: no percentiles
        "p50_ms": None,
        "p99_ms": None,
        "low_1pct_fps": None,
        "draw_calls_per_frame": float(draws),
        "bytes_uploaded_per_frame": float(size),
    }


def main():
    environment_file, lines_file = sys.argv[1:3]
    with open(environment_file) as f:
        environment = json.load(f)
    with open(lines_file) as f:
        results = [entry(line.split()[1:]) for line in f if line.startswith("result ")]
    if not results:
        sys.exit("bench-xtl-json: no result lines in " + lines_file)
    print(json.dumps({"schema": 1, "environment": environment, "results": results}, indent=2))


if __name__ == "__main__":
    main()
