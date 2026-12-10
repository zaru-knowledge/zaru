#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Red-team PoCs for PR #12 (secret-scan-vectors, tip 6873ed9).
Report: docs/reviews/secret-scan-vectors/1-redteam.md.

Each test asserts what the scan SHOULD do (exit 1, the secret is found).
A test that fails at the tip is a reproduced bypass. Set PR12_HOOK to
another copy of tools/git-hooks/pre-commit (for example main's) to compare.
Run: python3 tools/test_redteam_pr12.py   (gitleaks 8.30.1 on PATH)

Secrets here are built from parts at run time so this file passes the scan.
"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pre_commit as t  # noqa: E402

if os.environ.get("PR12_HOOK"):
    t.HOOK = os.environ["PR12_HOOK"]

VEC = "core/zaru/tests/vectors/wycheproof/"
# gitleaks' default global allow-list has the unanchored path regex
# '''Database.refactorlog''' ("." is any character). This name fits
# VECTOR_PATH and the gitleaks.toml path entry.
REFACTOR = VEC + "Database_refactorlog.json"
PEM = ("-----BEGIN " + "PRIVATE KEY-----\n"
       "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7VJTUt9Us8cKj\n"
       "MzEfYyjiWA4R4/M2bS1GB4t7NXp98C3SC6dVMvDuictGeurT8jNbvJZHtCSuYEvu\n"
       "NMoSfm76oqFvAp8Gy0iz5sxjZmSnXyCdPEovGhLa0VzMaQ8s+CLOyS56YyCFGeJZ\n"
       "-----END " + "PRIVATE KEY-----\n")
# Real-world secrets that are hex digits only (shapes, not live values).
HEX32 = "8f3a" + "1c9e" + "77d2" + "4b06" + "a5e1" + "93cf" + "0d48" + "e2b7"
HEX64 = HEX32 + "c41f" + "9a07" + "5e3d" + "b2c8" + "6f19" + "d0a4" + "73e5" + "18bc"
HEX_LINES = (
    '"twilio_auth_token": "' + HEX32 + '",\n',
    '"datadog_api_key": "' + HEX32 + '",\n',
    '"private_key": "' + HEX64 + '",\n',          # e.g. an Ethereum / raw AES-256 key
    'secret_key_base = ' + HEX64 + HEX64 + '\n',  # Rails session secret
    '"password": "' + HEX32 + '",\n',
)


class Bypass(t.Repo):
    def run_hook(self, *args, argv0=None, **kw):
        # Repo.run_hook binds HOOK at import time; read it at call time so
        # PR12_HOOK takes effect.
        return super().run_hook(*args, argv0=argv0 or t.HOOK, **kw)

    # B1: default path allow-list entry inside the vector shape.
    def test_b1_range_pat_in_refactorlog_vector_file(self):
        self.commit(REFACTOR, t.SECRET_LINE + "\n")
        r = self.range_run()
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)

    def test_b1_range_private_key_in_refactorlog_vector_file(self):
        self.commit(VEC + "xDatabase-refactorlog.txt", PEM)
        r = self.range_run()
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)

    def test_b1_staged_pat_in_refactorlog_vector_file(self):
        self.write(REFACTOR, t.SECRET_LINE + "\n")
        self.git("add", "-A")
        r = self.run_hook()
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)

    def test_b1_pre_push_pat_in_refactorlog_vector_file(self):
        self.commit(REFACTOR, t.SECRET_LINE + "\n")
        stdin = ("refs/heads/x %s refs/heads/x %s\n" % (self.rev("HEAD"), "0" * 64)).encode()
        r = self.run_hook("origin", "url", argv0=self.install("pre-push"), stdin=stdin)
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)

    # Control: the hook's own path and email checks do not use gitleaks.
    def test_b1_control_email_and_path_still_caught(self):
        for text in ("built in " + t.LOCAL + "\n", "contact " + t.PERSONAL + "\n"):
            self.git("reset", "-q", "--hard", self.base)
            self.commit(REFACTOR, text)
            self.assertEqual(self.range_exit(), 1, text)

    # B1, same file outside the vector folders: caught (forms scan writes
    # it under a neutral name). Shows the bypass comes from VECTOR_PATH.
    def test_b1_control_refactorlog_outside_vectors_caught(self):
        self.commit("docs/Database_refactorlog.json", t.SECRET_LINE + "\n")
        self.assertEqual(self.range_exit(), 1)

    # S1: a real secret that happens to be hex passes in a vector file
    # under ANY key name, any length.
    def test_s1_hex_real_secrets_in_vector_file(self):
        passed = []
        for line in HEX_LINES:
            for path in (VEC + "aes_gcm_siv_test.json",
                         "core/zaru/tests/vectors/nist-cavp/x.rsp"):
                self.git("reset", "-q", "--hard", self.base)
                self.commit(path, line)
                if self.range_exit() != 1:
                    passed.append((path.rsplit("/", 1)[1], line.split("=")[0].split(":")[0]))
        self.assertEqual(passed, [])


    # Probes that held (no bypass found); kept as regression tests.
    def test_p_path_tricks_hold(self):
        for path in (VEC.replace("wycheproof", "wychepr\u043e\u043ef") + "a.json",  # Cyrillic o
                     VEC + "a.JSON", VEC + "A.Json", VEC + "a.bin", VEC + "a.json.gz",
                     VEC + "a.json~", VEC + "a.json ", VEC + "\u0430.json",
                     "core/Zaru/tests/vectors/wycheproof/a.json"):
            self.git("reset", "-q", "--hard", self.base)
            self.commit(path, t.VEC_JSON_LINE)
            self.assertEqual(self.range_exit(), 1, path)

    def test_p_symlink_at_vector_path(self):
        os.makedirs(os.path.join(self.dir, VEC), exist_ok=True)
        os.symlink(t.SECRET_LINE, os.path.join(self.dir, VEC + "a.json"))
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "docs: add")
        self.assertEqual(self.range_exit(), 1)

    def test_p_encoded_token_in_vector_file(self):
        for line in ('"key": "%67hp_' + t.FAKE_PAT[4:] + '",\n',
                     '"key": "&#103;hp_' + t.FAKE_PAT[4:] + '",\n'):
            self.git("reset", "-q", "--hard", self.base)
            self.commit(VEC + "aes_gcm_siv_test.json", t.VEC_JSON_LINE + line)
            self.assertEqual(self.range_exit(), 1, line)


if __name__ == "__main__":
    # Only this file's PoCs, not the Repo tests inherited from test_pre_commit.
    unittest.main(verbosity=2, argv=[sys.argv[0], "-k", "test_b1", "-k", "test_s1", "-k", "test_p_"]
                  + sys.argv[1:])
