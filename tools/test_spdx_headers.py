#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Tests for tools/spdx_headers.py. Run: python3 tools/test_spdx_headers.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from spdx_headers import check_file  # noqa: E402

APACHE = b"// SPDX-License-Identifier: Apache-2.0\n"
AGPL = b"// SPDX-License-Identifier: AGPL-3.0-only\n"


class Spdx(unittest.TestCase):
    def test_apache_outside_services(self):
        self.assertIsNone(check_file("core/zaru/src/lib.rs", APACHE + b"fn x() {}\n"))

    def test_agpl_under_services(self):
        self.assertIsNone(check_file("services/identity/src/main.rs", AGPL))

    def test_wrong_licence_under_services(self):
        self.assertIn("AGPL-3.0-only", check_file("services/vault/src/lib.rs", APACHE))

    def test_wrong_licence_elsewhere(self):
        self.assertIn("Apache-2.0", check_file("sdk/server/x.ts", AGPL))

    def test_case_variant_services_folder(self):
        self.assertIsNotNone(check_file("Services/x/a.rs", APACHE))

    def test_missing_header_in_source(self):
        self.assertIsNotNone(check_file("core/a.rs", b"fn x() {}\n"))
        self.assertIsNotNone(check_file("tools/hook", b"#!/bin/sh\necho\n"))

    def test_header_too_late(self):
        self.assertIsNotNone(check_file("core/a.rs", b"\n" * 6 + APACHE))

    def test_non_source_without_header_is_fine(self):
        self.assertIsNone(check_file("docs/x.md", b"# doc\n"))
        self.assertIsNone(check_file("core/Cargo.toml", b"[workspace]\n"))

    def test_non_source_with_wrong_header_fails(self):
        self.assertIsNotNone(check_file("services/a.yml", b"# SPDX-License-Identifier: Apache-2.0\n"))

    def test_two_headers_fail(self):
        self.assertIsNotNone(check_file("core/a.rs", APACHE + AGPL))


if __name__ == "__main__":
    unittest.main(verbosity=1)
