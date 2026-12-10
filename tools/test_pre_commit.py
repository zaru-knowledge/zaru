#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Tests for tools/git-hooks/pre-commit, .github/gitleaks.toml and the
secret-scan workflow.
Run: python3 tools/test_pre_commit.py   (needs gitleaks on PATH:
sh tools/install-gitleaks.sh <folder>)

Secrets, local paths and personal emails in this file are built from parts
at run time, so the file itself passes the checks it tests. Each class of
red-team finding (docs/reviews/e0.2-secure-ci/2-redteam.md, 2-review.md)
has its tests here: see 3-fix-report.md for the map.
"""

import bz2
import gzip
import importlib.machinery
import importlib.util
import io
import json
import lzma
import re
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
import zipfile
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
HOOK = os.path.join(HERE, "git-hooks", "pre-commit")
CONFIG = os.path.join(ROOT, ".github", "gitleaks.toml")
SCAN_WORKFLOW = os.path.join(ROOT, ".github", "workflows", "secret-scan.yml")
POLICY_WORKFLOW = os.path.join(ROOT, ".github", "workflows", "policy.yml")

_loader = importlib.machinery.SourceFileLoader("pre_commit_hook", HOOK)
_spec = importlib.util.spec_from_loader("pre_commit_hook", _loader)
hook = importlib.util.module_from_spec(_spec)
_loader.exec_module(hook)

USERS = "Us" + "ers"
HOME = "ho" + "me"
U = "/" + USERS + "/"
H = "/" + HOME + "/"
NAME = "some" + "one"
AT = "@"
PERSONAL = NAME + AT + "gm" + "ail.com"
LOCAL = U + NAME + "/dev/x"
# A GitHub personal access token shape (gitleaks rule github-pat).
FAKE_PAT = "gh" + "p_" + "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3z5A"
SECRET_LINE = "token = " + FAKE_PAT
# The crate-name line gitleaks flagged in the version audit.
LIBCRUX_LINE = ("| `hax-lib` | 0.4.2 | Newest in its semver line; newer line 0.5.0 not "
                "accepted by libcrux-intrinsics, libcrux-ml-kem, libcrux-" + "secrets, "
                "libcrux-sha3. |\n")
# Test-vector lines (card E1.4, PR #9) that gitleaks generic-api-key flags:
# a Wycheproof JSON key field and an RFC 8452 Appendix C key line, both
# published hex test keys. VEC_TOKEN is a real-looking non-hex key value.
VEC_HEX = "dc4dbf811f9509e33a45a8a0743e9391" + "de333f69c56ee4f0fe90ce21c238ee59"
VEC_JSON_LINE = '          "key": "' + VEC_HEX + '",\n'
VEC_RFC_LINE = "   Record encryption key =     b914f4742be9e1d7" + "a2f84addbf96dec3\n"
VEC_TOKEN = "aB3dE5" + "fG7hJ9" + "kL1mN3" + "pQ5rS7" + "tU9vW1" + "xY3z5Aqq"
VEC_TOKEN_LINE = '          "key": "' + VEC_TOKEN + '",\n'
WYCHE = "core/zaru/tests/vectors/wycheproof/aes_gcm_siv_test.json"
RFC8452 = "core/zaru/tests/vectors/rfc8452/appendix-c2-c3.txt"
CAVP = "core/zaru/tests/vectors/nist-cavp/shake256shortmsg.rsp"
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t" + AT + "example.invalid",
           GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t" + AT + "example.invalid",
           GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
for _k in ("GITLEAKS_CONFIG", "GITLEAKS_CONFIG_TOML"):
    ENV.pop(_k, None)


def kinds(text):
    return set(k for k, _ in hook.check_text(text))


# ------------------------------------------------------- class 3: paths

class LocalPaths(unittest.TestCase):
    def test_flags_every_prefix_and_spelling(self):
        # Red team B3 rows, review should-fix 2, S4: any users/home folder
        # after a separator, drive or mount prefix, any preceding
        # character, any case, non-ASCII names.
        win = "C:" + "\\" + USERS + "\\" + NAME + "\\x"
        for text in (LOCAL, "cd " + H + NAME + "/src", "`" + U + "a.b-c_d/`",
                     "file://" + U + NAME + "/x", win,
                     "c:" + "\\\\" + USERS.lower() + "\\\\" + NAME,
                     "D:/" + USERS + "/" + NAME + "/x", '"' + U + NAME + '"',
                     "-I" + U + NAME + "/include", "-L" + H + NAME + "/lib",
                     "CFLAGS=-I" + U + NAME + "/inc",
                     "/mnt/c/" + USERS + "/" + NAME + "/x", "/c/" + USERS + "/" + NAME,
                     "/var" + H + NAME + "/x", "/Volumes/disk" + U + NAME,
                     U.upper() + NAME, U.lower() + NAME, "/" + USERS + "//" + NAME,
                     U + "Jos\u00e9/x", U + "\u5f20\u4f1f/x",
                     "https://khoury.example.edu" + H + "alina/papers/x.pdf",
                     "https://khoury.northeastern.edu" + H + "alina2/x",
                     "see khoury.northeastern.edu" + H + "alina/",
                     "docs" + U + NAME, "../" + HOME + "/" + NAME):
            self.assertIn("local path", kinds(text), text)

    def test_flags_encoded_forms(self):
        for text in ("\\/" + USERS + "\\/" + NAME + "\\/x",
                     "%2F" + USERS + "%2F" + NAME, "%2f" + USERS.lower() + "%2f" + NAME,
                     "%252F" + USERS + "%252F" + NAME,
                     "\\u002f" + USERS + "\\u002f" + NAME,
                     "&#47;" + USERS + "&#x2F;" + NAME,
                     "\uff0f" + USERS + "\uff0f" + NAME):
            self.assertIn("local path", kinds(text), text)

    def test_leaves_placeholders_ids_and_bare_folders(self):
        for text in (U + "<name>/", H + "<name>/", U + "user/x", H + "runner/work",
                     H + "$USER/x", H + "${USER}/x", "C:\\" + USERS + "\\%USERNAME%",
                     "the " + U + " folder", "~/dev/zaru", "GET /users/42/keys",
                     "https://example.org/api" + U + "42/", U + "*/x", H + "./x",
                     "https://khoury.northeastern.edu" + H + "alina/papers/HAIL.pdf",
                     "(`.../edu" + H + "alina/...`)"):
            self.assertNotIn("local path", kinds(text), text)


# ------------------------------------------------------ class 4: emails

class Emails(unittest.TestCase):
    def test_flags_personal_addresses_in_every_form(self):
        # Red team B4, S5 / review nit 4: decoded first; no-reply at a
        # personal domain is not allowed.
        local, domain = NAME, "gm" + "ail.com"
        for text in ("mail me at " + PERSONAL, "<x" + AT + "corp.co.uk>",
                     "a+b" + AT + "sub.domain.io", "noreplyx" + AT + "gmail.com",
                     "noreply" + AT + "my-domain.example.net.au",
                     "no-reply" + AT + "personal.dev",
                     local + "%40" + domain, local + "&#64;" + domain,
                     local + "&#x40;" + domain, local + "\uff20" + domain,
                     local + "\\u0040" + domain, PERSONAL.upper()):
            self.assertIn("email", kinds(text), text)

    def test_allows_github_noreply_listed_and_reserved(self):
        for text in ("1+x" + AT + "users.noreply.github.com",
                     "x" + AT + "users.noreply.github.com",
                     "noreply" + AT + "anthropic.com", "noreply" + AT + "github.com",
                     "t" + AT + "example.invalid", "a" + AT + "example.com",
                     "b" + AT + "mail.example.org", "c" + AT + "host.test",
                     "enc" + AT + "nsa.gov", "crypt" + AT + "bis.doc.gov",
                     "git" + AT + "github.com:zaru-knowledge/zaru",
                     "actions/checkout" + AT + "3d3c42e5aac5ba805825", "pkg" + AT + "1.2.3",
                     "@zaru/core", "x" + AT + "localhost"):
            self.assertNotIn("email", kinds(text), text)


# ------------------------------------------- class 1: normalising bytes

def utf16(text, enc="utf-16-le"):
    return text.encode(enc)


def zipped(name, data, method=zipfile.ZIP_DEFLATED):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", method) as z:
        z.writestr(name, data)
    return buf.getvalue()


def pdf_with(data):
    body = zlib.compress(data)
    return (b"%PDF-1.4\n1 0 obj\n<< /Length " + str(len(body)).encode() +
            b" /Filter /FlateDecode >>\nstream\n" + body + b"\nendstream\nendobj\n%%EOF\n")


class Normalise(unittest.TestCase):
    def found(self, data):
        joined = "\n".join(hook.blob_texts(data))
        return kinds(joined), joined

    def test_decodes_utf16_and_utf32(self):
        text = "x = 1\n" + LOCAL + "\n" + PERSONAL + "\n"
        for data in (utf16(text), utf16(text, "utf-16-be"), b"\xff\xfe" + utf16(text),
                     b"\xfe\xff" + utf16(text, "utf-16-be"), b"\x01" + utf16(text),
                     text.encode("utf-32-le"), b"\x00\x00\xfe\xff" + text.encode("utf-32-be")):
            k, _ = self.found(data)
            self.assertEqual(k, {"local path", "email"}, data[:8])

    def test_decompresses(self):
        raw = (SECRET_LINE + "\n" + LOCAL + "\n" + PERSONAL + "\n").encode()
        for data in (gzip.compress(raw), gzip.compress(raw) + gzip.compress(b"more"),
                     zlib.compress(raw), bz2.compress(raw), lzma.compress(raw),
                     zipped(".env", raw), zipped("a.txt", raw, zipfile.ZIP_STORED),
                     gzip.compress(zipped("in.txt", gzip.compress(raw))),
                     zipped("u.txt", utf16(raw.decode())), pdf_with(raw)):
            k, joined = self.found(data)
            self.assertEqual(k, {"local path", "email"}, data[:8])
            self.assertIn(FAKE_PAT, joined)

    def test_zip_member_names_are_text(self):
        k, _ = self.found(zipped("from-" + PERSONAL + ".txt", b"x"))
        self.assertIn("email", k)

    def test_fails_closed_on_overflow(self):
        old = hook.MAX_EXPANDED
        hook.MAX_EXPANDED = 1000
        try:
            for data in (gzip.compress(b"\0" * 5000), zipped("z", b"\0" * 5000),
                         bz2.compress(b"\0" * 5000), lzma.compress(b"\0" * 5000)):
                with self.assertRaises(hook.Uninspectable):
                    hook.blob_texts(data)
        finally:
            hook.MAX_EXPANDED = old

    def test_fails_closed_on_decode_error(self):
        good = gzip.compress(b"hello world " * 50)
        bad_zip = bytearray(zipped("a.txt", b"hello"))
        central = bad_zip.index(b"PK\x01\x02")
        bad_zip[central + 8] |= 1    # mark the member encrypted
        bad_zip[6] |= 1
        for data in (good[:len(good) // 2], b"\x1f\x8b" + b"\xff" * 40,
                     b"\x78\x9c" + b"\x00garbage" * 4, b"BZh9" + b"\x00" * 20,
                     b"PK\x03\x04" + b"\x00" * 30, bytes(bad_zip)):
            with self.assertRaises(hook.Uninspectable, msg=repr(data[:8])):
                hook.blob_texts(data)

    def test_fails_closed_past_nesting_depth(self):
        data = b"x"
        for _ in range(hook.MAX_DEPTH + 2):
            data = gzip.compress(data)
        with self.assertRaises(hook.Uninspectable):
            hook.blob_texts(data)

    def test_plain_text_forms(self):
        forms = hook.text_forms("a%2Fb &amp; \\u0041 \uff21")
        self.assertEqual(forms[0], "a%2Fb &amp; \\u0041 \uff21")
        self.assertEqual(forms[-1], "a/b & A A")


class Patch(unittest.TestCase):
    def test_added_lines_only_with_line_numbers(self):
        patch = ("diff --git a/d.md b/d.md\n--- a/d.md\n+++ b/d.md\n"
                 "@@ -3,0 +4,2 @@\n-gone " + U + "old/\n+fine\n+see " + U + "zed/x\n")
        self.assertEqual([(p, n) for p, n, _ in hook.added_lines(patch)],
                         [("d.md", 4), ("d.md", 5)])
        scan = hook.Scan()
        scan.patch("c1", patch)
        self.assertEqual(scan.findings, ["c1  d.md:5  local path"])

    def test_added_line_that_looks_like_a_header(self):
        patch = ("diff --git a/d.md b/d.md\n--- a/d.md\n+++ b/d.md\n"
                 "@@ -0,0 +1 @@\n+++ " + U + "zed/x\n")
        scan = hook.Scan()
        scan.patch("c1", patch)
        self.assertEqual(len(scan.findings), 1)

    def test_file_names_are_checked_and_withheld(self):
        scan = hook.Scan()
        scan.names("c1", "ok.md\0notes/from-" + PERSONAL + ".md\0.GitLeaksIgnore\0")
        self.assertEqual(len(scan.findings), 2)
        self.assertNotIn(NAME, "\n".join(scan.findings))


# ------------------------------------------------- end to end, real git

class VectorPath(unittest.TestCase):
    def test_mirrors_only_vector_files(self):
        for path in (WYCHE, RFC8452, "core/zaru/tests/vectors/rfc8452/k_1.json"):
            self.assertEqual(hook.mirror_path(path), path)
        # nist-cavp has no allow-list entry (no key field); capitals, and
        # names the default path allow-list names, are refused.
        for path in (None, "", "README.md", CAVP, "core/zaru/tests/vectors/nist-cavp/k_1.json",
                     "core/zaru/tests/vectors/wycheproof/Database_refactorlog.json",
                     "core/zaru/tests/vectors/wycheproof/A.json", "docs/a.json", "core/zaru/tests/vectors/README.md",
                     "core/zaru/tests/vectors/a.json", "/" + WYCHE, "./" + WYCHE,
                     "core/zaru-x/tests/vectors/wycheproof/a.json",
                     "core/node_modules/tests/vectors/wycheproof/a.json",
                     "core/zaru/tests/vectors/acvp/a.json",
                     "core/zaru/tests/vectors/w/a.json",
                     "core/zaru/tests/vectors/../vectors/w/a.json",
                     "core/zaru/tests/vectors/w/.gitleaksignore",
                     "core/zaru/tests/vectors/vendor/modules.txt",
                     "core/zaru/tests/vectors/w/package-lock.json",
                     "core/zaru/tests/vectors/w/a.b.json", WYCHE + "\n",
                     "core/zaru/tests/vectors/w/" + "a" * 600 + ".json"):
            self.assertIsNone(hook.mirror_path(path), path)

    def test_place_folds_case_and_folders(self):
        layers = []
        self.assertEqual(hook._place(layers, "a/B.json"), 0)
        self.assertEqual(hook._place(layers, "a/b.json"), 1)
        self.assertEqual(hook._place(layers, "a/b.json/c.txt"), 2)
        self.assertEqual(hook._place(layers, "a/c.json"), 0)


# ------------------- B1 class: gitleaks' default path allow-list (PR #12)
#
# gitleaks' default global path allow-list skips a matching file for every
# rule. The hook writes only VECTOR_PATH items at their repo path, so no
# path VECTOR_PATH allows (minus VECTOR_NAMES_REFUSED) may match any of its
# entries. DefaultPathAllowList reads that list from the pinned gitleaks
# binary itself (its embedded default config) and decides the question over
# every string with a small automaton product: a Thompson NFA per regex,
# built from Python's own regex parser, run against the VECTOR_PATH NFA over
# ASCII (VECTOR_PATH allows nothing else). An entry it cannot model fails
# the test (fail closed), and so does a gitleaks upgrade that adds an entry
# some allowed path matches.


try:
    import re._constants as _sre_c  # noqa: E402
    import re._parser as _sre_p  # noqa: E402
except ImportError:  # pragma: no cover - fail closed below
    _sre_c = _sre_p = None

ALPHABET = tuple(chr(c) for c in range(128))
_GO_SPACE = set("\t\n\f\r ")
_WORD = set("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_")
_DIGIT = set("0123456789")


class Unsupported(Exception):
    pass


def pinned_gitleaks_version():
    with open(os.path.join(HERE, "install-gitleaks.sh")) as f:
        for line in f:
            if line.startswith("VERSION="):
                return line.split("=", 1)[1].strip()
    raise AssertionError("no VERSION= in tools/install-gitleaks.sh")


def default_config_from_binary(binary):
    """The default config embedded in the gitleaks binary, parsed."""
    with open(binary, "rb") as f:
        data = f.read()
    marker = b'\ntitle = "gitleaks config"\n'
    if data.count(marker) != 1:
        raise AssertionError("embedded default config not found exactly once in the binary")
    i = data.index(marker)

    def text(b):
        return 32 <= b < 127 or b in (9, 10, 13)
    s, e = i, i
    while s > 0 and text(data[s - 1]):
        s -= 1
    while e < len(data) and text(data[e]):
        e += 1
    return tomllib.loads(data[s:e].decode("ascii"))


def default_global_paths(cfg):
    lists = []
    if "allowlist" in cfg:
        lists.append(cfg["allowlist"])
    lists.extend(cfg.get("allowlists", []))
    paths = []
    for a in lists:
        if a.get("targetRules"):
            continue  # not global
        paths.extend(a.get("paths", []))
    return paths


class _NFA:
    def __init__(self):
        self.edges = []  # per state: [(kind, data, target)]

    def state(self):
        self.edges.append([])
        return len(self.edges) - 1

    def add(self, a, kind, data, b):
        self.edges[a].append((kind, data, b))


def _charset(op, av, icase):
    """The ASCII characters one parsed item matches (Go semantics)."""
    C = _sre_c

    def cat(c):
        return {C.CATEGORY_DIGIT: _DIGIT, C.CATEGORY_NOT_DIGIT: set(ALPHABET) - _DIGIT,
                C.CATEGORY_WORD: _WORD, C.CATEGORY_NOT_WORD: set(ALPHABET) - _WORD,
                C.CATEGORY_SPACE: _GO_SPACE,
                C.CATEGORY_NOT_SPACE: set(ALPHABET) - _GO_SPACE}[c]
    if op is C.LITERAL:
        out = {chr(av)} if av < 128 else set()
    elif op is C.NOT_LITERAL:
        out = set(ALPHABET) - ({chr(av)} if av < 128 else set())
        if icase and av < 128:
            out -= {chr(av).lower(), chr(av).upper()}
        return out
    elif op is C.ANY:
        return set(ALPHABET) - {"\n"}
    elif op is C.IN:
        out, negate = set(), False
        for iop, iav in av:
            if iop is C.NEGATE:
                negate = True
            elif iop is C.LITERAL:
                out |= {chr(iav)} if iav < 128 else set()
            elif iop is C.RANGE:
                out |= {chr(c) for c in range(iav[0], min(iav[1], 127) + 1)}
            elif iop is C.CATEGORY:
                out |= cat(iav)
            else:
                raise Unsupported("set item %s" % iop)
        if icase:
            out |= {c.lower() for c in out} | {c.upper() for c in out}
            out &= set(ALPHABET)
        return set(ALPHABET) - out if negate else out
    else:
        raise Unsupported(op)
    if icase:
        out |= {c.lower() for c in out} | {c.upper() for c in out}
    return out & set(ALPHABET)


def _build(nfa, items, flags):
    """Thompson fragment for a parsed sequence: (start, end)."""
    C = _sre_c
    start = cur = nfa.state()
    for op, av in items:
        icase = bool(flags & _sre_c.SRE_FLAG_IGNORECASE)
        if op in (C.LITERAL, C.NOT_LITERAL, C.ANY, C.IN):
            nxt = nfa.state()
            nfa.add(cur, "char", frozenset(_charset(op, av, icase)), nxt)
            cur = nxt
        elif op is C.SUBPATTERN:
            _group, add, dele, sub = av
            s, e = _build(nfa, sub, (flags | add) & ~dele)
            nfa.add(cur, "eps", None, s)
            cur = e
        elif op is C.BRANCH:
            end = nfa.state()
            for alt in av[1]:
                s, e = _build(nfa, alt, flags)
                nfa.add(cur, "eps", None, s)
                nfa.add(e, "eps", None, end)
            cur = end
        elif op in (C.MAX_REPEAT, C.MIN_REPEAT):
            lo, hi, sub = av
            for _ in range(lo):
                s, e = _build(nfa, sub, flags)
                nfa.add(cur, "eps", None, s)
                cur = e
            if hi == C.MAXREPEAT:
                s, e = _build(nfa, sub, flags)
                loop = nfa.state()
                nfa.add(cur, "eps", None, loop)
                nfa.add(loop, "eps", None, s)
                nfa.add(e, "eps", None, loop)
                cur = loop
            else:
                end = nfa.state()
                for _ in range(hi - lo):
                    s, e = _build(nfa, sub, flags)
                    nfa.add(cur, "eps", None, end)
                    nfa.add(cur, "eps", None, s)
                    cur = e
                nfa.add(cur, "eps", None, end)
                cur = end
        elif op is C.AT:
            nxt = nfa.state()
            if av in (C.AT_BEGINNING, C.AT_BEGINNING_STRING):
                nfa.add(cur, "bol", None, nxt)
            elif av in (C.AT_END, C.AT_END_STRING):
                # Go "$" without (?m) is the end of the text; no allowed
                # path holds a newline, so Python's "before a final
                # newline" reading never differs here.
                nfa.add(cur, "eol", None, nxt)
            else:
                raise Unsupported("anchor %s" % av)
            cur = nxt
        else:
            raise Unsupported(op)
    return start, cur


def compile_nfa(pattern, search):
    """(nfa, start, accept) for pattern; search=True wraps it as gitleaks
    uses path entries (MatchString: anywhere in the path)."""
    if _sre_p is None:
        raise Unsupported("this Python has no re._parser")
    parsed = _sre_p.parse(pattern)
    flags = parsed.state.flags
    if flags & (_sre_c.SRE_FLAG_MULTILINE | _sre_c.SRE_FLAG_DOTALL | _sre_c.SRE_FLAG_VERBOSE):
        raise Unsupported("flags %r" % flags)
    nfa = _NFA()
    s, e = _build(nfa, list(parsed), flags)
    if not search:
        return nfa, s, e
    pre, post = nfa.state(), nfa.state()
    anyc = frozenset(ALPHABET)
    nfa.add(pre, "char", anyc, pre)
    nfa.add(pre, "eps", None, s)
    nfa.add(e, "eps", None, post)
    nfa.add(post, "char", anyc, post)
    return nfa, pre, post


def _closure(nfa, states, at_start, at_end):
    out, todo = set(states), list(states)
    while todo:
        q = todo.pop()
        for kind, _d, t in nfa.edges[q]:
            if t in out:
                continue
            if kind == "eps" or (kind == "bol" and at_start) or (kind == "eol" and at_end):
                out.add(t)
                todo.append(t)
    return out


def _step(nfa, states, ch):
    return frozenset(t for q in states for kind, d, t in nfa.edges[q]
                     if kind == "char" and ch in d)


def witness(allowed, refused_names, entry, prefix=""):
    """A string that allowed fully matches, whose last path part is not in
    refused_names, and in which entry (with prefix put first) matches
    anywhere; or None if there is none."""
    la, ls, lacc = allowed
    ea, es, eacc = entry
    e0 = frozenset([es])
    for k, ch in enumerate(prefix):
        e0 = _step(ea, _closure(ea, e0, k == 0, False), ch)
    e_start0 = not prefix
    stems = {n[:k] for n in refused_names for k in range(len(n) + 1)}
    first = (frozenset([ls]), e0, "", True)
    seen, todo = {first: ""}, [first]
    while todo:
        state = todo.pop(0)
        lset, eset, stem, at0 = state
        text = seen[state]
        if lacc in _closure(la, lset, at0, True) and \
                eacc in _closure(ea, eset, at0 and e_start0, True) and stem not in refused_names:
            return prefix + text
        lc = _closure(la, lset, at0, False)
        ec = _closure(ea, eset, at0 and e_start0, False)
        for ch in ALPHABET:
            nl = _step(la, lc, ch)
            if not nl:
                continue
            ne = _step(ea, ec, ch)
            ns = "" if ch == "/" else (stem + ch if stem is not None and stem + ch in stems
                                       else None)
            nxt = (nl, ne, ns, False)
            if nxt not in seen:
                seen[nxt] = text + ch
                todo.append(nxt)
    return None


class DefaultPathAllowList(unittest.TestCase):
    """B1 (PR #12 review and red team): no path the forms scan writes at its
    repo path, and no allowed vector file name, matches an entry of the
    pinned gitleaks' default global path allow-list."""

    @classmethod
    def setUpClass(cls):
        binary = shutil.which("gitleaks")
        if not binary:
            raise AssertionError("gitleaks is not on PATH: sh tools/install-gitleaks.sh <folder>")
        out = subprocess.run((binary, "version"), stdout=subprocess.PIPE,
                             stderr=subprocess.PIPE).stdout.decode().strip()
        if out.lstrip("v") != pinned_gitleaks_version():
            raise AssertionError("gitleaks %r on PATH is not the pinned %s"
                                 % (out, pinned_gitleaks_version()))
        cls.paths = default_global_paths(default_config_from_binary(binary))
        cls.allowed = compile_nfa(hook.VECTOR_PATH.pattern, search=False)

    def test_list_read_from_the_binary(self):
        # Not vacuous: the list is the real one (entries the hook's history
        # has met), and big enough to be the whole list.
        self.assertIn(r"gitleaks\.toml", self.paths)
        self.assertIn("Database.refactorlog", self.paths)
        self.assertGreater(len(self.paths), 20)

    def test_no_allowed_vector_path_matches_a_default_entry(self):
        found = {}
        for p in self.paths:
            try:
                entry = compile_nfa(p, search=True)
            except (Unsupported, re.error) as e:
                self.fail("cannot model default path entry %r (%s): review it by hand "
                          "and extend the model" % (p, e))
            for prefix in ("", "./"):
                w = witness(self.allowed, hook.VECTOR_NAMES_REFUSED, entry, prefix)
                if w is not None:
                    found[p] = w
        self.assertEqual(found, {}, "allowed vector paths that a default entry skips")

    def test_refused_names_are_all_needed(self):
        # Each refused name is there because a default entry matches it.
        for name in hook.VECTOR_NAMES_REFUSED:
            others = hook.VECTOR_NAMES_REFUSED - {name}
            hits = []
            for p in self.paths:
                if witness(self.allowed, others, compile_nfa(p, search=True)) is not None:
                    hits.append(p)
            self.assertTrue(hits, name)

    def test_model_finds_the_b1_bypass(self):
        # The old VECTOR_PATH (capitals allowed) fits "Database.refactorlog":
        # the model must find a path, and Python's own re must agree.
        old = compile_nfa(r"^core/zaru/tests/vectors/(?:rfc8452|wycheproof|nist-cavp)/"
                          r"[A-Za-z0-9_-]+\.(?:json|txt|rsp)\Z", search=False)
        w = witness(old, hook.VECTOR_NAMES_REFUSED,
                    compile_nfa("Database.refactorlog", search=True))
        self.assertIsNotNone(w)
        self.assertTrue(re.search("Database.refactorlog", w), w)
        # And every lower-case name the refused list removes is caught.
        w = witness(self.allowed, frozenset(),
                    compile_nfa(r"(?:^|/)javascript\.json$", search=True))
        self.assertEqual(w.rsplit("/", 1)[-1], "javascript.json")

    def test_policy_refuses_names_outside_the_pattern(self):
        for path in ("core/zaru/tests/vectors/wycheproof/Database_refactorlog.json",
                     "core/zaru/tests/vectors/wycheproof/xDatabase-refactorlog.txt",
                     "core/zaru/tests/vectors/nist-cavp/SHAKE256ShortMsg.rsp",
                     "core/zaru/tests/vectors/README.md",
                     "core/zaru/tests/vectors/wycheproof/a.b.json",
                     "core/zaru/tests/vectors/wycheproof/package-lock.json",
                     "Core/Zaru/Tests/Vectors/wycheproof/A.json",
                     "core/zaru/tests/vectors/x/a.JSON"):
            self.assertTrue(hook.vector_name_refused(path), path)
        for path in ("core/zaru/tests/vectors/wycheproof/aes_gcm_siv_test.json",
                     "core/zaru/tests/vectors/nist-cavp/shake256shortmsg.rsp",
                     "core/zaru/tests/vectors/rfc8452/appendix-c2-c3.txt",
                     "docs/Database_refactorlog.json", "README.md"):
            self.assertFalse(hook.vector_name_refused(path), path)


def _have_gitleaks():
    return shutil.which("gitleaks") is not None


class Repo(unittest.TestCase):
    """End-to-end on a throwaway SHA-256 repo, through the real hook."""

    def setUp(self):
        if not _have_gitleaks():
            self.fail("gitleaks is not on PATH: sh tools/install-gitleaks.sh <folder>")
        self.dir = tempfile.mkdtemp(prefix="pre-commit-test.")
        self.git("init", "-q", "--object-format=sha256", "-b", "main")
        os.makedirs(os.path.join(self.dir, ".github"))
        shutil.copy(CONFIG, os.path.join(self.dir, ".github", "gitleaks.toml"))
        self.write("README.md", "hello\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "chore: base")
        self.base = self.rev("HEAD")

    def tearDown(self):
        shutil.rmtree(self.dir, ignore_errors=True)

    def git(self, *args, env=None, cwd=None):
        return subprocess.run(("git",) + args, cwd=cwd or self.dir, env=env or ENV,
                              check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def rev(self, ref):
        return self.git("rev-parse", ref).stdout.decode().strip()

    def write(self, name, data):
        path = os.path.join(self.dir, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data if isinstance(data, bytes) else data.encode())

    def commit(self, name, data, msg="docs: add", env=None):
        self.write(name, data)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg, env=env)
        return self.rev("HEAD")

    def run_hook(self, *args, env=None, argv0=HOOK, stdin=None, cwd=None):
        return subprocess.run((sys.executable, argv0) + args, cwd=cwd or self.dir,
                              env=env or ENV, input=stdin,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def range_run(self, *extra):
        return self.run_hook("--range", self.base, self.rev("HEAD"), *extra)

    def range_exit(self):
        return self.range_run().returncode

    def assert_masked(self, r, *values):
        out = r.stdout.decode(errors="replace") + r.stderr.decode(errors="replace")
        for v in values:
            self.assertNotIn(v, out)

    # --range (CI): baseline
    def test_range_clean(self):
        self.commit("a.md", "plain text, t" + AT + "example.invalid\n")
        r = self.range_run()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_range_secret(self):
        self.commit("a.md", SECRET_LINE + "\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_secret_removed_in_a_later_commit_still_fails(self):
        self.commit("a.md", SECRET_LINE + "\n")
        self.commit("a.md", "gone\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_secret_with_inline_allow_still_fails(self):
        self.commit("a.md", SECRET_LINE + "  # gitleaks" + ":allow\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_gitleaksignore_is_ignored(self):
        self.commit("a.md", SECRET_LINE + "\n")
        out = subprocess.run(["gitleaks", "git", "--config", CONFIG, "--no-banner",
                              "--report-format", "json", "--report-path", "-", self.dir],
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=ENV)
        prints = [f["Fingerprint"] for f in json.loads(out.stdout.decode() or "[]")]
        self.assertTrue(prints)
        self.commit(".gitleaksignore", "\n".join(prints) + "\n")
        r = self.range_run()
        self.assertEqual(r.returncode, 1)
        self.assertIn("secret (gitleaks rule github-pat)", r.stdout.decode())
        self.assertIn("gitleaks ignore file", r.stdout.decode())

    def test_range_libcrux_crate_name_allowed(self):
        self.commit("docs/audit.md", LIBCRUX_LINE)
        self.assertEqual(self.range_exit(), 0)

    def test_range_allow_list_is_narrow(self):
        self.commit("docs/audit.md", 'api_key = "libcrux-' + 'secrets9Xk2Lq7Vw3Rt8Zp4Jm6Hn"\n')
        self.assertEqual(self.range_exit(), 1)

    # Test vectors (card E1.4): the reviewed allow-list entries for the key
    # fields of core/zaru/tests/vectors/rfc8452/ and wycheproof/ files, and
    # only there.
    def default_only_config(self):
        path = os.path.join(self.dir, "default-only.toml")
        with open(path, "w") as f:
            f.write("[extend]\nuseDefault = true\n")
        return path

    def test_range_vector_hex_keys_allowed(self):
        self.commit(WYCHE, '{\n' + VEC_JSON_LINE + '}\n')
        self.commit(RFC8452, VEC_RFC_LINE + "   Key =                       "
                    + VEC_HEX[:32] + "\n   Record authentication key = " + VEC_HEX[32:] + "\n")
        r = self.range_run()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        # Not vacuous: without the entry, gitleaks flags the same commits
        # in both scans (history and normalised forms).
        r = self.range_run("--config", self.default_only_config())
        self.assertEqual(r.returncode, 1)
        out = r.stdout.decode()
        self.assertIn("secret (gitleaks rule generic-api-key)", out)
        self.assertIn("secret (gitleaks rule generic-api-key, after normalisation)", out)

    def test_range_vector_hex_key_outside_vector_paths_fails(self):
        for path in ("docs/a.json", "core/zaru/src/aes_gcm_siv_test.json",
                     "core/zaru/tests/aes_gcm_siv_test.json",
                     "core/zaru/tests/vectors/aes_gcm_siv_test.json",
                     "core/zaru/tests/vectors/wycheproof/deeper/aes_gcm_siv_test.json",
                     "x/core/zaru/tests/vectors/wycheproof/aes_gcm_siv_test.json",
                     "services/zaru/tests/vectors/wycheproof/aes_gcm_siv_test.json",
                     "core/node_modules/tests/vectors/wycheproof/aes_gcm_siv_test.json",
                     "core/other/tests/vectors/wycheproof/aes_gcm_siv_test.json",
                     "core/zaru/tests/vectors/other-source/aes_gcm_siv_test.json",
                     "core/zaru/tests/vectors/wycheproof/node_modules/a.json",
                     "core/zaru/tests/vectors/wycheproof/aes_gcm_siv_test.md",
                     "core/zaru/tests/vectors/wycheproof/aes_gcm_siv_test.json.txt.md",
                     "core/zaru/tests/vectors/Wycheproof/aes_gcm_siv_test.json",
                     "core/zaru/tests/vectors/wycheproof/aes gcm.json",
                     # Shapes gitleaks' default path allow-list names: the
                     # history scan skips them, the forms scan must not.
                     "core/zaru/tests/vectors/vendor/modules.txt",
                     "core/zaru/tests/vectors/wycheproof/package-lock.json",
                     "core/zaru/tests/vectors/wycheproof/npm-shrinkwrap.json",
                     "core/zaru/tests/vectors/wycheproof/javascript.json",
                     "core/zaru/tests/vectors/wycheproof/gitleaks.toml.json",
                     # B1 (PR #12): names the unanchored default entry
                     # "Database.refactorlog" fits; refused by name.
                     "core/zaru/tests/vectors/wycheproof/Database_refactorlog.json",
                     "core/zaru/tests/vectors/wycheproof/Database-refactorlog.txt",
                     "core/zaru/tests/vectors/nist-cavp/xDatabaseXrefactorlogY.rsp",
                     # nist-cavp has no entry: SHAKE files hold no key.
                     CAVP):
            self.git("reset", "-q", "--hard", self.base)
            self.commit(path, VEC_JSON_LINE)
            self.assertEqual(self.range_exit(), 1, path)

    def test_range_vector_entry_is_narrow(self):
        # S1 (PR #12 red team): only the sources' own key fields, 32 or 64
        # lower-case hex digits, on a line of their own.
        cases = [(WYCHE, '"' + k + '": "' + VEC_HEX + '",\n')
                 for k in ("private_key", "secret_key_base", "password", "api_key", "keys",
                           "Key", "aes_key")]
        cases += [(WYCHE, '"key": "' + h + '",\n')
                  for h in (VEC_HEX.upper(), VEC_HEX[:48], VEC_HEX[:40], VEC_HEX + VEC_HEX)]
        cases += [(WYCHE, '"key": "' + VEC_HEX + '", "password": "' + VEC_HEX + '",\n'),
                  # review nit 2: hex, a space, then a token
                  (WYCHE, '"key": "' + VEC_HEX + ' ' + FAKE_PAT + '",\n'),
                  (RFC8452, '   Key = ' + VEC_HEX.upper() + '\n'),
                  (RFC8452, '   Private key = ' + VEC_HEX + '\n'),
                  (RFC8452, '   Record authentication key = ' + VEC_HEX[:48] + '\n'),
                  (RFC8452, VEC_JSON_LINE), (WYCHE, VEC_RFC_LINE)]
        for path, line in cases:
            self.git("reset", "-q", "--hard", self.base)
            self.commit(path, line)
            self.assertEqual(self.range_exit(), 1, (path, line))

    def test_range_vector_name_policy(self):
        # B1 class (PR #12): any file under core/zaru/tests/vectors/ with a
        # name outside the pattern is refused, whatever it holds.
        for path in ("core/zaru/tests/vectors/README.md",
                     "core/zaru/tests/vectors/nist-cavp/SHAKE256ShortMsg.rsp",
                     "core/zaru/tests/vectors/wycheproof/Database_refactorlog.json",
                     "core/zaru/tests/vectors/other/a.b.txt"):
            self.git("reset", "-q", "--hard", self.base)
            self.commit(path, "plain text\n")
            r = self.range_run()
            self.assertEqual(r.returncode, 1, path)
            self.assertIn(b"test-vector file name not allowed", r.stdout)
        self.git("reset", "-q", "--hard", self.base)
        self.commit("core/zaru/tests/vectors/other/a_b-1.txt", "plain text\n")
        self.assertEqual(self.range_exit(), 0)

    def test_range_real_token_in_vector_path_fails(self):
        for path in (WYCHE, RFC8452, CAVP):
            for line in (VEC_TOKEN_LINE, SECRET_LINE + "\n",
                         # hex then a non-hex tail: the whole value counts
                         '"key": "' + VEC_HEX + 'zQ",\n',
                         # encoded: caught after normalisation
                         '"key": "\\u0061' + VEC_TOKEN[1:] + '",\n'):
                self.git("reset", "-q", "--hard", self.base)
                self.commit(path, VEC_JSON_LINE + line)
                self.assertEqual(self.range_exit(), 1, (path, line))

    def test_range_vector_forms_in_several_layers(self):
        # A line with an escape has several forms of one path, and a path
        # seen in two commits is in the scan twice: each goes in its own
        # layer at the repo path, so the entry still applies, and a token in
        # any of them is still found and placed.
        self.commit(WYCHE, '"comment": "\\u0041\\/x",\n' + VEC_JSON_LINE)
        self.commit(WYCHE, '"comment": "\\u0041\\/x",\n' + VEC_JSON_LINE + VEC_JSON_LINE)
        # Names that differ only in case cannot both be vector files any
        # more (capitals are refused), but _place still folds case.
        self.commit("core/zaru/tests/vectors/wycheproof/a_test.json", VEC_JSON_LINE)
        self.assertEqual(self.range_exit(), 0)
        self.commit(WYCHE, '"comment": "\\u0041",\n' + VEC_TOKEN_LINE)
        r = self.range_run()
        self.assertEqual(r.returncode, 1)
        out = r.stdout.decode()
        self.assertIn(WYCHE + ":", out)
        self.assertIn("after normalisation", out)
        self.assert_masked(r, VEC_TOKEN)

    def test_staged_vector_hex_keys(self):
        self.write(WYCHE, VEC_JSON_LINE)
        self.git("add", "-A")
        self.assertEqual(self.run_hook().returncode, 0)
        self.write("docs/a.json", VEC_JSON_LINE)
        self.git("add", "-A")
        self.assertEqual(self.run_hook().returncode, 1)

    def test_pre_push_vector_hex_keys(self):
        self.commit(WYCHE, VEC_JSON_LINE)
        head = self.rev("HEAD")
        stdin = ("refs/heads/x %s refs/heads/x %s\n" % (head, "0" * 64)).encode()
        r = self.run_hook("origin", "url", argv0=self.install("pre-push"), stdin=stdin)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.commit("docs/a.json", VEC_JSON_LINE)
        stdin = ("refs/heads/x %s refs/heads/x %s\n" % (self.rev("HEAD"), "0" * 64)).encode()
        r = self.run_hook("origin", "url", argv0=self.install("pre-push"), stdin=stdin)
        self.assertEqual(r.returncode, 1)

    def test_range_local_path_and_email_in_file(self):
        for text in ("built in " + LOCAL + "\n", "contact " + PERSONAL + "\n"):
            self.commit("a.md", text)
            self.assertEqual(self.range_exit(), 1, text)
            self.git("reset", "-q", "--hard", self.base)

    def test_range_merge_commit_is_checked(self):
        self.git("switch", "-q", "-c", "side")
        self.commit("b.md", "side\n")
        self.git("switch", "-q", "main")
        self.commit("c.md", "main\n")
        self.git("merge", "-q", "--no-ff", "--no-commit", "side")
        self.write("evil.md", SECRET_LINE + "\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "chore: merge")
        self.assertEqual(self.range_exit(), 1)

    def test_range_empty_and_binary_file_names_are_checked(self):
        for name, data in (("empty-" + PERSONAL + ".md", b""),
                           ("blob-" + PERSONAL + ".bin", b"\x00\x01\x02binary")):
            self.commit(name, data)
            r = self.range_run()
            self.assertEqual(r.returncode, 1, name)
            self.assert_masked(r, NAME)
            self.git("reset", "-q", "--hard", self.base)

    # class 1: normalisation, end to end (red team B2, B3, B4)
    def test_range_encoded_blobs_and_lines(self):
        cases = [
            ("u16.txt", utf16(SECRET_LINE + "\n")),
            ("u16b.txt", b"\xfe\xff" + utf16(LOCAL + "\n" + PERSONAL, "utf-16-be")),
            ("u32.txt", (SECRET_LINE + "\n").encode("utf-32")),
            ("a.gz", gzip.compress((SECRET_LINE + "\n" + LOCAL).encode())),
            ("a.zip", zipped(".env", (SECRET_LINE + "\n") * 20)),
            ("a.pdf", pdf_with((LOCAL + "\n").encode())),
            ("a.xz", lzma.compress(PERSONAL.encode())),
            ("bad.gz", gzip.compress(bytes(range(256)) * 4)[:60]),
            ("j.json", '{"p": "\\/' + USERS + '\\/' + NAME + '\\/x"}\n'),
            ("u.txt", "%2F" + USERS + "%2F" + NAME + "\n"),
            ("e.txt", NAME + "%40gm" + "ail.com\n"),
            ("h.html", NAME + "&#64;gm" + "ail.com\n"),
            ("f.txt", NAME + "\uff20gm" + "ail.com\n"),
            ("c.txt", "-I" + U.lower() + NAME + "/include\n"),
            ("s.txt", "token%20%3D%20" + FAKE_PAT.replace("_", "%5F") + "\n"),
        ]
        for name, data in cases:
            self.commit(name, data)
            r = self.range_run()
            self.assertEqual(r.returncode, 1, name + "\n" + r.stdout.decode())
            self.assert_masked(r, NAME, FAKE_PAT)
            self.git("reset", "-q", "--hard", self.base)

    def test_range_uninspectable_compressed_blob_fails_closed(self):
        self.commit("bad.gz", b"\x1f\x8b" + b"\xff" * 64)
        r = self.range_run()
        self.assertEqual(r.returncode, 1)
        self.assertIn("not inspectable", r.stdout.decode())

    def test_range_binary_blob_content_is_scanned(self):
        for content in (b"\x00\x01" + LOCAL.encode() + b"\x00",
                        b"\x00\x01" + SECRET_LINE.encode() + b"\n\x00"):
            self.commit("blob.bin", content)
            self.assertEqual(self.range_exit(), 1, content)
            self.git("reset", "-q", "--hard", self.base)

    # class 2: commit messages, file names, names and the message file
    # through gitleaks (red team B1, S3)
    def test_range_metadata_secrets(self):
        cases = [
            ({}, "token.md", "docs: add\n\n" + SECRET_LINE),
            ({}, FAKE_PAT + ".txt", "docs: add"),
            ({"GIT_AUTHOR_NAME": "Name " + FAKE_PAT}, "a.md", "docs: add"),
            ({"GIT_COMMITTER_NAME": "Name " + FAKE_PAT}, "a.md", "docs: add"),
            ({"GIT_AUTHOR_NAME": "Name " + LOCAL}, "a.md", "docs: add"),
            ({"GIT_AUTHOR_EMAIL": PERSONAL}, "a.md", "docs: add"),
            ({}, "a.md", "docs: from " + H + NAME + "/x"),
        ]
        for extra, name, msg in cases:
            self.commit(name, b"", msg=msg, env=dict(ENV, **extra))
            r = self.range_run()
            self.assertEqual(r.returncode, 1, (extra, name, msg))
            self.assert_masked(r, FAKE_PAT, NAME)
            self.git("reset", "-q", "--hard", self.base)

    def message_run(self, text):
        self.commit("a.md", "x\n")
        msg = os.path.join(self.dir, ".git", "pr-message")
        with open(msg, "w") as f:
            f.write(text)
        return self.range_run("--message-file", msg)

    def test_message_file(self):
        self.assertEqual(self.message_run("ci: x\n\nBody.\nnoreply" + AT +
                                          "anthropic.com\n").returncode, 0)
        for text in ("ci: x\n\nping " + PERSONAL + "\n", "ci: x\n\nlog at " + LOCAL + "\n",
                     "ci: x\n\n" + SECRET_LINE + "\n", "ci: x\n\nbranch: e0.2-" + FAKE_PAT):
            self.git("reset", "-q", "--hard", self.base)
            r = self.message_run(text)
            self.assertEqual(r.returncode, 1, text)
            self.assert_masked(r, FAKE_PAT, NAME)

    def test_merge_message_before_merging(self):
        # S3: the merging agent checks the merge message with no commits.
        msg = os.path.join(self.dir, ".git", "merge-message")
        with open(msg, "w") as f:
            f.write("chore(merge): x from " + LOCAL + "\n")
        r = self.run_hook("--range", self.base, self.base, "--message-file", msg)
        self.assertEqual(r.returncode, 1)

    # class 5: masking (review should-fix 1, red team N2)
    def test_output_never_prints_values(self):
        self.commit("a.md", SECRET_LINE + "\n" + LOCAL + "\n" + PERSONAL + "\n",
                    msg="docs: add\n\n" + SECRET_LINE + " " + LOCAL)
        r = self.range_run()
        self.assertEqual(r.returncode, 1)
        self.assert_masked(r, FAKE_PAT, NAME, "gm" + "ail")
        out = r.stdout.decode()
        self.assertIn("a.md:1  secret (gitleaks rule github-pat)", out)
        self.assertIn("a.md:2  local path", out)
        self.assertIn("a.md:3  email", out)

    # class 7: base copy only (review should-fix 4)
    def test_range_missing_base_fails_closed(self):
        self.assertEqual(self.run_hook("--range", "0" * 64, self.base).returncode, 2)

    def test_range_base_without_config_fails_closed(self):
        self.git("rm", "-q", ".github/gitleaks.toml")
        self.git("commit", "-q", "-m", "chore: drop config")
        bare = self.rev("HEAD")
        with open(CONFIG) as f:
            self.commit(".github/gitleaks.toml", f.read())
        self.commit("a.md", "x\n")
        r = self.run_hook("--range", bare, self.rev("HEAD"))
        self.assertEqual(r.returncode, 2)

    def test_range_uses_base_config(self):
        self.commit(".github/gitleaks.toml",
                    "[extend]\nuseDefault = true\n[[allowlists]]\nregexes = ['''.*''']\n")
        self.commit("a.md", SECRET_LINE + "\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_no_gitleaks_is_an_error(self):
        env = dict(ENV, PATH=os.path.dirname(shutil.which("git")))
        self.commit("a.md", "x\n")
        self.assertEqual(self.run_hook("--range", self.base, self.rev("HEAD"),
                                       env=env).returncode, 2)

    def test_gitleaks_git_error_fails_closed(self):
        # gitleaks exits 0 when its git command fails; the hook must not.
        cwd = os.getcwd()
        os.chdir(self.dir)
        try:
            with open(CONFIG, "rb") as f:
                status, _ = hook.run_gitleaks(f.read(), ["--log-opts", "no-such-ref..HEAD"],
                                              self.dir)
        finally:
            os.chdir(cwd)
        self.assertEqual(status, 2)

    # local pre-commit
    def test_staged(self):
        self.write("a.md", "ok\n")
        self.git("add", "-A")
        self.assertEqual(self.run_hook().returncode, 0)
        for data in (SECRET_LINE + "\n", H + NAME + "/x\n", utf16(SECRET_LINE),
                     gzip.compress(LOCAL.encode()), "%2F" + USERS + "%2F" + NAME + "\n"):
            self.git("reset", "-q", "--hard", self.base)
            self.write("a.md", data)
            self.git("add", "-A")
            self.assertEqual(self.run_hook().returncode, 1, data)

    def test_staged_identity(self):
        self.write("a.md", "ok\n")
        self.git("add", "-A")
        for extra in ({"GIT_AUTHOR_EMAIL": PERSONAL}, {"GIT_AUTHOR_NAME": "N " + FAKE_PAT},
                      {"GIT_COMMITTER_NAME": "N " + LOCAL}):
            self.assertEqual(self.run_hook(env=dict(ENV, **extra)).returncode, 1, extra)

    def test_staged_ignores_worktree_gitleaksignore(self):
        # Review nit 2: an untracked .gitleaksignore cannot silence a staged
        # secret.
        self.write("a.md", SECRET_LINE + "\n")
        self.git("add", "a.md")
        out = subprocess.run(["gitleaks", "dir", "--config", CONFIG, "--no-banner",
                              "--report-format", "json", "--report-path", "-", self.dir],
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=ENV)
        prints = [f["Fingerprint"] for f in json.loads(out.stdout.decode() or "[]")]
        self.write(".gitleaksignore", "\n".join(prints) + "\n")
        self.assertEqual(self.run_hook().returncode, 1)

    def install(self, name):
        hooks = self.git("rev-parse", "--git-path", "hooks").stdout.decode().strip()
        dest = os.path.join(self.dir, hooks, name)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        shutil.copy(HOOK, dest)
        os.chmod(dest, 0o755)
        return dest

    def test_installed_as_hook_blocks_commit(self):
        self.install("pre-commit")
        self.write("a.md", SECRET_LINE + "\n")
        self.git("add", "-A")
        r = subprocess.run(("git", "commit", "-q", "-m", "docs: x"), cwd=self.dir, env=ENV,
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertNotEqual(r.returncode, 0)

    # class 6: pre-push (red team S2, review should-fix 3)
    def remote(self):
        far = tempfile.mkdtemp(prefix="pre-push-remote.")
        self.addCleanup(shutil.rmtree, far, True)
        self.git("init", "-q", "--bare", "--object-format=sha256", far)
        self.git("remote", "add", "origin", far)
        self.git("push", "-q", "origin", "main")
        self.install("pre-push")

    def push(self, *refs):
        return subprocess.run(("git", "push", "origin") + refs, cwd=self.dir, env=ENV,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def test_pre_push_clean(self):
        self.remote()
        self.git("switch", "-q", "-c", "work")
        self.commit("a.md", "fine\n")
        r = self.push("work")
        self.assertEqual(r.returncode, 0, r.stderr.decode())

    def test_pre_push_catches_cherry_pick_and_merge(self):
        self.remote()
        self.git("switch", "-q", "-c", "side")
        self.commit("a.md", SECRET_LINE + "\n")  # as if --no-verify
        bad = self.rev("HEAD")
        for how in ("cherry-pick", "merge"):
            self.git("switch", "-q", "main")
            self.git("switch", "-q", "-C", "work-" + how)
            if how == "cherry-pick":
                self.git("cherry-pick", bad)
            else:
                self.git("merge", "-q", "--no-ff", "-m", "chore: merge", "side")
            r = self.push("work-" + how)
            self.assertNotEqual(r.returncode, 0, how)
            self.assert_masked(r, FAKE_PAT)

    def test_pre_push_checks_branch_name_and_message(self):
        self.remote()
        self.git("switch", "-q", "-c", "from-" + NAME + "%40gm" + "ail.com")
        self.commit("a.md", "fine\n")
        self.assertNotEqual(self.push("HEAD").returncode, 0)
        self.git("switch", "-q", "-c", "ok")
        self.git("reset", "-q", "--hard", self.base)
        self.commit("a.md", "fine\n", msg="docs: x\n\n" + SECRET_LINE)
        self.assertNotEqual(self.push("ok").returncode, 0)

    def test_pre_push_deletion_sends_nothing(self):
        self.remote()
        r = self.run_hook("origin", "url", argv0=self.install("pre-push"),
                          stdin=("(delete) " + "0" * 64 + " refs/heads/x " +
                                 self.base + "\n").encode())
        self.assertEqual(r.returncode, 0, r.stderr.decode())


class RealRepoFile(unittest.TestCase):
    def test_version_audit_line_passes_config(self):
        path = os.path.join(ROOT, "docs", "reviews", "e1.1-library-adr", "4-version-audit.md")
        if not _have_gitleaks():
            self.fail("gitleaks is not on PATH: sh tools/install-gitleaks.sh <folder>")
        r = subprocess.run(["gitleaks", "dir", "--config", CONFIG, "--no-banner",
                            "--log-level", "warn", path],
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=ENV)
        self.assertEqual(r.returncode, 0, r.stderr.decode(errors="replace"))


# ------------------------------------- class 7, 8: the workflow itself

class Workflow(unittest.TestCase):
    def setUp(self):
        with open(SCAN_WORKFLOW) as f:
            self.scan = f.read()
        with open(POLICY_WORKFLOW) as f:
            self.policy = f.read()

    def test_runs_from_the_base_on_pull_request_target(self):
        self.assertIn("\n  pull_request_target:\n", self.scan)
        self.assertNotIn("\n  pull_request:\n", self.scan)
        self.assertIn("name: secret scan (gitleaks, local paths, emails)", self.scan)
        self.assertIn('sparse-checkout: "!/*"', self.scan)
        self.assertIn("ref: ${{ github.event.pull_request.base.sha || github.event.before }}\n"
                      "          path: trusted", self.scan)
        self.assertNotIn("head copy", self.scan.lower())
        self.assertNotIn("secret scan", self.policy.split("jobs:", 1)[1])

    def test_push_scans_are_not_cancelled(self):
        self.assertIn("cancel-in-progress: ${{ github.event_name == 'pull_request_target' }}",
                      self.scan)

    def test_untrusted_text_never_in_an_expression_inside_run(self):
        for block in self.scan.split("run: |")[1:]:
            body = block.split("\n      - ", 1)[0]
            self.assertNotIn("${{", body)


if __name__ == "__main__":
    unittest.main()
