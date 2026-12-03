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
"""Open libsbp release PRs and print release notes.

The VERSION file holds the library version: X.Y.Z at a release, X.Y.Z-dev
between releases. The generated files that carry the version follow it.

  release.py release {X.Y.Z|major|minor|patch}  open the "Release vX.Y.Z" PR
  release.py release X.Y.Z --refresh            update an open release PR
  release.py next-dev                           open the "Start vX.Y.Z-dev" PR
  release.py section X.Y.Z                      print the CHANGELOG section

Stdlib only, so CI can run it with plain python3. Needs git, gh and docker
(or --no-docker inside the swiftnav/libsbp-build image).
"""

import argparse
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable, List, Optional

ROOT = Path(__file__).resolve().parent.parent
REPO = os.environ.get("GITHUB_REPOSITORY", "swift-nav/libsbp")
REPO_URL = f"https://github.com/{REPO}"
BASE_BRANCH = "master"

# Must equal the image of the "Generated artifacts" job (test_release.py checks it).
BUILD_IMAGE = "swiftnav/libsbp-build:2025-10-29"

# The make targets that write the files that carry the version.
REGEN_TARGETS = [
    "gen-c",
    "gen-python",
    "gen-javascript",
    "gen-haskell",
    "gen-rust",
    "gen-kaitai",
    "pdf",
]

GENERATED_BEGIN = "<!-- BEGIN GENERATED NOTES -->"
GENERATED_END = "<!-- END GENERATED NOTES -->"

_VERSION_RE = re.compile(r"^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$")
_RELEASE_TAG_RE = re.compile(r"^v(\d+)\.(\d+)\.(\d+)$")
_TICKET_RE = re.compile(r"\s*\[[A-Z][A-Z0-9]+-\d+\]")
_SECTION_HEADER_RE = re.compile(r"^## \[(v[^\]]+)\]", re.MULTILINE)
_RELEASE_TOOL_PR_RE = re.compile(r"^\* (Release v\d+\.\d+\.\d+|Start v\d+\.\d+\.\d+-dev)\b")


@dataclass(frozen=True, order=True)
class Version:
    major: int
    minor: int
    patch: int
    pre_release: str = ""

    def __str__(self) -> str:
        text = f"{self.major}.{self.minor}.{self.patch}"
        return f"{text}-{self.pre_release}" if self.pre_release else text

    @property
    def is_release(self) -> bool:
        return not self.pre_release

    @property
    def tag(self) -> str:
        return f"v{self}"


def parse_version(text: str) -> Version:
    match = _VERSION_RE.match(text.strip())
    if match is None:
        raise ValueError(f"not a version (X.Y.Z or X.Y.Z-<pre-release>): {text!r}")
    major, minor, patch, pre_release = match.groups()
    return Version(int(major), int(minor), int(patch), pre_release or "")


def latest_release_tag(tags: Iterable[str]) -> Optional[str]:
    """Return the newest vX.Y.Z tag. Tools tags (v7.0.0-tools.1) do not count."""
    releases = []
    for tag in tags:
        match = _RELEASE_TAG_RE.match(tag.strip())
        if match:
            releases.append((tuple(int(part) for part in match.groups()), tag.strip()))
    return max(releases)[1] if releases else None


def release_version(spec: str, last_release: Version, current: Version) -> Version:
    """Return the version to release, from X.Y.Z or a part to bump.

    current is the VERSION on master, for example 7.0.0-dev: the release must
    not be older than its X.Y.Z.
    """
    if spec == "major":
        version = Version(last_release.major + 1, 0, 0)
    elif spec == "minor":
        version = Version(last_release.major, last_release.minor + 1, 0)
    elif spec == "patch":
        version = Version(last_release.major, last_release.minor, last_release.patch + 1)
    else:
        version = parse_version(spec)
        if not version.is_release:
            raise ValueError(f"a release version has no pre-release part: {spec!r}")
        if version <= last_release:
            raise ValueError(f"{version} is not newer than the last release {last_release}")
    floor = Version(current.major, current.minor, current.patch)
    if version < floor:
        raise ValueError(f"{version} is older than VERSION {current} on {BASE_BRANCH}")
    return version


