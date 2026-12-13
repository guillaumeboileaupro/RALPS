"""Reject minified or excessively long source lines; never rewrite files."""
import argparse
import pathlib
import subprocess
import sys

EXTENSIONS = {".html", ".htm", ".js", ".mjs", ".cjs", ".ts", ".tsx",
              ".jsx", ".css", ".scss", ".rs", ".py", ".cu", ".cuh",
              ".c", ".cpp", ".h", ".sh"}
LIMIT = 120

def violations(path, source):
    return [f"{path}:{i}: line length {len(line)} exceeds {LIMIT}"
            for i, line in enumerate(source.splitlines(), 1)
            if len(line) > LIMIT]

def git(*args):
    return subprocess.check_output(["git", *args])

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--staged", action="store_true")
    args = parser.parse_args()
    command = ["diff", "--cached", "--name-only", "--diff-filter=ACMR", "-z"]
    if not args.staged:
        command = ["ls-files", "-z"]
    errors = []
    for raw in git(*command).split(b"\0"):
        if not raw:
            continue
        path = raw.decode("utf-8")
        if pathlib.Path(path).suffix.lower() not in EXTENSIONS:
            continue
        data = git("show", ":" + path) if args.staged else pathlib.Path(path).read_bytes()
        errors.extend(violations(path, data.decode("utf-8")))
    for error in errors:
        print(error, file=sys.stderr)
    return int(bool(errors))

if __name__ == "__main__":
    sys.exit(main())
