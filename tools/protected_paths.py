#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Protected-path checker (E0.2).

Decides whether a change gets the light review or the heavy review, by the
rules M1 to M9 in .github/protected-paths (E0.1-12, E0.1-14). Every path is
protected unless it passes every rule; one protected path makes the whole
change protected.

Usage:
    protected_paths.py --base REV --head REV [--list-rev REV]
                       [--repo DIR] [--json FILE] [--summary FILE]

  --base      the branch the change lands on (for a pull request, the base
              branch tip). The range checked is merge-base(base, head)..head.
  --head      the tip of the change.
  --list-rev  the commit the safe list is read from. Default: --base. Never
              the change itself: a change must not grade itself.

Exit status: 0 when a grade was computed (light or protected; read the
output), 2 on any error. An error means the change is treated as protected
and the check fails (fail closed).

What is checked (the file's "Notes for E0.2"):
  - Paths: `git diff -z --name-only --no-renames` (M7) for every commit in
    the range against each of its parents, plus the net diff. A path seen in
    any of them is checked, so a file added and removed again inside the
    range is still graded.
  - Per path: M6 (printable ASCII), M4 (mode 100644 or absent, in the old and
    the new tree of every diff it appears in), M5 (no symlink in any new tree
    of the range points at it or at a folder above it), M8 (agent
    instruction names), M3 + M1/M2 (case-folded whole-path full match against
    the safe list), M9 (research note names, case-sensitive).

Only the Python standard library and git are used. The checker never runs
code from the change: it reads git objects only.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from dataclasses import dataclass, field

LIST_PATH = ".github/protected-paths"

# M8 (a) and (c): file-name prefixes, after folding to lower case.
M8_PREFIXES = (
    "claude", "agents", "agent.", "gemini", "copilot", "cursor", "windsurf",
    "cline", "codex", "qwen", "crush", "grok", "warp",
)
# M8 (b): folder names, after folding to lower case.
M8_FOLDERS = (".claude", ".cursor", ".github", ".codex", ".gemini", ".windsurf", ".vscode")

# M9: the research-note pattern and the name rule (case-sensitive).
M9_PATTERN = "/docs/research/*.md"
M9_NAME = re.compile(r"[a-z0-9]+(-[a-z0-9]+)+\.md")

MODE_REGULAR = "100644"
MODE_SYMLINK = "120000"
MODE_TREE = "040000"

MAX_LINK_STEPS = 64

REVIEW_GATES = {
    "light": [
        "CI green",
        "regression app green on iOS, Android and Web (D-025)",
        "one independent agent review",
    ],
    "protected": [
        "CI green",
        "regression app green on iOS, Android and Web (D-025)",
        "one independent agent review",
        "red-team check (E13)",
        "second independent review",
    ],
}
STAR_GATES = (
    "if the task is marked ★ in docs/implementation-plan.md: at least 3 "
    "independent red-team agents with different attack briefs, and "
    "consultant sign-off"
)


class CheckError(Exception):
    """Any condition under which no grade can be trusted (fail closed)."""


class ParseError(CheckError):
    """The safe list does not follow M2."""


# ---------------------------------------------------------------------------
# Safe list (M1, M2, M3)


def glob_to_regex(pattern: str) -> re.Pattern[str]:
    """Compile one M2 pattern (already folded, leading / removed).

    `*` matches any run of characters except /; `**/` matches zero or more
    whole directories. Everything else is literal. The result is used with
    fullmatch only (M1: the whole path).
    """
    out = []
    i = 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out.append("(?:[^/]*/)*")
            i += 3
        elif pattern.startswith("**", i):
            raise ParseError(f"'**' not followed by '/': {pattern!r}")
        elif pattern[i] == "*":
            out.append("[^/]*")
            i += 1
        else:
            out.append(re.escape(pattern[i]))
            i += 1
    return re.compile("".join(out), re.ASCII | re.DOTALL)


def parse_safe_list(text: str) -> list[tuple[str, re.Pattern[str]]]:
    """Parse .github/protected-paths. Raise ParseError on any M2 violation.

    Returns (original pattern, compiled regex) pairs. An empty result means
    every path is protected (fail closed); the caller handles that.
    """
    patterns = []
    for lineno, raw in enumerate(text.split("\n"), start=1):
        line = raw.strip(" \t\r")
        if not line or line.startswith("#"):
            continue
        where = f"line {lineno}: {line!r}"
        if any(ord(c) < 0x20 or ord(c) > 0x7E for c in line):
            raise ParseError(f"non-printable or non-ASCII character, {where}")
        if not line.startswith("/"):
            raise ParseError(f"pattern must start with '/', {where}")
        if line.endswith("/"):
            raise ParseError(f"pattern must not end with '/', {where}")
        if "!" in line:
            raise ParseError(f"'!' (negation) is not allowed, {where}")
        for bad in ("?", "[", "]", "\\", "{", "}"):
            if bad in line:
                raise ParseError(f"wildcard or escape {bad!r} is not allowed, {where}")
        if "//" in line:
            raise ParseError(f"empty path part, {where}")
        body = line[1:].lower()  # M3: fold the pattern
        patterns.append((line, glob_to_regex(body)))
    return patterns


# ---------------------------------------------------------------------------
# Per-path rules


def is_printable_ascii(data: bytes) -> bool:
    return all(0x20 <= b <= 0x7E for b in data)


def show(data: bytes) -> str:
    """A path for display: printable ASCII kept, every other byte escaped."""
    out = []
    for b in data:
        if 0x20 <= b <= 0x7E and b != 0x5C:
            out.append(chr(b))
        else:
            out.append(f"\\x{b:02x}")
    return "".join(out)


def m8_reason(folded: str) -> str | None:
    parts = folded.split("/")
    name = parts[-1]
    for folder in parts[:-1]:
        if folder in M8_FOLDERS:
            return f"M8(b): folder {folder!r} in path"
    if name.startswith(M8_PREFIXES):
        return f"M8(a): file name {name!r} starts with an agent instruction prefix"
    if name.startswith(".") and name[1:].startswith(M8_PREFIXES):
        return f"M8(c): file name {name!r} without its leading dot starts with an agent instruction prefix"
    return None


M9_REGEX = glob_to_regex(M9_PATTERN[1:])


def path_rule_reasons(path: bytes, patterns) -> list[str]:
    """Rules that need only the path: M6, M8, M3 + M1/M2, M9."""
    if not is_printable_ascii(path):
        return ["M6: path holds a non-ASCII or control byte"]
    text = path.decode("ascii")
    folded = text.lower()
    reasons = []
    m8 = m8_reason(folded)
    if m8:
        reasons.append(m8)
    matched = [orig for orig, rx in patterns if rx.fullmatch(folded)]
    if not matched:
        reasons.append("not on the safe list (M1-M3)")
    if M9_REGEX.fullmatch(folded):
        name = text.rsplit("/", 1)[-1]
        if not M9_NAME.fullmatch(name):
            reasons.append(
                f"M9: research note name {name!r} is not lowercase-hyphenated "
                "(^[a-z0-9]+(-[a-z0-9]+)+\\.md$, as committed)"
            )
    return reasons


# ---------------------------------------------------------------------------
# Git access


class Git:
    def __init__(self, repo: str):
        self.repo = repo
        self._trees: dict[str, dict[bytes, tuple[str, str]]] = {}

    def run(self, *args: str, input: bytes | None = None) -> bytes:
        cmd = ["git", "-C", self.repo, "--literal-pathspecs", "-c", "core.quotePath=true", *args]
        proc = subprocess.run(cmd, input=input, capture_output=True)
        if proc.returncode != 0:
            raise CheckError(
                f"git {' '.join(args)} failed ({proc.returncode}): "
                f"{proc.stderr.decode('utf-8', 'replace').strip()}"
            )
        return proc.stdout

    def rev(self, rev: str) -> str:
        return self.run("rev-parse", "--verify", "--end-of-options", rev + "^{commit}").decode().strip()

    def tree_of(self, commit: str) -> str:
        return self.run("rev-parse", "--verify", commit + "^{tree}").decode().strip()

    def empty_tree(self) -> str:
        return self.run("hash-object", "-t", "tree", "--stdin", input=b"").decode().strip()

    def show_file(self, rev: str, path: str) -> bytes:
        return self.run("show", f"{rev}:{path}")

    def merge_base(self, a: str, b: str) -> str:
        return self.run("merge-base", a, b).decode().strip()

    def commits(self, base: str, head: str) -> list[tuple[str, list[str]]]:
        out = self.run("rev-list", "--parents", f"{base}..{head}").decode().split("\n")
        result = []
        for line in out:
            if line.strip():
                ids = line.split()
                result.append((ids[0], ids[1:]))
        return result

    def changed(self, old: str, new: str) -> list[bytes]:
        """M7: changed paths, renames off, NUL-separated."""
        out = self.run("diff", "-z", "--name-only", "--no-renames", old, new, "--")
        return [p for p in out.split(b"\0") if p]

    def tree(self, tree: str) -> dict[bytes, tuple[str, str]]:
        """Every entry of a tree, recursively, trees included: path -> (mode, object id)."""
        if tree not in self._trees:
            out = self.run("ls-tree", "-r", "-t", "-z", "--full-tree", tree)
            entries = {}
            for rec in out.split(b"\0"):
                if not rec:
                    continue
                meta, _, path = rec.partition(b"\t")
                mode, _type, oid = meta.decode().split()
                entries[path] = (mode, oid)
            self._trees[tree] = entries
        return self._trees[tree]

    def blob(self, oid: str) -> bytes:
        return self.run("cat-file", "blob", oid)


# ---------------------------------------------------------------------------
# M5: symlink targets


@dataclass
class LinkTargets:
    targets: set[str] = field(default_factory=set)  # folded repo paths
    poison: list[str] = field(default_factory=list)  # why everything is protected


def _normalise(base_dir: list[str], target: str) -> list[str] | None:
    stack = list(base_dir)
    for part in target.split("/"):
        if part in ("", "."):
            continue
        if part == "..":
            if not stack:
                return None  # leaves the repo
            stack.pop()
        else:
            stack.append(part)
    return stack


def symlink_targets(git: Git, tree: str, out: LinkTargets) -> None:
    """Add to `out` what every symlink in `tree` points at (M5).

    Targets are resolved relative to the folder holding the link, `.` and
    `..` normalised, chains followed (also through a symlinked folder),
    and compared without regard to case (M3; macOS file systems are
    case-insensitive). An absolute target, one that leaves the repo, loops,
    points at the repo root, is not printable ASCII, does not exist in the
    tree, or runs through a file, poisons the whole change (fail closed).
    """
    entries = git.tree(tree)
    folded_entries: dict[str, str] = {}
    links: dict[str, bytes] = {}  # folded link path -> raw target
    for path, (mode, oid) in entries.items():
        if not is_printable_ascii(path):
            # A link or folder we cannot name safely: M6 handles the path
            # itself; for resolution, fail closed only if it is a link.
            if mode == MODE_SYMLINK:
                out.poison.append(f"M5: symlink with a non-ASCII name {show(path)!r}")
            continue
        f = path.decode("ascii").lower()
        if f in folded_entries and (
            mode == MODE_SYMLINK or folded_entries[f] == MODE_SYMLINK or folded_entries[f] != mode
        ):
            # Two entries whose names differ only in case, one a symlink or
            # of different kinds: a case-insensitive checkout keeps only
            # one, so resolution is ambiguous (fail closed).
            out.poison.append(f"M5: entries whose names differ only in case at {f!r}")
        folded_entries[f] = mode
        if mode == MODE_SYMLINK:
            links[f] = git.blob(oid)

    for link, raw in sorted(links.items()):
        where = f"symlink {link!r}"
        if not raw or not is_printable_ascii(raw):
            out.poison.append(f"M5: {where} has an empty or non-ASCII target")
            continue
        target = raw.decode("ascii").lower()
        if target.startswith("/"):
            out.poison.append(f"M5: {where} has an absolute target")
            continue
        parts = _normalise(link.split("/")[:-1], target)
        if parts is None:
            out.poison.append(f"M5: {where} leaves the repo")
            continue
        steps = 0
        failed = None
        while True:
            steps += 1
            if steps > MAX_LINK_STEPS:
                failed = "loops"
                break
            hop = None
            for i in range(1, len(parts) + 1):
                prefix = "/".join(parts[:i])
                mode = folded_entries.get(prefix)
                if mode == MODE_SYMLINK:
                    hop = i
                    break
                if mode is None:
                    failed = "points at a path that does not exist"
                    break
                if mode != MODE_TREE and i < len(parts):
                    failed = "runs through a file"
                    break
            if failed:
                break
            if hop is None:
                break
            prefix = "/".join(parts[:hop])
            inner = links[prefix].decode("ascii", "replace").lower()
            if not is_printable_ascii(links[prefix]) or inner.startswith("/"):
                failed = "chains to an absolute or non-ASCII target"
                break
            nxt = _normalise(parts[: hop - 1], inner)
            if nxt is None:
                failed = "chains out of the repo"
                break
            parts = nxt + parts[hop:]
        if failed:
            out.poison.append(f"M5: {where} {failed}")
            continue
        if not parts:
            out.poison.append(f"M5: {where} points at the repo root")
            continue
        out.targets.add("/".join(parts))


def link_reason(path: bytes, links: LinkTargets) -> str | None:
    if not is_printable_ascii(path):
        return None  # already protected by M6
    folded = path.decode("ascii").lower()
    for t in links.targets:
        if folded == t or folded.startswith(t + "/"):
            return f"M5: a symlink points at {t!r}"
    return None


# ---------------------------------------------------------------------------
# Residual from check 6 (docs/reviews/e0.1-protect-by-default/6-check.md):
# a protected file (an agent instruction file, a tool config) that points a
# tool at a research note. Reported as a warning; it does not change the
# grade, because M1 to M9 do not make it a rule (owner question E0.2-2).


def pointer_warnings(git: Git, head: str, notes: list[str]) -> list[str]:
    warnings = []
    for note in notes:
        name = note.rsplit("/", 1)[-1]
        proc = subprocess.run(
            ["git", "-C", git.repo, "grep", "-z", "-l", "-i", "-F", "-e", name, head, "--"],
            capture_output=True,
        )
        if proc.returncode not in (0, 1):
            raise CheckError(f"git grep failed: {proc.stderr.decode('utf-8', 'replace').strip()}")
        for rec in proc.stdout.split(b"\0"):
            if not rec:
                continue
            ref_path = rec.split(b":", 1)[1] if b":" in rec else rec
            if not is_printable_ascii(ref_path):
                warnings.append(f"{note!r} is named by a file with a non-ASCII path")
                continue
            p = ref_path.decode("ascii")
            folded = p.lower()
            if folded == note.lower() or p == LIST_PATH:
                continue  # the note itself; the safe list's own test notes
            if m8_reason(folded) or not folded.endswith(".md"):
                warnings.append(
                    f"research note {note!r} is named by {p!r} (an agent instruction "
                    "file or a non-Markdown file): a tool may read it; review the note "
                    "as protected"
                )
    return warnings


# ---------------------------------------------------------------------------
# The check


def check(repo: str, base: str, head: str, list_rev: str | None = None) -> dict:
    git = Git(repo)
    base_c = git.rev(base)
    head_c = git.rev(head)
    list_c = git.rev(list_rev) if list_rev else base_c

    try:
        raw_list = git.show_file(list_c, LIST_PATH)
    except CheckError as e:
        raise CheckError(f"cannot read {LIST_PATH} at {list_c}: {e}") from e
    try:
        # Comments may hold any UTF-8 text; patterns must be printable
        # ASCII (checked per pattern in parse_safe_list).
        list_text = raw_list.decode("utf-8")
    except UnicodeDecodeError as e:
        raise ParseError(f"{LIST_PATH} is not UTF-8: {e}") from e
    patterns = parse_safe_list(list_text)

    mb = git.merge_base(base_c, head_c)
    empty = git.empty_tree()

    pairs: list[tuple[str, str]] = [(git.tree_of(mb), git.tree_of(head_c))]
    for commit, parents in git.commits(mb, head_c):
        new = git.tree_of(commit)
        for p in parents or [None]:
            pairs.append((git.tree_of(p) if p else empty, new))

    # path -> list of (old tree, new tree) it changed in
    seen: dict[bytes, list[tuple[str, str]]] = {}
    for old, new in pairs:
        for path in git.changed(old, new):
            seen.setdefault(path, []).append((old, new))

    links = LinkTargets()
    for tree in sorted({new for _, new in pairs}):
        symlink_targets(git, tree, links)

    results = []
    safe_notes = []
    for path in sorted(seen):
        reasons = []
        if not is_printable_ascii(path):
            reasons.append("M6: path holds a non-ASCII or control byte")
        for old, new in seen[path]:
            for label, tree in (("old", old), ("new", new)):
                entry = git.tree(tree).get(path)
                if entry is not None and entry[0] != MODE_REGULAR:
                    r = f"M4: mode {entry[0]} in the {label} tree (only {MODE_REGULAR} is safe)"
                    if r not in reasons:
                        reasons.append(r)
        lr = link_reason(path, links)
        if lr:
            reasons.append(lr)
        for r in path_rule_reasons(path, patterns):
            if r not in reasons:
                reasons.append(r)
        if links.poison:
            reasons.append("M5: the change has a symlink that points at every path (see poison)")
        if not patterns:
            reasons.append("the safe list is empty (fail closed)")
        safe = not reasons
        if safe and M9_REGEX.fullmatch(path.decode("ascii").lower()):
            safe_notes.append(path.decode("ascii"))
        results.append({"path": show(path), "safe": safe, "reasons": reasons})

    if not results:
        grade = "protected"
        why = ["the change touches no path; nothing to grade (fail closed)"]
    else:
        grade = "light" if all(r["safe"] for r in results) else "protected"
        why = []

    return {
        "grade": grade,
        "why": why,
        "base": base_c,
        "head": head_c,
        "merge_base": mb,
        "list_rev": list_c,
        "safe_patterns": [orig for orig, _ in patterns],
        "poison": links.poison,
        "paths": results,
        "warnings": pointer_warnings(git, head_c, safe_notes),
        "review_gates": REVIEW_GATES[grade],
        "star_gates": STAR_GATES,
    }


def md_code(s: str) -> str:
    return "`" + s.replace("`", "\\x60") + "`"


def render_text(r: dict) -> str:
    lines = [f"grade: {r['grade']}"]
    lines += [f"  why: {w}" for w in r["why"]]
    lines.append(f"  range: {r['merge_base'][:16]}..{r['head'][:16]}; safe list from {r['list_rev'][:16]}")
    for p in r["poison"]:
        lines.append(f"  poison: {p}")
    for p in r["paths"]:
        mark = "safe     " if p["safe"] else "protected"
        lines.append(f"  - {mark} {p['path']}")
        for reason in p["reasons"]:
            lines.append(f"      {reason}")
    for w in r["warnings"]:
        lines.append(f"  warning: {w}")
    lines.append("  review gates: " + "; ".join(r["review_gates"]))
    lines.append("  also: " + r["star_gates"])
    return "\n".join(lines)


def render_markdown(r: dict) -> str:
    out = [f"## Protected-path check: **{r['grade']}**", ""]
    for w in r["why"]:
        out.append(f"- {w}")
    out.append(f"Range {md_code(r['merge_base'][:16])}..{md_code(r['head'][:16])}; "
               f"safe list read from {md_code(r['list_rev'][:16])} (the base, never the change).")
    out += ["", "**Review gates that apply:**", ""]
    out += [f"- {g}" for g in r["review_gates"]]
    out.append(f"- {r['star_gates']}")
    if r["poison"]:
        out += ["", "**Symlinks that protect the whole change (M5):**", ""]
        out += [f"- {md_code(p)}" for p in r["poison"]]
    if r["warnings"]:
        out += ["", "**Warnings (do not change the grade):**", ""]
        out += [f"- {md_code(w)}" for w in r["warnings"]]
    out += ["", "| path | grade | reasons |", "|---|---|---|"]
    for p in r["paths"]:
        reasons = "; ".join(p["reasons"]).replace("|", "\\|") or "passes M1-M9"
        out.append(f"| {md_code(p['path'])} | {'safe' if p['safe'] else 'protected'} | {md_code(reasons)} |")
    return "\n".join(out) + "\n"


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--base", required=True)
    ap.add_argument("--head", required=True)
    ap.add_argument("--list-rev")
    ap.add_argument("--repo", default=".")
    ap.add_argument("--json")
    ap.add_argument("--summary")
    args = ap.parse_args(argv)
    try:
        result = check(args.repo, args.base, args.head, args.list_rev)
    except Exception as e:  # fail closed on anything
        print(f"protected-path check ERROR (treat the change as protected): {e}", file=sys.stderr)
        return 2
    print(render_text(result))
    if args.json:
        with open(args.json, "w", encoding="ascii") as f:
            json.dump(result, f, indent=2, ensure_ascii=True)
    if args.summary:
        with open(args.summary, "a", encoding="utf-8") as f:
            f.write(render_markdown(result))
    return 0


if __name__ == "__main__":
    sys.exit(main())