def next_dev_version(released: Version) -> Version:
    return Version(released.major, released.minor, released.patch + 1, "dev")


def scrub_ticket_keys(text: str) -> str:
    """Remove internal ticket keys such as [AP-1234] from PR titles."""
    return _TICKET_RE.sub("", text)


def format_generated_notes(body: str) -> str:
    """Convert the body from GitHub's generate-notes API to the CHANGELOG.md style.

    Each "### Category" becomes "**Category:**". The PRs that this tool opens
    (Release vX.Y.Z, Start vX.Y.Z-dev) and empty categories are left out.
    """
    sections = [("", [])]
    for line in body.splitlines():
        stripped = line.strip()
        if (not stripped or stripped.startswith("<!--") or stripped == "## What's Changed"
                or stripped.startswith("**Full Changelog**")):
            continue
        if stripped.startswith("#"):
            sections.append((stripped.lstrip("#").strip(), []))
            continue
        if _RELEASE_TOOL_PR_RE.match(stripped):
            continue
        if stripped.startswith("* "):
            stripped = "- " + stripped[2:]
        sections[-1][1].append(scrub_ticket_keys(stripped))
    blocks = []
    for title, items in sections:
        if items:
            items_text = "\n".join(items)
            blocks.append(f"**{title}:**\n\n{items_text}" if title else items_text)
    return "\n\n".join(blocks)


def changelog_section(version: Version, previous_tag: Optional[str], notes: str) -> str:
    lines = [f"## [{version.tag}]({REPO_URL}/tree/{version.tag})", ""]
    if previous_tag:
        lines += [f"[Full Changelog]({REPO_URL}/compare/{previous_tag}...{version.tag})", ""]
    lines += [GENERATED_BEGIN, notes, GENERATED_END, ""]
    return "\n".join(lines)


def _section_span(changelog: str, tag: str):
    """Return (start, end) of the section of tag in changelog, or None."""
    headers = list(_SECTION_HEADER_RE.finditer(changelog))
    for index, header in enumerate(headers):
        if header.group(1) == tag:
            end = headers[index + 1].start() if index + 1 < len(headers) else len(changelog)
            return header.start(), end
    return None


def insert_section(changelog: str, section: str, version: Version) -> str:
    """Add the section above the newest entry, or update the generated part of it."""
    span = _section_span(changelog, version.tag)
    if span is not None:
        start, end = span
        old = changelog[start:end]
        new_generated = section[section.index(GENERATED_BEGIN):section.index(GENERATED_END)]
        if GENERATED_BEGIN in old and GENERATED_END in old:
            updated = (old[:old.index(GENERATED_BEGIN)] + new_generated
                       + old[old.index(GENERATED_END):])
        else:
            updated = section + "\n"
        return changelog[:start] + updated + changelog[end:]
    first = _SECTION_HEADER_RE.search(changelog)
    if first is None:
        return changelog.rstrip("\n") + "\n\n" + section
    return changelog[:first.start()] + section + "\n" + changelog[first.start():]


def extract_section(changelog: str, version: Version) -> str:
    """Return the section of version without its header, for the GitHub release."""
    span = _section_span(changelog, version.tag)
    if span is None:
        raise ValueError(f"CHANGELOG.md has no section for {version.tag}")
    start, end = span
    lines = changelog[start:end].splitlines()[1:]
    lines = [line for line in lines if line.strip() not in (GENERATED_BEGIN, GENERATED_END)]
    return "\n".join(lines).strip() + "\n"


# Side effects: git, gh and docker.

def run(cmd: List[str], capture: bool = False, check: bool = True) -> str:
    print("+ " + " ".join(cmd), file=sys.stderr)
    result = subprocess.run(cmd, cwd=ROOT, check=check, text=True,
                            stdout=subprocess.PIPE if capture else None)
    return result.stdout.strip() if capture else ""


def read_version_file() -> Version:
    return parse_version((ROOT / "VERSION").read_text())


