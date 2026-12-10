#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Tests for tools/git-hooks/pre-commit and .github/gitleaks.toml.
Run: python3 tools/test_pre_commit.py   (needs gitleaks on PATH:
sh tools/install-gitleaks.sh <folder>)

Secrets, local paths and personal emails in this file are built from parts
at run time, so the file itself passes the checks it tests.
"""

import importlib.machinery
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
HOOK = os.path.join(HERE, "git-hooks", "pre-commit")
CONFIG = os.path.join(ROOT, ".github", "gitleaks.toml")

_loader = importlib.machinery.SourceFileLoader("pre_commit_hook", HOOK)
_spec = importlib.util.spec_from_loader("pre_commit_hook", _loader)
hook = importlib.util.module_from_spec(_spec)
_loader.exec_module(hook)

U = "/" + "Users" + "/"
H = "/" + "home" + "/"
AT = "@"
# A GitHub personal access token shape (gitleaks rule github-pat).
FAKE_PAT = "gh" + "p_" + "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3z5A"
# The crate-name line gitleaks flagged in the version audit.
LIBCRUX_LINE = ("| `hax-lib` | 0.4.2 | Newest in its semver line; newer line 0.5.0 not "
                "accepted by libcrux-intrinsics, libcrux-ml-kem, libcrux-" + "secrets, "
                "libcrux-sha3. |\n")
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t" + AT + "example.invalid",
           GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t" + AT + "example.invalid",
           GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
for _k in ("GITLEAKS_CONFIG", "GITLEAKS_CONFIG_TOML"):
    ENV.pop(_k, None)


class LocalPaths(unittest.TestCase):
    def test_flags_unix_and_windows_homes(self):
        for text in (U + "alice/dev/x", "cd " + H + "bob/src", "`" + U + "a.b-c_d/`",
                     "file://" + U + "carol/x", "C:" + "\\" + "Users" + "\\" + "dave\\x",
                     "c:" + "\\\\" + "users" + "\\\\" + "erin", "D:/" + "Users" + "/frank/x",
                     '"' + U + "gina" + '"', U + "henry"):
            self.assertTrue(hook.find_local_paths(text), text)

    def test_leaves_web_addresses_placeholders_and_routes(self):
        for text in ("https://khoury.northeastern.edu" + H + "alina/papers/x.pdf",
                     "https://example.org/api" + U + "42/", "GET /users/42/keys",
                     U + "<name>/", H + "<name>/", U + "user/x", H + "runner/work",
                     "the " + U + " folder", "~/dev/zaru", "../home/x", "docs" + U + "x"):
            self.assertEqual(hook.find_local_paths(text), [], text)


class Emails(unittest.TestCase):
    def test_flags_personal_addresses(self):
        for text in ("mail me at jane.doe" + AT + "gmail.com", "<x" + AT + "corp.co.uk>",
                     "a+b" + AT + "sub.domain.io", "noreplyx" + AT + "gmail.com"):
            self.assertTrue(hook.find_bad_emails(text), text)

    def test_allows_noreply_reserved_and_listed(self):
        for text in ("1+x" + AT + "users.noreply.github.com", "noreply" + AT + "anthropic.com",
                     "no-reply" + AT + "x.org", "t" + AT + "example.invalid",
                     "a" + AT + "example.com", "b" + AT + "mail.example.org",
                     "c" + AT + "host.test", "enc" + AT + "nsa.gov",
                     "crypt" + AT + "bis.doc.gov", "git" + AT + "github.com:zaru-knowledge/zaru",
                     "actions/checkout" + AT + "3d3c42e5aac5ba805825", "pkg" + AT + "1.2.3",
                     "@zaru/core", "x" + AT + "localhost"):
            self.assertEqual(hook.find_bad_emails(text), [], text)


class Patch(unittest.TestCase):
    def test_added_lines_only_with_line_numbers(self):
        patch = ("diff --git a/d.md b/d.md\n--- a/d.md\n+++ b/d.md\n"
                 "@@ -3,0 +4,2 @@\n-gone " + U + "old/\n+fine\n+see " + U + "zed/x\n")
        found = hook.check_patch(patch, "c1")
        self.assertEqual(len(found), 1)
        self.assertIn("d.md:5", found[0])
        self.assertIn(U + "zed", found[0])

    def test_added_line_that_looks_like_a_header(self):
        patch = ("diff --git a/d.md b/d.md\n--- a/d.md\n+++ b/d.md\n"
                 "@@ -0,0 +1 @@\n+++ " + U + "zed/x\n")
        self.assertEqual(len(hook.check_patch(patch, "c1")), 1)

    def test_path_of_file_is_checked(self):
        names = "ok.md\0notes/from-" + "z" + AT + "gmail.com.md\0.GitLeaksIgnore\0"
        self.assertEqual(len(hook.check_paths(names, "c1")), 2)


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

    def git(self, *args, env=None):
        return subprocess.run(("git",) + args, cwd=self.dir, env=env or ENV, check=True,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def rev(self, ref):
        return self.git("rev-parse", ref).stdout.decode().strip()

    def write(self, name, text):
        path = os.path.join(self.dir, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(text)

    def commit(self, name, text, msg="docs: add", env=None):
        self.write(name, text)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg, env=env)
        return self.rev("HEAD")

    def run_hook(self, *args, env=None):
        return subprocess.run((sys.executable, HOOK) + args, cwd=self.dir, env=env or ENV,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def range_exit(self):
        return self.run_hook("--range", self.base, self.rev("HEAD")).returncode

    # --range (CI)
    def test_range_clean(self):
        self.commit("a.md", "plain text, t" + AT + "example.invalid\n")
        self.assertEqual(self.range_exit(), 0)

    def test_range_secret(self):
        self.commit("a.md", "token = " + FAKE_PAT + "\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_secret_removed_in_a_later_commit_still_fails(self):
        self.commit("a.md", "token = " + FAKE_PAT + "\n")
        self.commit("a.md", "gone\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_secret_with_inline_allow_still_fails(self):
        self.commit("a.md", "token = " + FAKE_PAT + "  # gitleaks" + ":allow\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_gitleaksignore_is_ignored(self):
        self.commit("a.md", "token = " + FAKE_PAT + "\n")
        out = subprocess.run(["gitleaks", "git", "--config", CONFIG, "--no-banner",
                              "--report-format", "json", "--report-path", "-", self.dir],
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=ENV)
        import json
        prints = [f["Fingerprint"] for f in json.loads(out.stdout.decode() or "[]")]
        self.assertTrue(prints)
        self.commit(".gitleaksignore", "\n".join(prints) + "\n")
        r = self.run_hook("--range", self.base, self.rev("HEAD"))
        self.assertEqual(r.returncode, 1)
        err = r.stderr.decode()
        self.assertIn("gitleaks found a possible secret", err)  # gitleaks itself
        self.assertIn("gitleaks ignore file", r.stdout.decode())  # and the path rule

    def test_range_libcrux_crate_name_allowed(self):
        self.commit("docs/audit.md", LIBCRUX_LINE)
        self.assertEqual(self.range_exit(), 0)

    def test_range_allow_list_is_narrow(self):
        self.commit("docs/audit.md", 'api_key = "libcrux-' + 'secrets9Xk2Lq7Vw3Rt8Zp4Jm6Hn"\n')
        self.assertEqual(self.range_exit(), 1)

    def test_range_local_path(self):
        self.commit("a.md", "built in " + U + "someone/dev\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_email_in_file(self):
        self.commit("a.md", "contact someone" + AT + "gmail.com\n")
        self.assertEqual(self.range_exit(), 1)

    def test_range_author_email(self):
        env = dict(ENV, GIT_AUTHOR_EMAIL="someone" + AT + "gmail.com")
        self.commit("a.md", "x\n", env=env)
        self.assertEqual(self.range_exit(), 1)

    def test_range_message(self):
        self.commit("a.md", "x\n", msg="docs: from " + H + "someone/x")
        self.assertEqual(self.range_exit(), 1)

    def test_range_merge_commit_is_checked(self):
        self.git("switch", "-q", "-c", "side")
        self.commit("b.md", "side\n")
        self.git("switch", "-q", "main")
        self.commit("c.md", "main\n")
        self.git("merge", "-q", "--no-ff", "--no-commit", "side")
        self.write("evil.md", "token = " + FAKE_PAT + "\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "chore: merge")
        self.assertEqual(self.range_exit(), 1)

    def test_range_binary_and_empty_file_paths_are_checked(self):
        path = os.path.join(self.dir, "blob-" + "z" + AT + "gmail.com.bin")
        with open(path, "wb") as f:
            f.write(b"\x00\x01\x02binary")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "docs: binary")
        self.assertEqual(self.range_exit(), 1)

    def test_range_binary_blob_content_is_scanned(self):
        for content in (b"\x00\x01" + (U + "someone/x").encode() + b"\x00",
                        b"\x00\x01token = " + FAKE_PAT.encode() + b"\n\x00"):
            with open(os.path.join(self.dir, "blob.bin"), "wb") as f:
                f.write(content)
            self.git("add", "-A")
            self.git("commit", "-q", "-m", "docs: binary")
            self.assertEqual(self.range_exit(), 1, content)
            self.git("reset", "-q", "--hard", self.base)

    def test_range_empty_file_path_is_checked(self):
        self.commit("empty-" + "z" + AT + "gmail.com.md", "")
        self.assertEqual(self.range_exit(), 1)

    def message_exit(self, text):
        self.commit("a.md", "x\n")
        msg = os.path.join(self.dir, ".git", "pr-message")
        with open(msg, "w") as f:
            f.write(text)
        return self.run_hook("--range", self.base, self.rev("HEAD"),
                             "--message-file", msg).returncode

    def test_pull_request_message_clean(self):
        self.assertEqual(self.message_exit("ci: x\n\nBody.\nnoreply" + AT + "anthropic.com\n"), 0)

    def test_pull_request_message_email(self):
        self.assertEqual(self.message_exit("ci: x\n\nping someone" + AT + "gmail.com\n"), 1)

    def test_pull_request_message_local_path(self):
        self.assertEqual(self.message_exit("ci: x\n\nlog at " + U + "someone/x\n"), 1)

    def test_pull_request_message_secret(self):
        self.assertEqual(self.message_exit("ci: x\n\ntoken = " + FAKE_PAT + "\n"), 1)

    def test_range_missing_base_fails_closed(self):
        self.assertEqual(self.run_hook("--range", "0" * 64, self.base).returncode, 2)

    def test_range_uses_base_config(self):
        # A change that empties the allow-list cannot pass by itself:
        # the base config is used. Here the change weakens the config by
        # allowing every finding; the secret must still fail.
        self.commit(".github/gitleaks.toml",
                    "[extend]\nuseDefault = true\n[[allowlists]]\nregexes = ['''.*''']\n")
        self.commit("a.md", "token = " + FAKE_PAT + "\n")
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
                got = hook.run_gitleaks(f.read(), ["--log-opts", "no-such-ref..HEAD"], self.dir)
        finally:
            os.chdir(cwd)
        self.assertEqual(got, 2)

    # staged (local hook)
    def test_staged_clean(self):
        self.write("a.md", "ok\n")
        self.git("add", "-A")
        self.assertEqual(self.run_hook().returncode, 0)

    def test_staged_secret(self):
        self.write("a.md", "token = " + FAKE_PAT + "\n")
        self.git("add", "-A")
        self.assertEqual(self.run_hook().returncode, 1)

    def test_staged_local_path(self):
        self.write("a.md", H + "someone/x\n")
        self.git("add", "-A")
        self.assertEqual(self.run_hook().returncode, 1)

    def test_staged_identity(self):
        self.write("a.md", "ok\n")
        self.git("add", "-A")
        env = dict(ENV, GIT_AUTHOR_EMAIL="someone" + AT + "gmail.com")
        self.assertEqual(self.run_hook(env=env).returncode, 1)

    def test_installed_as_hook_blocks_commit(self):
        hooks = self.git("rev-parse", "--git-path", "hooks").stdout.decode().strip()
        dest = os.path.join(self.dir, hooks, "pre-commit")
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        shutil.copy(HOOK, dest)
        os.chmod(dest, 0o755)
        self.write("a.md", "token = " + FAKE_PAT + "\n")
        self.git("add", "-A")
        r = subprocess.run(("git", "commit", "-q", "-m", "docs: x"), cwd=self.dir, env=ENV,
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertNotEqual(r.returncode, 0)


class RealRepoFile(unittest.TestCase):
    def test_version_audit_line_passes_config(self):
        path = os.path.join(ROOT, "docs", "reviews", "e1.1-library-adr", "4-version-audit.md")
        if not _have_gitleaks():
            self.fail("gitleaks is not on PATH: sh tools/install-gitleaks.sh <folder>")
        r = subprocess.run(["gitleaks", "dir", "--config", CONFIG, "--no-banner",
                            "--log-level", "warn", path],
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=ENV)
        self.assertEqual(r.returncode, 0, r.stderr.decode(errors="replace"))


if __name__ == "__main__":
    unittest.main()
