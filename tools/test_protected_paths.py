#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Tests for tools/protected_paths.py (E0.2).

Run: python3 tools/test_protected_paths.py

Each test builds a throwaway git repo with plumbing (no checkout), so names
a file system cannot hold (newlines, case variants, non-ASCII), symlinks,
executables and submodules are all exact. The safe list under test is the
real .github/protected-paths of this checkout. The cases are the ones the
file's "Notes for E0.2" list, plus the residual from
docs/reviews/e0.1-protect-by-default/6-check.md.
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)

import protected_paths as pp  # noqa: E402

with open(os.path.join(ROOT, ".github", "protected-paths"), "rb") as _f:
    REAL_LIST = _f.read()

R = "100644"
X = "100755"
L = "120000"
S = "160000"

NOTE = b"docs/research/host-app-trust.md"


class Repo:
    def __init__(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = self.tmp.name
        self.git("init", "-q", "-b", "main")
        self.env = dict(
            os.environ,
            GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.invalid",
            GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@example.invalid",
        )

    def git(self, *args, input=None, env=None):
        p = subprocess.run(["git", "-C", self.dir, *args], input=input,
                           capture_output=True, env=env)
        if p.returncode:
            raise RuntimeError(p.stderr.decode())
        return p.stdout

    def blob(self, data: bytes) -> str:
        return self.git("hash-object", "-w", "--stdin", input=data).decode().strip()

    def commit(self, entries: dict, parents=(), msg="test: x") -> str:
        """entries: path (bytes) -> (mode, content bytes). For a submodule
        a made-up object id is used, derived from the path and the content
        (so a different content pins a different commit)."""
        index = os.path.join(self.dir, ".git", "test-index")
        if os.path.exists(index):
            os.remove(index)
        env = dict(self.env, GIT_INDEX_FILE=index)
        lines = b""
        for path, (mode, content) in entries.items():
            oid = self.blob(b"submodule" + path + content) if mode == S else self.blob(content)
            lines += mode.encode() + b" " + oid.encode() + b"\t" + path + b"\0"
        self.git("update-index", "-z", "--index-info", input=lines, env=env)
        tree = self.git("write-tree", env=env).decode().strip()
        args = ["commit-tree", tree, "-m", msg]
        for p in parents:
            args += ["-p", p]
        return self.git(*args, env=env).decode().strip()

    def close(self):
        self.tmp.cleanup()


def base_entries(list_bytes=REAL_LIST):
    return {
        b".github/protected-paths": (R, list_bytes),
        b"README.md": (R, b"# readme\n"),
        b"core/README.md": (R, b"# core\n"),
        b"core/zaru/src/lib.rs": (R, b"// SPDX-License-Identifier: Apache-2.0\n"),
        NOTE: (R, b"note\n"),
        b"docs/research/pq-signatures.md": (R, b"note\n"),
        b"docs/decisions.md": (R, b"decisions\n"),
    }


class Case(unittest.TestCase):
    def setUp(self):
        self.repo = Repo()

    def tearDown(self):
        self.repo.close()

    def grade(self, head_entries, base=None, list_rev=None):
        base_e = base if base is not None else base_entries()
        b = self.repo.commit(base_e)
        h = self.repo.commit(head_entries, parents=[b])
        self.base = b
        return pp.check(self.repo.dir, b, h, list_rev)

    def change(self, add=None, drop=(), base=None):
        e = dict(base if base is not None else base_entries())
        for p in drop:
            e.pop(p)
        e.update(add or {})
        return self.grade(e, base=base)

    def path(self, result, path: bytes):
        shown = pp.show(path)
        for p in result["paths"]:
            if p["path"] == shown:
                return p
        self.fail(f"{shown!r} not among {[p['path'] for p in result['paths']]}")

    def assertProtected(self, result, path: bytes, rule: str | None = None):
        p = self.path(result, path)
        self.assertFalse(p["safe"], p)
        self.assertEqual(result["grade"], "protected")
        if rule:
            self.assertTrue(any(r.startswith(rule) for r in p["reasons"]), p)

    def assertSafe(self, result, path: bytes):
        p = self.path(result, path)
        self.assertTrue(p["safe"], p)


class SafeList(Case):
    def test_readme_edit_is_light(self):
        r = self.change({b"README.md": (R, b"changed\n")})
        self.assertEqual(r["grade"], "light")
        self.assertIn("one independent agent review", r["review_gates"])
        self.assertNotIn("red-team check (E13)", r["review_gates"])

    def test_protected_gates(self):
        r = self.change({b"core/zaru/src/lib.rs": (R, b"x\n")})
        self.assertEqual(r["grade"], "protected")
        self.assertIn("red-team check (E13)", r["review_gates"])
        self.assertIn("second independent review", r["review_gates"])

    def test_crypto_redteam_skill_needs_star_gates(self):
        r = self.change({b".claude/skills/Crypto-RedTeam/SKILL.md": (R, b"z\n")})
        self.assertEqual(r["grade"], "protected")
        self.assertEqual(r["star_paths"], [pp.show(b".claude/skills/Crypto-RedTeam/SKILL.md")])
        self.assertIn("star gates REQUIRED", pp.render_text(r))
        self.assertIn("Star gates required", pp.render_markdown(r))

    def test_lookalike_skill_paths_fail_closed(self):
        # Check 4 of PR #10: U+017F (long s), U+212A (Kelvin K), fullwidth
        # letters and a zero-width joiner. Each needs the star gates and is
        # refused by M11.
        for name in (".claude/\u017fkills/crypto-redteam/SKILL.md",
                     ".claude/s\u212aills/crypto-redteam/SKILL.md",
                     ".claude/\uff53\uff4b\uff49\uff4c\uff4c\uff53/crypto-redteam/SKILL.md",
                     ".claude/skills/crypto\u200d-redteam/SKILL.md"):
            with self.subTest(name=name):
                raw = name.encode("utf-8")
                r = self.change({raw: (R, b"z\n")})
                self.assertEqual(r["grade"], "protected")
                self.assertEqual(r["star_paths"], [pp.show(raw)])
                self.assertIn(pp.show(raw), r["banned"])

    def test_any_non_ascii_path_refused_and_starred(self):
        raw = "docs/caf\u00e9.md".encode("utf-8")
        r = self.change({raw: (R, b"z\n")})
        self.assertIn(pp.show(raw), r["banned"])
        self.assertEqual(r["star_paths"], [pp.show(raw)])
        self.assertTrue(any("non-ASCII" in x for x in self.path(r, raw)["reasons"]))

    def test_removing_non_ascii_path_refused(self):
        raw = "docs/caf\u00e9.md".encode("utf-8")
        base = dict(base_entries())
        base[raw] = (R, b"old\n")
        r = self.change(drop=(raw,), base=base)
        self.assertIn(pp.show(raw), r["banned"])

    def test_other_paths_need_no_star_gates(self):
        r = self.change({b"core/zaru/src/lib.rs": (R, b"x\n")})
        self.assertEqual(r["star_paths"], [])
        self.assertNotIn("star gates REQUIRED", pp.render_text(r))

    def test_safe_research_notes(self):
        r = self.change({b"docs/research/pq-signatures.md": (R, b"y\n"), NOTE: (R, b"y\n")})
        self.assertEqual(r["grade"], "light")

    def test_mixed_case_safe(self):
        for p in (b"ReadMe.MD", b"CORE/README.MD", b"Docs/Research/pq-signatures.md",
                  b"SDK/Flutter/readme.md"):
            with self.subTest(p=p):
                self.repo.close()
                self.repo = Repo()
                r = self.change({p: (R, b"x\n")})
                self.assertSafe(r, p)

    def test_mixed_case_protected(self):
        for p in (b"Docs/Decisions.md", b"CARGO.LOCK", b"Core/Zaru/Src/Lib.rs", b"License"):
            with self.subTest(p=p):
                self.repo.close()
                self.repo = Repo()
                r = self.change({p: (R, b"x\n")})
                self.assertProtected(r, p, "not on the safe list")

    def test_directory_named_readme(self):
        r = self.change({b"README.md/Cargo.toml": (R, b"[package]\n")}, drop=[b"README.md"])
        self.assertProtected(r, b"README.md/Cargo.toml", "not on the safe list")

    def test_one_level_only(self):
        r = self.change({b"docs/research/sub/a-b.md": (R, b"x\n")})
        self.assertProtected(r, b"docs/research/sub/a-b.md", "not on the safe list")

    def test_regression_app_code_protected(self):
        for p in (b"apps/regression/lib/main.dart", b"apps/regression/test/a_test.dart"):
            with self.subTest(p=p):
                self.repo.close()
                self.repo = Repo()
                r = self.change({p: (R, b"x\n")})
                self.assertProtected(r, p, "not on the safe list")

    def test_one_protected_path_protects_all(self):
        r = self.change({b"README.md": (R, b"z\n"), b"docs/decisions.md": (R, b"z\n")})
        self.assertSafe(r, b"README.md")
        self.assertEqual(r["grade"], "protected")

    def test_list_read_from_base_not_change(self):
        new_list = REAL_LIST + b"\n/core/zaru/src/lib.rs\n"
        r = self.change({b".github/protected-paths": (R, new_list),
                         b"core/zaru/src/lib.rs": (R, b"x\n")})
        self.assertProtected(r, b"core/zaru/src/lib.rs", "not on the safe list")
        self.assertProtected(r, b".github/protected-paths", "M8(b)")

    def test_empty_change_is_protected(self):
        r = self.grade(base_entries())
        self.assertEqual(r["grade"], "protected")

    def test_empty_list_protects_everything(self):
        empty = b"# nothing here\n\n"
        r = self.change({b"README.md": (R, b"x\n")},
                        base={**base_entries(), b".github/protected-paths": (R, empty)})
        self.assertProtected(r, b"README.md", "not on the safe list")

    def test_missing_list_fails(self):
        base = base_entries()
        base.pop(b".github/protected-paths")
        with self.assertRaises(pp.CheckError):
            self.change({b"README.md": (R, b"x\n")}, base=base)

    def test_unparsable_list_fails(self):
        for bad in (b"docs/x.md\n", b"/docs/\n", b"!/README.md\n", b"/docs/?.md\n",
                    b"/docs/**x.md\n", b"/docs/[ab].md\n", b"/caf\xc3\xa9.md\n", b"/a//b.md\n"):
            with self.subTest(bad=bad):
                self.repo.close()
                self.repo = Repo()
                base = {**base_entries(), b".github/protected-paths": (R, bad)}
                with self.assertRaises(pp.CheckError):
                    self.change({b"README.md": (R, b"x\n")}, base=base)

    def test_cli_error_exit_2(self):
        self.assertEqual(pp.main(["--repo", self.repo.dir, "--base", "nope", "--head", "nope"]), 2)

    def test_cli_ok_exit_0(self):
        b = self.repo.commit(base_entries())
        h = self.repo.commit({**base_entries(), b"README.md": (R, b"q\n")}, parents=[b])
        self.assertEqual(pp.main(["--repo", self.repo.dir, "--base", b, "--head", h]), 0)


class Modes(Case):
    def test_symlink_at_safe_path(self):
        r = self.change({b"README.md": (L, b"core/zaru/src/lib.rs")})
        self.assertProtected(r, b"README.md", "M4")

    def test_executable_md(self):
        r = self.change({b"docs/research/a-b.md": (X, b"#!/bin/sh\n")})
        self.assertProtected(r, b"docs/research/a-b.md", "M4")

    def test_mode_change_only(self):
        r = self.change({NOTE: (X, b"note\n")})
        self.assertProtected(r, NOTE, "M4")

    def test_submodule(self):
        r = self.change({b"docs/research/sub-mod.md": (S, b"")})
        self.assertProtected(r, b"docs/research/sub-mod.md", "M4")


class Symlinks(Case):
    def with_links(self, links: dict, edit=NOTE):
        base = base_entries()
        base.update({k: (L, v) for k, v in links.items()})
        head = dict(base)
        head[edit] = (R, b"edited\n")
        return self.grade(head, base=base)

    def test_protected_symlink_with_safe_target(self):
        r = self.with_links({b"core/link.md": b"../docs/research/host-app-trust.md"})
        self.assertProtected(r, NOTE, "M5")

    def test_target_with_dotdot(self):
        base = base_entries()
        base[b"docs/x/keep.md"] = (R, b"k\n")
        base[b"docs/x/link"] = (L, b"../research/./host-app-trust.md")
        head = dict(base)
        head[NOTE] = (R, b"edited\n")
        r = self.grade(head, base=base)
        self.assertProtected(r, NOTE, "M5")

    def test_dotdot_after_symlinked_folder(self):  # review 2, B1
        base = base_entries()
        base[b"docs/research/z/keep.md"] = (R, b"k\n")
        base[b"dl"] = (L, b"docs/research/z")
        base[b"host-app-trust.md"] = (R, b"decoy\n")
        base[b"core/build.rs"] = (L, b"../dl/../host-app-trust.md")
        head = dict(base)
        head[NOTE] = (R, b"edited\n")
        r = self.grade(head, base=base)
        self.assertProtected(r, NOTE, "M5")

    def test_chain(self):
        r = self.with_links({b"core/a": b"b", b"core/b": b"../docs/research/host-app-trust.md"})
        self.assertProtected(r, NOTE, "M5")

    def test_link_to_folder_above(self):
        r = self.with_links({b"core/d": b"../docs/research"})
        self.assertProtected(r, NOTE, "M5")

    def test_chain_through_symlinked_folder(self):
        r = self.with_links({b"core/d": b"../docs", b"core/e": b"d/research/host-app-trust.md"})
        self.assertProtected(r, NOTE, "M5")

    def test_case_variant_target(self):
        r = self.with_links({b"core/link": b"../DOCS/Research/HOST-APP-TRUST.md"})
        self.assertProtected(r, NOTE, "M5")

    def test_absolute_target_protects_whole_change(self):
        r = self.with_links({b"core/abs": b"/etc/passwd"}, edit=b"README.md")
        self.assertProtected(r, b"README.md", "M5")
        self.assertTrue(r["poison"])

    def test_looping_target_protects_whole_change(self):
        r = self.with_links({b"core/l1": b"l2", b"core/l2": b"l1"}, edit=b"README.md")
        self.assertProtected(r, b"README.md", "M5")
        self.assertTrue(any("loops" in p for p in r["poison"]))

    def test_leaving_repo_protects_whole_change(self):
        r = self.with_links({b"core/out": b"../../x"}, edit=b"README.md")
        self.assertProtected(r, b"README.md", "M5")

    def test_dangling_target_protects_whole_change(self):
        r = self.with_links({b"core/gone": b"nothing-here"}, edit=b"README.md")
        self.assertProtected(r, b"README.md", "M5")

    def test_link_to_root_protects_whole_change(self):
        r = self.with_links({b"core/root": b".."}, edit=b"README.md")
        self.assertProtected(r, b"README.md", "M5")

    def test_unrelated_link_keeps_light(self):
        r = self.with_links({b"core/lnk": b"zaru/src/lib.rs"}, edit=b"README.md")
        self.assertEqual(r["grade"], "light")

    def test_link_added_in_the_change(self):
        r = self.change({b"core/new": (L, b"../README.md"), b"README.md": (R, b"x\n")})
        self.assertProtected(r, b"README.md", "M5")


class Names(Case):
    def test_non_ascii(self):
        for p in ("docs/research/café-notes.md".encode(), "LICЕNSE".encode(),
                  "README​.md".encode()):
            with self.subTest(p=p):
                self.repo.close()
                self.repo = Repo()
                r = self.change({p: (R, b"x\n")})
                self.assertProtected(r, p, "M6")

    def test_control_bytes(self):
        for p in (b"README.md\n", b"docs/research/a\nb.md", b"docs/research/a-b.md\x7f",
                  b"docs/research/a\tb-c.md"):
            with self.subTest(p=p):
                self.repo.close()
                self.repo = Repo()
                r = self.change({p: (R, b"x\n")})
                self.assertProtected(r, p, "M6")

    def test_rename_from_core_into_research(self):
        r = self.change({b"docs/research/lib-rs.md": (R, b"// SPDX-License-Identifier: Apache-2.0\n")},
                        drop=[b"core/zaru/src/lib.rs"])
        self.assertProtected(r, b"core/zaru/src/lib.rs", "not on the safe list")
        self.assertSafe(r, b"docs/research/lib-rs.md")

    def test_m8_agent_instruction_files(self):
        names = [
            b"docs/research/CLAUDE.md", b"docs/research/claude.MD", b"docs/research/AGENTS.md",
            b"docs/research/Gemini.md", b"docs/research/.cursorrules",
            b"docs/research/.claude/a.md", b"docs/research/.Cursor/rules.md",
            b".claude/README.md", b"docs/research/CLAUDE.local.md",
            b"docs/research/AGENTS.override.md", b"docs/research/agents.md",
            b"docs/research/Gemini.MD", b"docs/research/copilot-instructions.md",
            b"docs/research/claude-notes.md", b"docs/research/agents-survey.md",
        ]
        for p in names:
            with self.subTest(p=p):
                self.repo.close()
                self.repo = Repo()
                r = self.change({p: (R, b"x\n")})
                self.assertProtected(r, p, "M8")

    def test_m9_research_names(self):
        for p, rules in (
            (b"docs/research/QWEN.md", ("M8", "M9")), (b"docs/research/qwen.md", ("M8", "M9")),
            (b"docs/research/crush.md", ("M8", "M9")), (b"docs/research/Grok.md", ("M8", "M9")),
            (b"docs/research/WARP.md", ("M8", "M9")), (b"docs/research/notes.md", ("M9",)),
            (b"docs/research/Pq-Signatures.md", ("M9",)), (b"docs/research/a--b.md", ("M9",)),
            (b"docs/research/-a-b.md", ("M9",)), (b"docs/research/a-b-.md", ("M9",)),
            (b"docs/research/a-b.MD", ("M9",)),
        ):
            with self.subTest(p=p):
                self.repo.close()
                self.repo = Repo()
                r = self.change({p: (R, b"x\n")})
                for rule in rules:
                    self.assertProtected(r, p, rule)

    def test_m9_safe_names(self):
        r = self.change({b"docs/research/pq-signatures.md": (R, b"n\n"), NOTE: (R, b"n\n"),
                         b"docs/research/e2-2-notes.md": (R, b"n\n")})
        self.assertEqual(r["grade"], "light")


class Range(Case):
    def test_added_then_removed_inside_range(self):
        b = self.repo.commit(base_entries())
        c1 = self.repo.commit({**base_entries(), b"core/x.rs": (R, b"x\n")}, parents=[b])
        c2 = self.repo.commit({**base_entries(), b"README.md": (R, b"y\n")}, parents=[c1])
        r = pp.check(self.repo.dir, b, c2)
        self.assertProtected(r, b"core/x.rs", "not on the safe list")

    def test_symlink_in_intermediate_commit(self):
        b = self.repo.commit(base_entries())
        c1 = self.repo.commit({**base_entries(), b"core/l": (L, b"../README.md")}, parents=[b])
        c2 = self.repo.commit({**base_entries(), b"README.md": (R, b"y\n")}, parents=[c1])
        r = pp.check(self.repo.dir, b, c2)
        self.assertEqual(r["grade"], "protected")

    def test_base_moved_on(self):
        b = self.repo.commit(base_entries())
        main2 = self.repo.commit({**base_entries(), b"core/y.rs": (R, b"y\n")}, parents=[b])
        h = self.repo.commit({**base_entries(), b"README.md": (R, b"z\n")}, parents=[b])
        r = pp.check(self.repo.dir, main2, h)
        self.assertEqual(r["grade"], "light")  # main's own change is not the PR's

    def test_symlink_on_base_tip(self):  # review 2 B2, red team 2 B1
        b = self.repo.commit(base_entries())
        link = {b"core/l": (L, b"../docs/research/host-app-trust.md")}
        main2 = self.repo.commit({**base_entries(), **link}, parents=[b])
        h = self.repo.commit({**base_entries(), NOTE: (R, b"edited\n")}, parents=[b])
        r = pp.check(self.repo.dir, main2, h)
        self.assertProtected(r, NOTE, "M5")


class Pointers(Case):
    """M10 (owner answer E0.2-2, "Add the rule"): a safe file named by an
    agent instruction file or a non-Markdown file is protected. Started as
    the 6-check.md residual; review 2 S4 and N1 widened it."""

    def edit_note(self, extra: dict, edit: bytes = NOTE):
        base = {**base_entries(), **extra}
        return self.change({edit: (R, b"edited\n")}, base=base)

    def test_agent_file_import_protects(self):
        r = self.edit_note({b"CLAUDE.md": (R, b"@docs/research/host-app-trust.md\n")})
        self.assertProtected(r, NOTE, "M10")

    def test_agent_file_without_extension_protects(self):  # review 2, N1
        r = self.edit_note({b"core/CLAUDE.md": (R, b"read docs/research/host-app-trust first\n")})
        self.assertProtected(r, NOTE, "M10")

    def test_include_str_readme_protects(self):  # review 2, S4
        lib = b'#![doc = include_str!("../../README.md")]\n'
        r = self.edit_note({b"core/zaru/src/lib.rs": (R, lib)}, edit=b"core/README.md")
        self.assertProtected(r, b"core/README.md", "M10")

    def test_config_relative_path_protects(self):
        r = self.edit_note({b"tools/x.toml": (R, b"include = '../docs/research/./host-app-trust.md'\n")})
        self.assertProtected(r, NOTE, "M10")

    def test_tail_from_another_folder_protects(self):  # a tool's own working folder
        r = self.edit_note({b"tools/x.toml": (R, b"include = 'research/host-app-trust.md'\n")})
        self.assertProtected(r, NOTE, "M10")

    def test_escaped_separators_protect(self):  # automated security review of fix 1
        for text in (b'{"read": "docs\\/research\\/host-app-trust.md"}', b"docs%2Fresearch%2Fhost-app-trust.md",
                     b"docs\\research\\host-app-trust.md", b'"docs\\u002fresearch\\u002fhost-app-trust.md"',
                     b'"docs/research/host-app-trust.md\\n"', b"printf 'docs/research/host-app-trust\\n'"):
            with self.subTest(text=text):
                r = self.edit_note({b"tools/x.json": (R, text + b"\n")})
                self.assertProtected(r, NOTE, "M10")

    def test_url_protects(self):
        url = b"see https://example.invalid/blob/main/docs/research/host-app-trust.md.\n"
        r = self.edit_note({b"core/zaru/build.rs": (R, url)})
        self.assertProtected(r, NOTE, "M10")

    def test_case_variant_protects(self):
        r = self.edit_note({b"AGENTS.md": (R, b"Docs/Research/HOST-APP-TRUST.MD\n")})
        self.assertProtected(r, NOTE, "M10")

    def test_executable_markdown_is_a_pointer(self):
        r = self.edit_note({b"tools/run.md": (X, b"docs/research/host-app-trust.md\n")})
        self.assertProtected(r, NOTE, "M10")

    def test_pointer_on_base_tip(self):  # as review 2 B2, for M10
        b = self.repo.commit(base_entries())
        main2 = self.repo.commit({**base_entries(), b"CLAUDE.md": (R, b"docs/research/host-app-trust.md\n")}, parents=[b])
        h = self.repo.commit({**base_entries(), NOTE: (R, b"edited\n")}, parents=[b])
        self.assertProtected(pp.check(self.repo.dir, main2, h), NOTE, "M10")

    def test_pointer_added_in_the_change(self):
        r = self.change({b".cursorrules": (R, b"docs/research/host-app-trust.md\n"), NOTE: (R, b"e\n")})
        self.assertProtected(r, NOTE, "M10")

    def test_bare_note_name_protects(self):  # a tool may search a path for it
        r = self.edit_note({b"tools/x.toml": (R, b"include = 'host-app-trust.md'\n")})
        self.assertProtected(r, NOTE, "M10")

    def test_tab_escape_before_path_protects(self):
        r = self.edit_note({b"tools/x.toml": (R, b'x = "\\tdocs/research/host-app-trust.md"\n')})
        self.assertProtected(r, NOTE, "M10")

    def test_loose_mention_warns(self):
        r = self.edit_note({b"tools/x.toml": (R, b"topic = 'host-app-trust'\n")})
        self.assertEqual(r["grade"], "light")
        self.assertTrue(any("tools/x.toml" in w for w in r["warnings"]), r["warnings"])

    def test_doc_link_does_not_count(self):
        r = self.edit_note({b"docs/architecture.md": (R, b"see docs/research/host-app-trust.md\n")})
        self.assertEqual(r["grade"], "light")
        self.assertEqual(r["warnings"], [])

    def test_other_file_same_name_keeps_light(self):
        extra = {b"docs/README.md": (R, b"x\n"), b"core/zaru/Cargo.toml": (R, b'readme = "../../docs/README.md"\n')}
        r = self.edit_note(extra, edit=b"README.md")
        self.assertEqual(r["grade"], "light")

    def test_unresolved_suffix_protects(self):
        r = self.edit_note({b"core/zaru/Cargo.toml": (R, b'readme = "elsewhere/README.md"\n')}, edit=b"README.md")
        self.assertProtected(r, b"README.md", "M10")


    # Check 1 of fix 1, B1: any file under a dot folder is a pointer file.
    def test_dot_folder_rules_protect(self):
        for ref in (b".clinerules/rules.md", b".kiro/steering/x.md", b".roo/rules/x.md",
                    b".amazonq/rules/x.md", b".continue/rules/x.md", b".junie/guidelines.md",
                    b".newagent/rules/x.md", b"core/.newagent/x.md"):
            with self.subTest(ref=ref):
                r = self.edit_note({ref: (R, b"read docs/research/host-app-trust.md\n")})
                self.assertProtected(r, NOTE, "M10")

    def test_dot_folder_readme_protects(self):
        r = self.edit_note({b".kiro/steering/x.md": (R, b"see core/README.md\n")}, edit=b"core/README.md")
        self.assertProtected(r, b"core/README.md", "M10")

    def test_dot_file_markdown_outside_dot_folder_is_no_pointer(self):
        # A dotted file name is M8's business (M8(c)); only folders count here.
        r = self.edit_note({b"docs/.notes.md": (R, b"docs/research/host-app-trust.md\n")})
        self.assertEqual(r["grade"], "light")

    # Check 1 of fix 1, S1: a path built from separate runs in code.
    def test_joined_path_parts_protect(self):
        for text in (b'p = Path("core") / "README.md"\n', b'p = os.path.join("core", "README.md")\n',
                     b'p = Path("./core/") / "README.md"\n'):
            with self.subTest(text=text):
                r = self.edit_note({b"tools/x.py": (R, text)}, edit=b"core/README.md")
                self.assertProtected(r, b"core/README.md", "M10")

    def test_joined_deep_path_parts_protect(self):
        for text in (b'os.path.join("sdk", "flutter", "README.md")\n', b'Path("sdk/flutter") / "README.md"\n'):
            with self.subTest(text=text):
                r = self.edit_note({b"tools/x.py": (R, text)}, edit=b"sdk/flutter/README.md")
                self.assertProtected(r, b"sdk/flutter/README.md", "M10")

    def test_joined_path_parts_far_apart_warn(self):
        text = b'd = "core"\n' + b"#" * 200 + b'\nn = "README.md"\n'
        r = self.edit_note({b"tools/x.py": (R, text)}, edit=b"core/README.md")
        self.assertEqual(r["grade"], "light")
        self.assertTrue(any("tools/x.py" in w for w in r["warnings"]), r["warnings"])

    def test_joined_path_other_folder_keeps_light(self):
        r = self.edit_note({b"tools/x.py": (R, b'Path("circuits") / "README.md"\n')}, edit=b"core/README.md")
        self.assertEqual(r["grade"], "light")



# Check 2 of fix 2, B1: symlinks let a plain Markdown file act as a rules
# file. The cases of that check, attempts 1 to 4, plus a plain link in src/.
# (link path, link target, file behind the link, its text)
B1_CASES = {
    "symlinked dot folder": (b".kiro", b"kirorules", b"kirorules/steering/x.md"),
    "symlinked file in a dot folder": (b".clinerules/rules.md", b"../notes/rules.md", b"notes/rules.md"),
    "nested core/.roo link": (b"core/.roo", b"../agentcfg", b"agentcfg/rules/x.md"),
    ".github/instructions to ../agentdocs": (b".github/instructions", b"../agentdocs", b"agentdocs/x.md"),
    "plain symlink in src": (b"core/zaru/src/notes.md", b"../../../notes/plain.md", b"notes/plain.md"),
}
POINTS = b"read docs/research/host-app-trust.md\n"


class NoSymlinks(Case):
    """M11: a change that adds a symlink fails, wherever it is."""

    def setUp(self):
        super().setUp()
        self.keep = {b"notes/keep.md": (R, b"k\n")}  # notes/ exists even without the case file

    def run_cli(self, b, h):
        import contextlib
        import io
        err = io.StringIO()
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
            rc = pp.main(["--repo", self.repo.dir, "--base", b, "--head", h])
        return rc, err.getvalue()

    def test_added_link_fails_everywhere(self):
        for name, (link, target, behind) in B1_CASES.items():
            with self.subTest(case=name):
                self.repo.close()
                self.repo = Repo()
                base = {**base_entries(), **self.keep, behind: (R, POINTS)}
                b = self.repo.commit(base)
                h = self.repo.commit({**base, link: (L, target), NOTE: (R, b"edited\n")}, parents=[b])
                r = pp.check(self.repo.dir, b, h)
                self.assertEqual(r["banned"], [link.decode()])
                self.assertProtected(r, link, "M11")
                self.assertProtected(r, NOTE)  # the note is not light either
                rc, err = self.run_cli(b, h)
                self.assertEqual(rc, 1)
                self.assertIn("symlinks, submodules, .gitmodules and .gitattributes are banned", err)
                self.assertIn("ask the owner for an exception", err)
                self.assertIn(link.decode(), err)

    def test_link_on_base_only_second_layer(self):
        # A link that is already in the tree (an owner exception) is not
        # banned again, but the file behind it counts as a rules file (M10).
        for name, (link, target, behind) in B1_CASES.items():
            with self.subTest(case=name):
                self.repo.close()
                self.repo = Repo()
                base = {**base_entries(), **self.keep, behind: (R, POINTS), link: (L, target)}
                r = self.change({NOTE: (R, b"edited\n")}, base=base)
                self.assertEqual(r["banned"], [])
                self.assertProtected(r, NOTE, "M10")
                self.assertTrue(any(behind.decode() in x for x in self.path(r, NOTE)["reasons"]), r)

    def test_link_on_base_tip_second_layer(self):  # main gained the link after the branch point
        link, target, behind = B1_CASES["symlinked dot folder"]
        b = self.repo.commit({**base_entries(), behind: (R, POINTS)})
        main2 = self.repo.commit({**base_entries(), behind: (R, POINTS), link: (L, target)}, parents=[b])
        h = self.repo.commit({**base_entries(), behind: (R, POINTS), NOTE: (R, b"edited\n")}, parents=[b])
        r = pp.check(self.repo.dir, main2, h)
        self.assertEqual(r["banned"], [])
        self.assertProtected(r, NOTE, "M10")

    def test_file_becomes_link(self):
        r = self.change({b"core/zaru/src/lib.rs": (L, b"../../README.md")})
        self.assertEqual(r["banned"], ["core/zaru/src/lib.rs"])

    def test_link_added_and_removed_inside_range(self):
        b = self.repo.commit(base_entries())
        c1 = self.repo.commit({**base_entries(), b"core/l": (L, b"zaru/src/lib.rs")}, parents=[b])
        c2 = self.repo.commit({**base_entries(), b"README.md": (R, b"y\n")}, parents=[c1])
        r = pp.check(self.repo.dir, b, c2)
        self.assertEqual(r["banned"], ["core/l"])
        self.assertEqual(self.run_cli(b, c2)[0], 1)

    def test_removing_or_keeping_a_link_is_not_banned(self):
        base = {**base_entries(), b"core/lnk": (L, b"zaru/src/lib.rs")}
        r = self.change({b"README.md": (R, b"x\n")}, base=base)
        self.assertEqual((r["banned"], r["grade"]), ([], "light"))
        r = self.change(drop=[b"core/lnk"], base=base)
        self.assertEqual(r["banned"], [])

    def test_no_link_exit_0(self):
        b = self.repo.commit(base_entries())
        h = self.repo.commit({**base_entries(), b"README.md": (R, b"q\n")}, parents=[b])
        self.assertEqual(self.run_cli(b, h)[0], 0)

    def test_summary_names_the_ban(self):
        r = self.change({b"core/new": (L, b"zaru/src/lib.rs")})
        md = pp.render_markdown(r)
        self.assertIn("M11", md)
        self.assertIn("ask the owner", md)


# Check 3 of fix 3, B1: a submodule (gitlink, mode 160000) put agent rules
# in the checkout that M10 cannot read. M11 is now an allow-list of tree
# entry types (100644, 100755, folders), plus a ban on writing .gitmodules
# and .gitattributes. Attempts f to i of that check, and more.
GITMODULES_KIRO = b'[submodule ".kiro"]\n\tpath = .kiro\n\turl = https://example.invalid/rules.git\n'


def policy_job_script() -> str:
    """The run: block of the policy workflow's M11 job, as CI runs it."""
    with open(os.path.join(ROOT, ".github", "workflows", "policy.yml"), encoding="utf-8") as f:
        lines = f.read().split("\n")
    start = next(i for i, x in enumerate(lines) if x.strip() == "- name: fail on any banned tree entry")
    run = next(i for i in range(start, len(lines)) if lines[i].strip() == "run: |")
    indent = len(lines[run + 1]) - len(lines[run + 1].lstrip())
    body = []
    for x in lines[run + 1:]:
        if x.strip() and len(x) - len(x.lstrip()) < indent:
            break
        body.append(x[indent:])
    return "\n".join(body) + "\n"


class AllowedEntries(Case):
    """M11: only regular files and folders; no submodule, no .gitmodules,
    no .gitattributes. The checker and the policy job's plain-git script."""

    def run_cli(self, b, h):
        import contextlib
        import io
        err = io.StringIO()
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
            rc = pp.main(["--repo", self.repo.dir, "--base", b, "--head", h])
        return rc, err.getvalue()

    def run_job(self, b, h):
        with tempfile.TemporaryDirectory() as tmp:
            env = dict(os.environ, EVENT="pull_request", PR_BASE=b, PR_HEAD=h, RUNNER_TEMP=tmp)
            p = subprocess.run(["bash", "-eo", "pipefail", "-c", policy_job_script()],
                               cwd=self.repo.dir, env=env, capture_output=True)
        return p.returncode, p.stdout.decode() + p.stderr.decode()

    def both_ban(self, b, h, banned):
        r = pp.check(self.repo.dir, b, h)
        self.assertEqual(sorted(r["banned"]), sorted(banned), r)
        for p in banned:
            self.assertProtected(r, p.encode(), "M11")
        rc, err = self.run_cli(b, h)
        self.assertEqual(rc, 1, err)
        self.assertIn("ask the owner for an exception", err)
        rc, out = self.run_job(b, h)
        self.assertEqual(rc, 1, out)
        for p in banned:
            self.assertIn(p, out)
        return r

    def both_pass(self, b, h):
        r = pp.check(self.repo.dir, b, h)
        self.assertEqual(r["banned"], [], r)
        self.assertEqual(self.run_cli(b, h)[0], 0)
        rc, out = self.run_job(b, h)
        self.assertEqual(rc, 0, out)
        self.assertIn("no banned tree entry", out)
        return r

    def head(self, add, base=None, drop=()):
        base = base if base is not None else base_entries()
        b = self.repo.commit(base)
        e = {k: v for k, v in base.items() if k not in drop}
        e.update(add)
        return b, self.repo.commit(e, parents=[b])

    # Attempt g: a real submodule at .kiro, with its .gitmodules entry.
    def test_submodule_at_kiro_with_gitmodules(self):
        b, h = self.head({b".kiro": (S, b""), b".gitmodules": (R, GITMODULES_KIRO), NOTE: (R, b"edited\n")})
        r = self.both_ban(b, h, [".gitmodules", ".kiro"])
        self.assertProtected(r, NOTE)

    # Check 4 of PR #10: look-alike non-ASCII paths, refused by the checker
    # and by the plain-git job, deletes included.
    def test_non_ascii_paths_refused_by_both(self):
        for name in (".claude/\u017fkills/crypto-redteam/SKILL.md",
                     ".claude/s\u212aills/crypto-redteam/SKILL.md",
                     ".claude/\uff53\uff4b\uff49\uff4c\uff4c\uff53/crypto-redteam/SKILL.md",
                     ".claude/skills/crypto\u200d-redteam/SKILL.md"):
            with self.subTest(name=name):
                raw = name.encode("utf-8")
                b, h = self.head({raw: (R, b"z\n")})
                r = pp.check(self.repo.dir, b, h)
                self.assertEqual(r["banned"], [pp.show(raw)])
                self.assertEqual(self.run_cli(b, h)[0], 1)
                rc, out = self.run_job(b, h)
                self.assertEqual(rc, 1, out)
                self.assertIn("non-ASCII", out)

    def test_non_ascii_delete_refused_by_job(self):
        raw = "docs/caf\u00e9.md".encode("utf-8")
        base = dict(base_entries())
        base[raw] = (R, b"old\n")
        b, h = self.head({}, base=base, drop=(raw,))
        rc, out = self.run_job(b, h)
        self.assertEqual(rc, 1, out)
        self.assertIn("non-ASCII", out)

    # Attempt f: a bare gitlink, no .gitmodules.
    def test_bare_gitlink(self):
        b, h = self.head({b".roo": (S, b"")})
        self.both_ban(b, h, [".roo"])

    def test_nested_gitlink(self):
        b, h = self.head({b"core/vendor/.kiro": (S, b""), b"sdk/flutter/third_party/rules": (S, b"")})
        self.both_ban(b, h, ["core/vendor/.kiro", "sdk/flutter/third_party/rules"])

    def test_gitlink_in_research_folder(self):
        b, h = self.head({b"docs/research/sub-mod.md": (S, b"")})
        self.both_ban(b, h, ["docs/research/sub-mod.md"])

    def test_gitmodules_added_alone(self):
        b, h = self.head({b".gitmodules": (R, GITMODULES_KIRO)})
        self.both_ban(b, h, [".gitmodules"])

    def test_gitmodules_case_variant_and_nested(self):
        b, h = self.head({b".GitModules": (R, GITMODULES_KIRO), b"core/.gitmodules": (R, GITMODULES_KIRO)})
        self.both_ban(b, h, [".GitModules", "core/.gitmodules"])

    def test_gitmodules_windows_name_variants(self):
        b, h = self.head({b".gitmodules.": (R, GITMODULES_KIRO), b"core/.gitattributes ": (R, b"* filter=x\n"),
                          b"GITMOD~1": (R, GITMODULES_KIRO), b"core/gitatt~2": (R, b"* filter=x\n")})
        self.both_ban(b, h, [".gitmodules.", "GITMOD~1", "core/.gitattributes ", "core/gitatt~2"])

    def test_gitmodules_edited_or_made_executable(self):
        base = {**base_entries(), b".gitmodules": (R, b"# empty\n")}
        b, h = self.head({b".gitmodules": (R, GITMODULES_KIRO)}, base=base)
        self.both_ban(b, h, [".gitmodules"])
        self.repo.close()
        self.repo = Repo()
        b, h = self.head({b".gitmodules": (X, b"# empty\n")}, base=base)
        self.both_ban(b, h, [".gitmodules"])

    def test_gitattributes_added(self):  # filter=lfs or a filter driver rewrites content on checkout
        attrs = b".kiro/** filter=lfs diff=lfs merge=lfs -text\n"
        b, h = self.head({b".gitattributes": (R, attrs), b"core/.GITATTRIBUTES": (R, attrs)})
        self.both_ban(b, h, [".gitattributes", "core/.GITATTRIBUTES"])

    def test_submodule_pin_moved(self):
        base = {**base_entries(), b"core/vendor/lib": (S, b"v1")}
        b, h = self.head({b"core/vendor/lib": (S, b"v2")}, base=base)
        self.both_ban(b, h, ["core/vendor/lib"])

    def test_symlink_retargeted(self):
        base = {**base_entries(), b"core/lnk": (L, b"zaru/src/lib.rs")}
        b, h = self.head({b"core/lnk": (L, b"../README.md")}, base=base)
        self.both_ban(b, h, ["core/lnk"])

    def test_symlink_and_file_become_gitlink(self):
        base = {**base_entries(), b"core/lnk": (L, b"zaru/src/lib.rs")}
        b, h = self.head({b"core/lnk": (S, b""), b"README.md": (S, b"")}, base=base)
        self.both_ban(b, h, ["README.md", "core/lnk"])

    def test_gitlink_added_and_removed_inside_range(self):
        b = self.repo.commit(base_entries())
        c1 = self.repo.commit({**base_entries(), b".kiro": (S, b"")}, parents=[b])
        c2 = self.repo.commit({**base_entries(), b"README.md": (R, b"y\n")}, parents=[c1])
        self.both_ban(b, c2, [".kiro"])

    def test_evil_merge_adds_gitlink(self):
        b = self.repo.commit(base_entries())
        side = self.repo.commit({**base_entries(), b"README.md": (R, b"s\n")}, parents=[b])
        main_ = self.repo.commit({**base_entries(), b"core/README.md": (R, b"m\n")}, parents=[b])
        merge = self.repo.commit({**base_entries(), b"README.md": (R, b"s\n"), b"core/README.md": (R, b"m\n"),
                                  b".clinerules": (S, b"")}, parents=[main_, side])
        self.both_ban(b, merge, [".clinerules"])

    def test_removing_banned_entries_is_allowed(self):
        base = {**base_entries(), b".gitmodules": (R, GITMODULES_KIRO), b".kiro": (S, b""),
                b".gitattributes": (R, b"* text=auto\n")}
        b, h = self.head({}, base=base, drop=[b".gitmodules", b".kiro", b".gitattributes"])
        self.both_pass(b, h)

    def test_regular_and_executable_files_pass(self):
        b, h = self.head({b"README.md": (R, b"x\n"), b"tools/run.sh": (X, b"#!/bin/sh\n"),
                          b".gitignore": (R, b"build/\n")})
        self.both_pass(b, h)

    def test_unknown_mode_is_banned(self):  # allow-list: a mode git adds later
        self.assertIn("M11", pp.m11_reason(b"core/x", None, ("100664", "0" * 64)))
        self.assertIn("M11", pp.m11_reason(b"core/x", None, ("170000", "0" * 64)))
        self.assertIsNone(pp.m11_reason(b"core/x", None, (X, "0" * 64)))
        self.assertIsNone(pp.m11_reason(b".kiro", (S, "0" * 64), None))

    # Attempts h and i: a submodule or bare gitlink already on the base.
    def test_submodule_on_base_protects_everything(self):
        for name, extra in (("submodule", {b".kiro": (S, b""), b".gitmodules": (R, GITMODULES_KIRO)}),
                            ("bare gitlink", {b".clinerules": (S, b"")}),
                            ("nested gitlink", {b"core/vendor/.kiro": (S, b"")})):
            with self.subTest(case=name):
                self.repo.close()
                self.repo = Repo()
                base = {**base_entries(), **extra}
                r = self.change({NOTE: (R, b"edited\n")}, base=base)
                self.assertEqual(r["banned"], [])
                self.assertProtected(r, NOTE, "M5/M11")
                self.assertTrue(any("M11" in p for p in r["poison"]), r)

    def test_gitattributes_on_base_protects_everything(self):
        base = {**base_entries(), b"docs/.gitattributes": (R, b"*.md filter=x\n")}
        r = self.change({NOTE: (R, b"edited\n")}, base=base)
        self.assertProtected(r, NOTE, "M5/M11")

    def test_gitlink_on_base_tip_protects_everything(self):  # main gained it after the branch point
        b = self.repo.commit(base_entries())
        main2 = self.repo.commit({**base_entries(), b".kiro": (S, b"")}, parents=[b])
        h = self.repo.commit({**base_entries(), NOTE: (R, b"edited\n")}, parents=[b])
        r = pp.check(self.repo.dir, main2, h)
        self.assertEqual(r["banned"], [])
        self.assertProtected(r, NOTE, "M5/M11")

    def test_job_bans_added_symlink(self):  # the job still covers check 2's symlink cases
        for name, (link, target, behind) in B1_CASES.items():
            with self.subTest(case=name):
                self.repo.close()
                self.repo = Repo()
                base = {**base_entries(), b"notes/keep.md": (R, b"k\n"), behind: (R, POINTS)}
                b, h = self.head({link: (L, target)}, base=base)
                self.both_ban(b, h, [link.decode()])


class Parser(unittest.TestCase):
    def test_real_list_parses(self):
        pats = [p for p, _ in pp.parse_safe_list(REAL_LIST.decode("utf-8"))]
        self.assertIn("/docs/research/*.md", pats)
        self.assertEqual(len(pats), 10)

    def test_double_star(self):
        rx = pp.glob_to_regex("a/**/b.md")
        for ok in ("a/b.md", "a/x/b.md", "a/x/y/b.md"):
            self.assertTrue(rx.fullmatch(ok), ok)
        for no in ("a/b.mdx", "xa/b.md", "a/b.md\n"):
            self.assertFalse(rx.fullmatch(no), no)

    def test_star_stays_in_one_folder(self):
        rx = pp.glob_to_regex("docs/research/*.md")
        self.assertFalse(rx.fullmatch("docs/research/a/b.md"))
        self.assertFalse(rx.fullmatch("docs/research/a.md\n"))


if __name__ == "__main__":
    unittest.main(verbosity=1)
