#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Protected-path checker (E0.2).

Decides whether a change gets the light review or the heavy review, by the
rules M1 to M11 in .github/protected-paths (E0.1-12, E0.1-14, E0.2-2). Every path is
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
output), 1 when a grade was computed but M11 bans the change (it writes a
tree entry that is not a regular file, such as a symlink or a submodule, or
writes a .gitmodules or .gitattributes file: protected, and the check fails
until the owner grants an exception), 2 on any error. An error means the change is treated as protected and the check
fails (fail closed).

What is checked (the file's "Notes for E0.2"):
  - Paths: `git diff -z --name-only --no-renames` (M7) for every commit in
    the range against each of its parents, plus the net diff. A path seen in
    any of them is checked, so a file added and removed again inside the
    range is still graded.
  - Per path: M6 (printable ASCII), M4 (mode 100644 or absent, in the old and
    the new tree of every diff it appears in), M5 (no symlink in any tree
    checked points at it or at a folder above it), M8 (agent instruction
    names), M3 + M1/M2 (case-folded whole-path full match against the safe
    list), M9 (research note names, case-sensitive), then M10 (no agent
    instruction file, file under a dot folder or non-Markdown file in any
    tree checked names it, as one run or as separate runs joined in code;
    a file a symlink resolves to counts as a tool file too).
  - Whole change: M11, an allow-list of tree entry types (check 3 of fix 3,
    B1). In every diff of the range, every entry the change writes must be
    a regular file (100644 or 100755); folders (040000) hold only such
    entries. Any other mode (120000 symlink, 160000 submodule, anything
    else) is banned, and so is writing a file named .gitmodules or
    .gitattributes (any folder, any case): both make git put content in
    the checkout that the git objects checked here do not hold. In any tree
    checked, a submodule or other foreign entry, or a .gitmodules or
    .gitattributes file, already there makes every path protected (fail
    closed: its content cannot be read). Symlinks already there keep M5 and
    M10's second layer.
  - Trees checked for M5 and M10: every new tree of the range and the base
    tip, which lands with the change. A grade holds only against the base
    it was computed for: re-grade when the base moves.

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
MODE_EXEC = "100755"
MODE_SYMLINK = "120000"
MODE_TREE = "040000"
# M11: the only tree entry modes allowed (check 3 of fix 3, B1). An
# allow-list, so a mode git adds later is banned too.
M11_FILE_MODES = (MODE_REGULAR, MODE_EXEC)
M11_TREE_MODES = M11_FILE_MODES + (MODE_TREE,)
# M11: files that make git fetch or rewrite content from outside the tree
# objects: .gitmodules (submodules, git clone --recurse-submodules) and
# .gitattributes (filter drivers such as Git LFS replace a file's content
# on checkout). Matched on the last path part, folded to lower case.
M11_FILES = (".gitmodules", ".gitattributes")

MAX_LINK_STEPS = 64

M11_ERROR = (
    "this change writes a tree entry that is not a regular file or a folder "
    "(a symlink 120000, a submodule 160000 or any other git mode), or writes a "
    ".gitmodules or .gitattributes file. Only modes 100644, 100755 and 040000 "
    "are allowed; symlinks, submodules, .gitmodules and .gitattributes are "
    "banned in this repo (rule M11 in .github/protected-paths). Replace the "
    "entry with a regular file, or ask the owner for an exception "
    "(docs/owner-queue.md or an owner-needed issue) before merging. Banned: "
)


M11_SHORT_NAMES = re.compile(r"(gitmod|gitatt)~[0-9]+")


def m11_file(path: bytes) -> bool:
    """M11: the path's last part, folded, is .gitmodules or .gitattributes,
    also with trailing dots or spaces (Windows drops them) or as a Windows
    8.3 short name (gitmod~1, gitatt~1), which a checkout may open as the
    long name."""
    name = path.rsplit(b"/", 1)[-1].decode("latin-1").lower().rstrip(". ")
    return name in M11_FILES or bool(M11_SHORT_NAMES.fullmatch(name))


def m11_reason(path: bytes, old: tuple[str, str] | None, new: tuple[str, str] | None) -> str | None:
    """M11 for one path in one diff: why the change may not write it, or None."""
    if any(b > 0x7F for b in path):
        # Check 4 of PR #10: look-alike letters (U+017F, U+212A, fullwidth,
        # zero-width joiners) can name a protected file on a case-folding
        # checkout while a byte comparison misses it. Refuse the class:
        # no path in a change may hold a non-ASCII byte, removals included.
        return f"M11: the path {show(path)!r} holds a non-ASCII byte; non-ASCII paths are refused"
    if new is None:
        return None  # removing an entry is allowed
    if m11_file(path):
        return f"M11: the change writes {show(path.rsplit(b'/', 1)[-1])!r}, which M11 bans"
    if new[0] not in M11_FILE_MODES:
        return (f"M11: the change writes mode {new[0]} (only {', '.join(M11_TREE_MODES)} "
                "are allowed; symlinks and submodules are banned)")
    return None


def m11_foreign(git: "Git", tree: str) -> list[str]:
    """M11 for a tree checked: entries whose content the checker cannot read
    (any mode outside the allow-list but a symlink, which M5 and M10's second
    layer handle) and .gitmodules / .gitattributes files."""
    out = []
    for path, (mode, _oid) in sorted(git.tree(tree).items()):
        if mode not in M11_TREE_MODES and mode != MODE_SYMLINK:
            out.append(f"M11: {show(path)!r} has mode {mode} in a tree checked; its content cannot be read")
        elif mode != MODE_TREE and m11_file(path):
            out.append(f"M11: a tree checked holds {show(path)!r}; it can bring content from outside the tree")
    return out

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
    "the D-048 review (research notes; agent review and red team with crypto "
    "expertise from a Claude Skill or a crypto red-team agent; Tamarin or "
    "ProVerif models; spec published for outside comment)"
)
# Owner, HAG-82: "Yes, treat skill changes as high-risk". A change under this
# folder (compared without regard to ASCII case, like the safe list) gets the
# star gates whatever the plan says about the task.
STAR_PATH_PREFIX = b".claude/skills/crypto-redteam/"


