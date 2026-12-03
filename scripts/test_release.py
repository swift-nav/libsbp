#!/usr/bin/env python3
# Copyright (C) 2026 Swift Navigation Inc.
# Contact: https://support.swiftnav.com
#
# This source is subject to the license found in the file 'LICENSE' which must
# be distributed together with this source. All other rights reserved.
#
# THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
# EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
# WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
"""Unit tests for release.py. Run: python3 -m unittest scripts/test_release.py"""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import release  # noqa: E402
from release import Version  # noqa: E402

GENERATED_BODY = """<!-- Release notes generated using configuration in .github/release.yml at master -->

## What's Changed
### Breaking changes
* Bump swiftnav to 0.13 and drop the rust CMake build [AP-6339] by @reimerix in https://github.com/swift-nav/libsbp/pull/1637
### Other changes
* Resync every SBP stream reader inside bad and cut-off frames [AP-6496] by @reimerix in https://github.com/swift-nav/libsbp/pull/1645
### Dependencies
* Bump fast-uri from 3.1.7 to 3.1.9 by @dependabot[bot] in https://github.com/swift-nav/libsbp/pull/1629

## New Contributors
* @jayden1711 made their first contribution in https://github.com/swift-nav/libsbp/pull/1638

**Full Changelog**: https://github.com/swift-nav/libsbp/compare/v6.5.2...v7.0.0
"""

CHANGELOG = """# Changelog

## [v6.5.2](https://github.com/swift-nav/libsbp/tree/v6.5.2)

[Full Changelog](https://github.com/swift-nav/libsbp/compare/v6.5.1...v6.5.2)

**Merged pull requests:**

- Old entry [\\#1613](https://github.com/swift-nav/libsbp/pull/1613)

## [v6.5.1](https://github.com/swift-nav/libsbp/tree/v6.5.1)

- Older entry
"""


class VersionTest(unittest.TestCase):

    def test_parse_release_and_dev(self):
        self.assertEqual(release.parse_version("7.0.0"), Version(7, 0, 0))
        self.assertEqual(release.parse_version("v7.0.1-dev\n"), Version(7, 0, 1, "dev"))
        self.assertEqual(str(Version(7, 0, 1, "dev")), "7.0.1-dev")
        self.assertEqual(Version(7, 0, 0).tag, "v7.0.0")
        self.assertTrue(Version(7, 0, 0).is_release)
        self.assertFalse(Version(7, 0, 1, "dev").is_release)

    def test_parse_rejects_other_text(self):
        for text in ("7.0", "7.0.0.1", "v6.5.2-", "abc1234", ""):
            with self.assertRaises(ValueError, msg=text):
                release.parse_version(text)

    def test_latest_release_tag_ignores_tools_and_pre_release_tags(self):
        tags = ["v6.5.2", "v7.0.0-tools.1", "v6.10.0", "v6.9.9", "libsbp-staging", "v7.0.0-rc.1"]
        self.assertEqual(release.latest_release_tag(tags), "v6.10.0")
        self.assertIsNone(release.latest_release_tag(["v7.0.0-tools.1"]))

    def test_release_version_bumps_the_last_release(self):
        last = Version(6, 5, 2)
        current = Version(6, 5, 3, "dev")
        self.assertEqual(release.release_version("major", last, current), Version(7, 0, 0))
        self.assertEqual(release.release_version("minor", last, current), Version(6, 6, 0))
        self.assertEqual(release.release_version("patch", last, current), Version(6, 5, 3))
        self.assertEqual(release.release_version("7.0.0", last, current), Version(7, 0, 0))

    def test_release_version_rejects_old_and_pre_release_versions(self):
        last = Version(6, 5, 2)
        current = Version(6, 5, 3, "dev")
        for spec in ("6.5.2", "6.5.1", "7.0.0-dev", "seven"):
            with self.assertRaises(ValueError, msg=spec):
                release.release_version(spec, last, current)

    def test_release_version_is_not_older_than_the_version_file(self):
        last = Version(6, 5, 2)
        current = Version(7, 0, 0, "dev")
        for spec in ("minor", "patch", "6.9.0"):
            with self.assertRaises(ValueError, msg=spec):
                release.release_version(spec, last, current)
        self.assertEqual(release.release_version("major", last, current), Version(7, 0, 0))
        self.assertEqual(release.release_version("7.1.0", last, current), Version(7, 1, 0))

    def test_next_dev_version(self):
        self.assertEqual(release.next_dev_version(Version(7, 0, 0)), Version(7, 0, 1, "dev"))


