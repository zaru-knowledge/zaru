#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""SPDX header check (E0.2; owner answers E0.1-3 and E0.1-4, README.md).

Every source file carries an `SPDX-License-Identifier` header that names its
directory's licence: `AGPL-3.0-only` under services/, `Apache-2.0`
everywhere else (red team 2, S4: compare the header with the licence, do not
only check that one exists).

Source file (agent reading, recorded in docs/reviews/e0.2-ci/1-change.md):
a tracked regular or executable file whose extension is in SOURCE_EXTS, or
that starts with `#!`. Any other tracked file that does carry an SPDX line
must also name the right licence.

Usage: spdx_headers.py [--repo DIR]   (checks the files tracked at HEAD)
Exit status: 0 all good, 1 a file fails, 2 error.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys

SOURCE_EXTS = {
    "rs", "dart", "sh", "bash", "py", "js", "mjs", "cjs", "ts", "tsx", "jsx",
    "kt", "kts", "java", "swift", "m", "mm", "c", "h", "cc", "cpp", "hpp",
    "go", "gradle", "circom", "cairo", "sol",
}
HEADER_LINES = 5
SPDX = re.compile(rb"SPDX-License-Identifier:\s*([A-Za-z0-9.+-]+)")


def expected(path: str) -> str:
    return "AGPL-3.0-only" if path.lower().startswith("services/") else "Apache-2.0"


def is_source(path: str, head: bytes) -> bool:
    name = path.rsplit("/", 1)[-1]
    if "." in name.lstrip("."):
        if name.rsplit(".", 1)[-1].lower() in SOURCE_EXTS:
            return True
    return head.startswith(b"#!")


def check_file(path: str, data: bytes) -> str | None:
    head = b"\n".join(data.split(b"\n")[:HEADER_LINES])
    found = SPDX.findall(head)
    want = expected(path)
    if not found:
        if is_source(path, data[:2]):
            return f"no SPDX-License-Identifier in the first {HEADER_LINES} lines (want {want})"
        return None
    got = [f.decode("ascii", "replace") for f in found]
    if got != [want]:
        return f"SPDX-License-Identifier {', '.join(got)}; this directory's licence is {want}"
    return None


def main(argv=None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=".")
    args = ap.parse_args(argv)
    try:
        out = subprocess.run(["git", "-C", args.repo, "ls-tree", "-r", "-z", "--full-tree", "HEAD"],
                             capture_output=True, check=True).stdout
        bad = []
        for rec in out.split(b"\0"):
            if not rec:
                continue
            meta, _, raw = rec.partition(b"\t")
            mode, typ, oid = meta.decode().split()
            if typ != "blob" or mode not in ("100644", "100755"):
                continue
            path = raw.decode("utf-8", "backslashreplace")
            data = subprocess.run(["git", "-C", args.repo, "cat-file", "blob", oid],
                                  capture_output=True, check=True).stdout
            problem = check_file(path, data)
            if problem:
                bad.append(f"  {path!a}: {problem}")
    except Exception as e:
        print(f"spdx check ERROR: {e}", file=sys.stderr)
        return 2
    if bad:
        print("SPDX header check failed:\n" + "\n".join(bad))
        return 1
    print("SPDX header check passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