def star_paths(paths: list[bytes]) -> list[str]:
    """Paths of the change that need the star gates on their own (HAG-82).

    Works on the raw path bytes, never on show() output. Any path with a byte
    outside printable ASCII fails closed: it needs the star gates, because a
    look-alike letter may name the skill folder on a case-folding checkout.
    """
    out = []
    for p in paths:
        if any(not (0x20 <= b <= 0x7E) for b in p) or p.lower().startswith(STAR_PATH_PREFIX):
            out.append(show(p))
    return out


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


def _resolve(start: list[str], target: str, folded_entries: dict[str, str],
             links: dict[str, bytes]) -> tuple[list[str] | None, str | None]:
    """Resolve `target` from the folder `start` as the OS does (M5).

    One part at a time: a part that is a symlink is replaced by its own
    target before the next part is read, so a `..` after a symlinked folder
    climbs out of the folder the link points at, not out of the link's
    folder (review 2, B1). `start` is a real folder of the tree. Returns
    (parts, None) or (None, why it failed).
    """
    stack = list(start)
    pending = [p for p in reversed(target.split("/"))]  # pop() takes the next part
    steps = 0
    while pending:
        part = pending.pop()
        if part in ("", "."):
            continue
        if part == "..":
            if not stack:
                return None, "leaves the repo"
            stack.pop()  # stack is fully resolved, so this is what the OS does
            continue
        stack.append(part)
        here = "/".join(stack)
        mode = folded_entries.get(here)
        if mode is None:
            return None, "points at a path that does not exist"
        if mode == MODE_SYMLINK:
            steps += 1
            if steps > MAX_LINK_STEPS:
                return None, "loops"
            raw = links[here]
            inner = raw.decode("ascii", "replace").lower()
            if not raw or not is_printable_ascii(raw) or inner.startswith("/"):
                return None, "chains to an empty, absolute or non-ASCII target"
            stack.pop()
            pending.extend(reversed(inner.split("/")))
            continue
        if mode != MODE_TREE and pending:
            return None, "runs through a file"
    return stack, None