def write_version_file(version: Version) -> None:
    (ROOT / "VERSION").write_text(f"{version}\n")


def require_clean_base(at_base: bool = True) -> None:
    if run(["git", "status", "--porcelain", "--untracked-files=no"], capture=True):
        sys.exit("error: tracked files have changes; commit or revert them first")
    # --force: a tag that was moved upstream replaces the old local copy.
    run(["git", "fetch", "--quiet", "--force", "--tags", "origin", BASE_BRANCH])
    if not at_base:
        return
    head = run(["git", "rev-parse", "HEAD"], capture=True)
    base = run(["git", "rev-parse", f"origin/{BASE_BRANCH}"], capture=True)
    if head != base:
        sys.exit(f"error: HEAD is not origin/{BASE_BRANCH}; check it out first")


def last_release() -> str:
    tag = latest_release_tag(run(["git", "tag", "--list", "v*"], capture=True).splitlines())
    if tag is None:
        sys.exit("error: no vX.Y.Z tag found")
    return tag


def regenerate(no_docker: bool) -> None:
    make = "make " + " ".join(REGEN_TARGETS)
    if no_docker:
        run(["bash", "-c", make])
        return
    # The container runs as root; give the files back to the caller afterwards.
    script = (f"{make}; status=$?; "
              f"chown -R {os.getuid()}:{os.getgid()} /mnt/workspace; exit $status")
    run(["docker", "run", "--rm", "--platform", "linux/amd64", "--user", "root",
         "-v", f"{ROOT}:/mnt/workspace", "-w", "/mnt/workspace",
         BUILD_IMAGE, "bash", "-c", script])


def generate_notes(version: Version, previous_tag: Optional[str], target: str) -> str:
    cmd = ["gh", "api", f"repos/{REPO}/releases/generate-notes",
           "-f", f"tag_name={version.tag}", "-f", f"target_commitish={target}",
           "--jq", ".body"]
    if previous_tag:
        cmd += ["-f", f"previous_tag_name={previous_tag}"]
    return format_generated_notes(run(cmd, capture=True))


def open_pr_url(branch: str) -> str:
    return run(["gh", "pr", "list", "--repo", REPO, "--head", branch, "--state", "open",
                "--json", "url", "--jq", ".[0].url // empty"], capture=True)


def sync_submodules() -> None:
    """Check out the submodule commits that HEAD records.

    Without this, "git add --update" after a switch or merge would stage the
    old submodule commits and revert submodule updates from master.
    """
    run(["git", "submodule", "update", "--init", "--recursive"])


def commit_and_push(branch: str, message: str, force: bool = False) -> None:
    """Commit the changed tracked files and push them.

    force replaces a branch that this tool pushed before and that has no open
    PR, for example after a closed release PR or a failed run.
    """
    run(["git", "add", "--update"])
    run(["git", "commit", "--quiet", "-m", message])
    run(["git", "push", "--set-upstream"] + (["--force"] if force else []) + ["origin", branch])


def cmd_release(args) -> None:
    require_clean_base(at_base=not args.refresh)
    previous_tag = last_release()
    if args.refresh:
        version = parse_version(args.version)
        branch = f"release/{version.tag}"
        # Start from the PR branch on GitHub: it may have edits made in the PR.
        run(["git", "fetch", "--quiet", "origin", branch])
        run(["git", "switch", branch])
        run(["git", "merge", "--ff-only", f"origin/{branch}"])
        run(["git", "merge", "--no-edit", f"origin/{BASE_BRANCH}"])
        sync_submodules()
    else:
        version = release_version(args.version, parse_version(previous_tag),
                                  read_version_file())
        branch = f"release/{version.tag}"
        if open_pr_url(branch):
            sys.exit(f"error: {branch} already has an open PR; use --refresh to update it")
        if not args.dry_run:
            run(["git", "switch", "--force-create", branch])
    write_version_file(version)
    regenerate(args.no_docker)
    changelog_path = ROOT / "CHANGELOG.md"
    notes = generate_notes(version, previous_tag, BASE_BRANCH)
    section = changelog_section(version, previous_tag, notes)
    changelog_path.write_text(insert_section(changelog_path.read_text(), section, version))
    if args.dry_run:
        run(["git", "status", "--short"])
        print(f"\nDry run: nothing committed. Revert with: git restore {ROOT}",
              file=sys.stderr)
        return
    if args.refresh:
        commit_and_push(branch, f"Refresh release {version.tag}")
        print(open_pr_url(branch))
        return
    commit_and_push(branch, f"Release {version.tag}", force=True)
    body = (f"Release {version.tag}: sets VERSION to {version} and regenerates the files "
            f"that carry it, with the CHANGELOG section from the PRs since {previous_tag}.\n\n"
            "Before merging, edit the CHANGELOG section if needed (hand-written text goes "
            f"above `{GENERATED_BEGIN}`). After the merge, the release workflow tags the "
            "commit, creates the GitHub release, publishes the packages and opens the "
            "next -dev PR.")
    run(["gh", "pr", "create", "--repo", REPO, "--base", BASE_BRANCH, "--head", branch,
         "--title", f"Release {version.tag}", "--body", body])