class ChangelogTest(unittest.TestCase):

    def test_scrub_ticket_keys(self):
        self.assertEqual(release.scrub_ticket_keys("Fix framing [AP-6496] (#1645)"),
                         "Fix framing (#1645)")
        self.assertEqual(release.scrub_ticket_keys("Keep [draft] text"), "Keep [draft] text")

    def test_format_generated_notes(self):
        notes = release.format_generated_notes(GENERATED_BODY)
        self.assertEqual(notes, """**Breaking changes:**

- Bump swiftnav to 0.13 and drop the rust CMake build by @reimerix in https://github.com/swift-nav/libsbp/pull/1637

**Other changes:**

- Resync every SBP stream reader inside bad and cut-off frames by @reimerix in https://github.com/swift-nav/libsbp/pull/1645

**Dependencies:**

- Bump fast-uri from 3.1.7 to 3.1.9 by @dependabot[bot] in https://github.com/swift-nav/libsbp/pull/1629

**New Contributors:**

- @jayden1711 made their first contribution in https://github.com/swift-nav/libsbp/pull/1638""")

    def test_format_generated_notes_leaves_out_release_tool_prs(self):
        body = """## What's Changed
### Breaking changes
* Drop the old framing by @someone in https://github.com/swift-nav/libsbp/pull/1700
### Other changes
* Start v7.0.1-dev #no_auto_pr by @swiftnav-svc in https://github.com/swift-nav/libsbp/pull/1701
* Release v7.0.0 by @swiftnav-svc in https://github.com/swift-nav/libsbp/pull/1699
"""
        self.assertEqual(release.format_generated_notes(body), """**Breaking changes:**

- Drop the old framing by @someone in https://github.com/swift-nav/libsbp/pull/1700""")

    def test_insert_new_section_above_the_newest_entry(self):
        section = release.changelog_section(Version(7, 0, 0), "v6.5.2", "- New entry")
        updated = release.insert_section(CHANGELOG, section, Version(7, 0, 0))
        self.assertTrue(updated.startswith(
            "# Changelog\n\n## [v7.0.0](https://github.com/swift-nav/libsbp/tree/v7.0.0)\n\n"
            "[Full Changelog](https://github.com/swift-nav/libsbp/compare/v6.5.2...v7.0.0)\n"))
        self.assertLess(updated.index("- New entry"), updated.index("## [v6.5.2]"))
        self.assertIn(CHANGELOG[len("# Changelog\n\n"):], updated)

    def test_refresh_keeps_hand_written_text(self):
        version = Version(7, 0, 0)
        first = release.insert_section(
            CHANGELOG, release.changelog_section(version, "v6.5.2", "- First notes"), version)
        edited = first.replace(release.GENERATED_BEGIN,
                               "**Migration:** read this.\n\n" + release.GENERATED_BEGIN)
        refreshed = release.insert_section(
            edited, release.changelog_section(version, "v6.5.2", "- Second notes"), version)
        self.assertIn("**Migration:** read this.", refreshed)
        self.assertIn("- Second notes", refreshed)
        self.assertNotIn("- First notes", refreshed)
        self.assertEqual(refreshed.count("## [v7.0.0]"), 1)
        self.assertIn("## [v6.5.2]", refreshed)

    def test_extract_section_for_the_github_release(self):
        version = Version(7, 0, 0)
        changelog = release.insert_section(
            CHANGELOG, release.changelog_section(version, "v6.5.2", "- New entry"), version)
        self.assertEqual(
            release.extract_section(changelog, version),
            "[Full Changelog](https://github.com/swift-nav/libsbp/compare/v6.5.2...v7.0.0)\n\n"
            "- New entry\n")
        self.assertEqual(release.extract_section(changelog, Version(6, 5, 1)), "- Older entry\n")
        with self.assertRaises(ValueError):
            release.extract_section(changelog, Version(6, 0, 0))


class ConfigTest(unittest.TestCase):

    def test_build_image_matches_the_generated_artifacts_job(self):
        workflow = (release.ROOT / ".github/workflows/generator.yaml").read_text()
        match = re.search(r"^\s*image:\s*(\S+)\s*$", workflow, re.MULTILINE)
        self.assertIsNotNone(match)
        self.assertEqual(match.group(1), release.BUILD_IMAGE)

    def test_version_file_is_a_version(self):
        release.parse_version((release.ROOT / "VERSION").read_text())


if __name__ == "__main__":
    unittest.main()