def symlink_targets(git: Git, tree: str, out: LinkTargets) -> None:
    """Add to `out` what every symlink in `tree` points at (M5).

    Targets are resolved relative to the folder holding the link, one part
    at a time as the OS does (`.`, `..` and symlinked folders in order),
    chains followed to the end, and compared without regard to case (M3;
    macOS file systems are case-insensitive). An absolute target, one that
    leaves the repo, loops, points at the repo root, is not printable ASCII,
    does not exist in the tree, or runs through a file, poisons the whole
    change (fail closed).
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
        parts, failed = _resolve(link.split("/")[:-1], target, folded_entries, links)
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
# M10: a safe file that a tool file points at (owner answer E0.2-2, "Add the
# rule"; review 2, S4: READMEs too, e.g. include_str! doctests).

# Files that name safe paths because naming them is their job: the list
# itself, the checker and its tests. Each is protected (tools/, .github/).
M10_EXEMPT = (LIST_PATH, "tools/protected_paths.py", "tools/test_protected_paths.py")
M10_TOKEN = re.compile(rb"[A-Za-z0-9._/-]+")
# Escaped separators read as "/" before tokenising (automated security
# review of fix 1): JSON/TOML/YAML "\/", "\u002f", "\x2f", URL "%2f",
# and a backslash used as a Windows separator. The file is read both as
# written and unescaped, and either reading counts (fail closed).
M10_SEPARATORS = re.compile(rb"\\u002f|\\x2f|%2f|\\/|\\+", re.IGNORECASE)


def _unescape(data: bytes) -> bytes:
    return M10_SEPARATORS.sub(b"/", data)


def is_link_target(path: bytes, links: LinkTargets | None) -> bool:
    """M10 second layer (check 2 of fix 2, B1): the path is, or sits under,
    what a symlink in a tree checked resolves to. A tool reads its rules at
    the link's path (.kiro/steering/x.md), so the file behind it is a rules
    file whatever its own name says."""
    if links is None or not is_printable_ascii(path):
        return False
    folded = path.decode("ascii").lower()
    return any(folded == t or folded.startswith(t + "/") for t in links.targets)


def is_pointer_file(path: bytes, mode: str) -> bool:
    """M10: an agent instruction file (M8), any file under a folder whose
    name starts with "." (check 1 of fix 1, B1: agent tools keep their rules
    in their own dot folders, such as .clinerules/, .kiro/steering/,
    .roo/rules/, .amazonq/rules/, .continue/rules/ and .junie/, and new
    tools add new ones; fail closed instead of listing them), or any file
    that is not a regular Markdown file (configs, manifests, code, scripts,
    workflows)."""
    if mode not in M11_FILE_MODES:
        return False  # symlinks are M5; folders hold no text; submodules are M11
    folded = path.decode("latin-1").lower()
    if folded in M10_EXEMPT:
        return False
    if not is_printable_ascii(path):
        return True  # fail closed
    if any(part.startswith(".") for part in folded.split("/")[:-1]):
        return True
    return bool(m8_reason(folded)) or not folded.endswith(".md") or mode != MODE_REGULAR


def _token_names(token: str, ref_dir: list[str], target: str, existing: set[str], bare: bool = False) -> bool:
    """M10: does one path-like run of characters name `target` (folded)?

    It does if, as written or with `.md` added, it resolves to the target
    from the pointer file's folder or from the repo root. A run that resolves
    to no file of the tree (a URL, a path from another root) names the
    target also when it ends with "/" and the target (fail closed), and
    any run whose last two parts are the target's last two parts does.
    With `bare` (research notes, whose names are unique in their one
    folder), a run whose last part is the target's file name does too: a
    tool may find it on a search path (fail closed).
    """
    t = token.rstrip(".")
    if not t:
        return False
    # `.md` is added only to a run with a folder in it (review 2, N1:
    # "read docs/research/x"); a bare word such as `readme` is no path.
    variants = [t] if t.endswith(".md") or "/" not in t else [t, t + ".md"]
    for v in variants:
        if v == target:
            return True
        starts = [[]] if v.startswith("/") else [ref_dir, []]
        resolved = [_normalise(start, v) for start in starts]
        hits = ["/".join(r) for r in resolved if r is not None]
        if target in hits:
            return True
        if v.endswith("/" + target) and not any(h in existing for h in hits):
            return True
        # A tool may resolve from another folder than ours (its own working
        # folder, a search path). Fail closed: a reference whose last two
        # parts equal the target's last two parts names it, wherever it
        # resolves ("research/x.md", "core/readme.md").
        tparts = target.split("/")
        vparts = [x for x in v.split("/") if x not in ("", ".")]
        if len(tparts) >= 2 and len(vparts) >= 2 and vparts[-2:] == tparts[-2:]:
            return True
        if bare and vparts and vparts[-1] == tparts[-1]:
            return True
    return False


# How close the runs of a path built in code must sit to count as naming it
# (S1). Farther apart, they only warn.
M10_JOIN_WINDOW = 80


def _bare_part(t: str) -> str:
    """A run as a bare path part: leading "./" and "/", trailing "/" and
    "." removed (`"core/"`, `./core`, `"README.md".`)."""
    while t.startswith("./"):
        t = t[2:]
    return t.strip("/").rstrip(".").rstrip("/")


def _joined_names(runs: dict[str, list[int]], target: str) -> str | None:
    """M10 (check 1 of fix 1, S1): does a pointer build `target` (folded,
    with a folder) from separate runs, as `Path("core") / "README.md"` or
    os.path.join("sdk", "flutter", "README.md") do? `runs` maps each run,
    as a bare part, to where it starts. The file name must be a whole run,
    and the folder a whole run or each of its parts one. "near" when each
    folder part sits within M10_JOIN_WINDOW bytes of one file-name run
    (graded: names it); "far" when they all occur but not that close
    (a warning); None otherwise."""
    tparts = target.split("/")
    if len(tparts) < 2 or tparts[-1] not in runs:
        return None
    folder = "/".join(tparts[:-1])
    groups = [[folder]] + ([tparts[:-1]] if len(tparts) > 2 else [])
    found = None
    for group in groups:
        if not all(x in runs for x in group):
            continue
        found = "far"
        for at in runs[tparts[-1]]:
            if all(any(abs(q - at) <= M10_JOIN_WINDOW for q in runs[x]) for x in group):
                return "near"
    return found


def pointer_scan(git: Git, trees: list[str], safe: list[str],
                 links: LinkTargets | None = None) -> tuple[dict[str, list[str]], list[str]]:
    """M10 over every tree checked. Returns (safe path -> pointer files that
    name it, warnings). A warning is a pointer file that holds the file's
    name or stem but no reference that resolves to it: shown, not graded."""
    named: dict[str, list[str]] = {}
    loose: dict[str, set[str]] = {}
    stems = {}
    for p in safe:
        name = p.lower().rsplit("/", 1)[-1]
        stems[p] = name[:-3] if name.endswith(".md") else name
    # What a loose mention must hold to warn: a research note's stem (its
    # name is its own), or a README's folder and stem ("core/readme"),
    # because every README shares the stem "readme".
    keys = {
        p: stems[p] if M9_REGEX.fullmatch(p.lower()) else p.lower()[:-3] if p.lower().endswith(".md") else p.lower()
        for p in safe
    }
    if not safe:
        return named, []
    args = ["grep", "-z", "-l", "-i", "-F"]
    for st in sorted(set(stems.values())):
        args += ["-e", st]
    for tree in trees:
        proc = subprocess.run(["git", "-C", git.repo, *args, tree, "--"], capture_output=True)
        if proc.returncode not in (0, 1):
            raise CheckError(f"git grep failed: {proc.stderr.decode('utf-8', 'replace').strip()}")
        entries = git.tree(tree)
        existing = {e.decode("latin-1").lower() for e in entries}
        for rec in proc.stdout.split(b"\0"):
            if not rec:
                continue
            ref = rec.split(b":", 1)[1] if b":" in rec else rec
            mode, oid = entries.get(ref, (None, None))
            if mode is None or mode not in M11_FILE_MODES:
                continue
            if not is_pointer_file(ref, mode) and not (
                is_link_target(ref, links) and ref.decode("latin-1").lower() not in M10_EXEMPT
            ):
                continue
            ref_text = show(ref)
            ref_dir = ref.decode("latin-1").lower().split("/")[:-1]
            raw = git.blob(oid)
            data = raw + b"\n" + _unescape(raw)  # both readings: a "\n" after a path is no separator
            low = data.lower()
            tokens = set()
            runs: dict[str, list[int]] = {}
            # Positions per reading: the second starts far past the first,
            # so the end of one never sits "near" the start of the other.
            for shift, reading in ((0, raw), (len(raw) + 2 * M10_JOIN_WINDOW + 1, _unescape(raw))):
                for m in M10_TOKEN.finditer(reading):
                    t = m.group(0).decode("ascii").lower()
                    tokens.add(t)
                    runs.setdefault(_bare_part(t), []).append(shift + m.start())
            for p in safe:
                target = p.lower()
                if stems[p].encode() not in low:
                    continue
                bare = bool(M9_REGEX.fullmatch(target))
                joined = _joined_names(runs, target)
                if joined == "near" or any(_token_names(t, ref_dir, target, existing, bare) for t in tokens):
                    lst = named.setdefault(p, [])
                    if ref_text not in lst:
                        lst.append(ref_text)
                elif joined or keys[p].encode() in low:
                    loose.setdefault(p, set()).add(ref_text)
    warnings = []
    for p in sorted(loose):
        for ref in sorted(loose[p] - set(named.get(p, []))):
            if p in named:
                continue
            warnings.append(
                f"{p!r} is mentioned by {ref!r} (an agent instruction file, a file in a dot "
                "folder or a non-Markdown file) without a path that resolves to it: a tool may still read it; review "
                "the change as protected if it does"
            )
    return named, warnings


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

    # Every tree checked: each new tree of the range, plus the base tip,
    # which holds what main gained since the merge-base and lands with the
    # change (review 2, B2; red team 2, B1).
    trees = sorted({new for _, new in pairs} | {git.tree_of(base_c)})
    links = LinkTargets()
    for tree in trees:
        symlink_targets(git, tree, links)
    foreign: list[str] = []
    for tree in trees:
        for f in m11_foreign(git, tree):
            if f not in foreign:
                foreign.append(f)
    links.poison.extend(foreign)

    results = []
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
            reasons.append("M5/M11: a symlink or an entry the checker cannot read protects every path (see poison)")
        if not patterns:
            reasons.append("the safe list is empty (fail closed)")
        results.append({"path": show(path), "safe": not reasons, "reasons": reasons})

    # M10 runs last, on the paths every other rule found safe.
    named, warnings = pointer_scan(git, trees, [r["path"] for r in results if r["safe"]], links)
    for r in results:
        for ref in named.get(r["path"], []):
            r["reasons"].append(f"M10: named by {ref!r} (an agent instruction file, a file in a dot folder, a non-Markdown file or a symlink target)")
            r["safe"] = False

    # M11: an allow-list of tree entry types (check 3 of fix 3, B1; it
    # replaces check 2 of fix 2's symlink-only ban). In every diff of the
    # range, an entry the change writes (added, edited or with its mode
    # changed) must be a regular file, and must not be .gitmodules or
    # .gitattributes. Removing an entry is allowed.
    banned: list[str] = []
    ban_reason: dict[str, str] = {}
    for path in sorted(seen):
        for old, new in seen[path]:
            why = m11_reason(path, git.tree(old).get(path), git.tree(new).get(path))
            if why:
                banned.append(show(path))
                ban_reason[show(path)] = why
                break
    for r in results:
        if r["path"] in banned:
            r["reasons"].append(ban_reason[r["path"]])
            r["safe"] = False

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
        "banned": banned,
        "paths": results,
        "warnings": warnings,
        "review_gates": REVIEW_GATES[grade],
        "star_gates": STAR_GATES,
        "star_paths": star_paths(sorted(seen)),
    }


def md_code(s: str) -> str:
    return "`" + s.replace("`", "\\x60") + "`"


def render_text(r: dict) -> str:
    lines = [f"grade: {r['grade']}"]
    lines += [f"  why: {w}" for w in r["why"]]
    lines.append(f"  range: {r['merge_base'][:16]}..{r['head'][:16]}; safe list from {r['list_rev'][:16]}")
    for p in r["poison"]:
        lines.append(f"  poison: {p}")
    for p in r["banned"]:
        lines.append(f"  banned (M11): {p}")
    for p in r["paths"]:
        mark = "safe     " if p["safe"] else "protected"
        lines.append(f"  - {mark} {p['path']}")
        for reason in p["reasons"]:
            lines.append(f"      {reason}")
    for w in r["warnings"]:
        lines.append(f"  warning: {w}")
    lines.append("  review gates: " + "; ".join(r["review_gates"]))
    lines.append("  also: " + r["star_gates"])
    if r["star_paths"]:
        lines.append("  star gates REQUIRED (HAG-82, crypto red-team skill changed): " + ", ".join(r["star_paths"]))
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
    if r["star_paths"]:
        out += ["", "**Star gates required:** the change touches the crypto red-team skill (owner, HAG-82: \"Yes, treat skill changes as high-risk\"):", ""]
        out += [f"- {md_code(p)}" for p in r["star_paths"]]
    if r["banned"]:
        out += ["", "**Entries M11 bans: not a regular file (symlink, submodule, other mode), or .gitmodules / .gitattributes (the check fails; ask the owner for an exception):**", ""]
        out += [f"- {md_code(p)}" for p in r["banned"]]
    if r["poison"]:
        out += ["", "**Symlinks or unreadable entries that protect the whole change (M5, M11):**", ""]
        out += [f"- {md_code(p)}" for p in r["poison"]]
    if r["warnings"]:
        out += ["", "**Warnings (do not change the grade):**", ""]
        out += [f"- {md_code(w)}" for w in r["warnings"]]
    out += ["", "| path | grade | reasons |", "|---|---|---|"]
    for p in r["paths"]:
        reasons = "; ".join(p["reasons"]).replace("|", "\\|") or "passes M1-M11"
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
    if result["banned"]:
        print("protected-path check FAILED (M11): " + M11_ERROR + ", ".join(result["banned"]), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