def cmd_next_dev(args) -> None:
    # The release workflow runs this on the release commit; master may have moved on.
    require_clean_base(at_base=args.dry_run)
    released = parse_version(run(["git", "show", f"origin/{BASE_BRANCH}:VERSION"], capture=True))
    if not released.is_release:
        print(f"VERSION on {BASE_BRANCH} is {released}: nothing to do")
        return
    version = next_dev_version(released)
    branch = f"release/{version.tag}"
    title = f"Start {version.tag} #no_auto_pr"
    existing = open_pr_url(branch)
    if existing:
        print(f"{branch} already has an open PR: {existing}")
        if not args.dry_run:
            run(["gh", "pr", "merge", "--repo", REPO, "--auto", "--squash", existing])
        return
    if not args.dry_run:
        run(["git", "switch", "--force-create", branch, f"origin/{BASE_BRANCH}"])
        sync_submodules()
    write_version_file(version)
    regenerate(args.no_docker)
    if args.dry_run:
        run(["git", "status", "--short"])
        print(f"\nDry run: nothing committed. Revert with: git restore {ROOT}",
              file=sys.stderr)
        return
    commit_and_push(branch, title, force=True)
    body = (f"Sets VERSION to {version} after the {released.tag} release and regenerates "
            "the files that carry it. `#no_auto_pr` in the title stops the submodule-update "
            "bot from opening PRs for this commit.")
    url = run(["gh", "pr", "create", "--repo", REPO, "--base", BASE_BRANCH, "--head", branch,
               "--title", title, "--body", body], capture=True)
    print(url)
    run(["gh", "pr", "merge", "--repo", REPO, "--auto", "--squash", url])


def cmd_section(args) -> None:
    changelog = (ROOT / "CHANGELOG.md").read_text()
    sys.stdout.write(extract_section(changelog, parse_version(args.version)))


def main(argv: Optional[List[str]] = None) -> None:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)

    release = sub.add_parser("release", help="open the release PR")
    release.add_argument("version", help="X.Y.Z, or major/minor/patch to bump the last release")
    release.add_argument("--refresh", action="store_true",
                         help="update the open release PR of X.Y.Z with master and new notes")
    release.add_argument("--dry-run", action="store_true",
                         help="change the files but do not commit, push or open a PR")
    release.add_argument("--no-docker", action="store_true",
                         help="run make directly (inside the libsbp-build image)")
    release.set_defaults(func=cmd_release)

    next_dev = sub.add_parser("next-dev", help="open the PR that starts the next -dev version")
    next_dev.add_argument("--dry-run", action="store_true")
    next_dev.add_argument("--no-docker", action="store_true")
    next_dev.set_defaults(func=cmd_next_dev)

    section = sub.add_parser("section", help="print the CHANGELOG section of a version")
    section.add_argument("version")
    section.set_defaults(func=cmd_section)

    args = parser.parse_args(argv)
    try:
        args.func(args)
    except (ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"error: {error}")


if __name__ == "__main__":
    main()
