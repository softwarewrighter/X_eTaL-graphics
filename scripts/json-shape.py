#!/usr/bin/env python3
"""Print a JSON document's shape with host-specific values dropped, so a
golden pins the schema (keys, types, nesting) and not one machine's GPU.
Every value becomes its type name; arrays show their first element's
shape; the keys named with --keep keep their values (default: schema).
    xetal-gfx info --json | scripts/json-shape.py [--keep KEY ...]
    scripts/json-shape.py --self-test
"""
import json
import sys


def shape(v, keep, key=None):
    if key in keep:
        return v
    if isinstance(v, dict):
        return {k: shape(x, keep, k) for k, x in v.items()}
    if isinstance(v, list):
        return [shape(v[0], keep), "..."] if v else []
    if isinstance(v, bool):
        return "<bool>"
    if isinstance(v, (int, float)):
        return "<number>"
    if v is None:
        return "<null>"
    return "<string>"


def self_test():
    doc = {"schema": 1, "a": [{"n": "x", "b": True, "i": 3}], "e": [], "s": "macos"}
    want = {"schema": 1, "a": [{"n": "<string>", "b": "<bool>", "i": "<number>"}, "..."], "e": [], "s": "<string>"}
    got = shape(doc, {"schema"})
    assert got == want, got
    print("json-shape: self-test ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    keep = {"schema"}
    if len(argv) > 2 and argv[1] == "--keep":
        keep = set(argv[2:])
    print(json.dumps(shape(json.load(sys.stdin), keep), indent=2))


if __name__ == "__main__":
    main(sys.argv)
