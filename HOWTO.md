# libsbp Development Procedures

<!-- toc -->

- [libsbp Development Procedures](#libsbp-development-procedures)
  - [Adding and Testing New Messages](#adding-and-testing-new-messages)
    - [Generating missing tests](#generating-missing-tests)
      - [Existing Messages](#existing-messages)
      - [New Messages](#new-messages)
  - [Message Guidelines](#message-guidelines)
  - [Releasing New Versions of the Library](#releasing-new-versions-of-the-library)
    - [Versions](#versions)
    - [Cutting a release](#cutting-a-release)
    - [Rehearsing](#rehearsing)
    - [One-time setup](#one-time-setup)
    - [Using Docker](#using-docker)
  - [Installing QuickType](#installing-quicktype)
  - [Python Troubleshooting](#python-troubleshooting)
    - [Tox error: `ERROR: FAIL could not package project`](#tox-error-error-fail-could-not-package-project)
    - [Tox error: `ERROR: cowardly refusing to delete envdir`](#tox-error-error-cowardly-refusing-to-delete-envdir)
  - [Contributions](#contributions)

<!-- tocstop -->

This document summarizes some practices around contributions to this
library. These instructions don't come with a warranty yet, so please
feel free to update it to mirror reality.

## Adding and Testing New Messages

Adding new SBP messages is currently a very organic, social
process. This is likely to change in the future.

0. Read, understand, and imitate the current SBP definition syntax by
   looking at the annotated [`example`](spec/example/yaml) and
   [`existing`](spec/yaml/swiftnav/sbp) messages.

1. Add a message definition to the approprate package, or create a new
   one if needed. Read the **Message Guidelines** below.

2. Increment `number_of_messages` in `python/tests/sbp/test_table.py`
   by the corresponding number of new messages.

3. If adding a new "group" of messages (adding a new YAML file to
   `spec/yaml/swiftnav/sbp`), add the new message group to
   `python/sbp/table.py` and `javascript/sbp/msg.js`.

4. Generate new clients and documentation by running `make
   all`. Verify that the generated code, which isn't too complicated,
   meets your expectations, as allowed messages are limited by the
   underlying language implementation. For example, you can't specify
   a message that has a variable-length array in the middle of the
   message, since the generated SBP structs for the C client will
   materialize a 0-length array C99 extension in the middle of the
   struct. GCC won't compile this.

5. (Optional) Add a [`test`](spec/tests/yaml/swiftnav/sbp) case and
   update the appropriate language libaries using `make gen`.
   If a test case is not added, increment `EXPECTED_MISSING_MESSAGES`
   in `python/tests/sbp/test_messages.py`.

6. Run `make test`.

7. Submit a pull request.

8. If Swift's internal test tooling needs to be updated to use your
   new message, deploy the updated Python client first, and then the C
   client. We haven't quite decided on the details of this process.

### Generating missing tests

There are some tools that can assist with generating YAML based tests, like the
ones already defined in the [`test`](spec/tests/yaml/swiftnav/sbp) directory.
These YAML files are used to generate tests in the various languages that libsbp
supports, to ensure that serializing and deserializing messages works as
intended

#### Existing Messages

For messages that are already being sent (eg: by Starling, or by a Piksi), the
`generator/missing.py` script can be used to connect to a socket and
automatically generate tests for any received messages that do not already have
tests.

Usage for `missing`:

```sh
python missing.py --host [HOST] --port [PORT]
```

#### New Messages

The `json2test` script can be used to automatically generate tests for newly
defined messages. The json2test script uses [uv](https://docs.astral.sh/uv/) to
manage its dependencies, which can be installed following the instructions on that
website

To use `json2test` a JSON file should be hand written with example contents of a
message. For example, to generate tests for the `MSG_HEARTBEAT` message (which
contains a single field named `flags`), you would generate a JSON file of the
form:

```json
{
   "msg_type": 65535,
   "flags": 12345,
   "sender": 9876
}
```

And then generate a test for using `json2test` with:

```sh
uv -n run json2test.py --input heartbeat.json --output ../spec/tests/yaml/swiftnav/sbp/system/test_MsgHeartbeat.yaml
```

*NOTE* because the json2test file imports the local version of sbp & the build
system of it all is a little slapdash, this command will ONLY work if called from
inside of `libsbp/generator/` directory because the `${PROJECT_ROOT}` in the script
declartion of json2test.py is whatever the PWD is when the command is called, and
caching is turned off.

Usage for `json2test`

```sh
uv -n run json2test --input [PATH_TO_JSON_IN] --output [PATH_TO_YAML_OUT]
```

- The `msg_type` can also be provided through a CLI parameter, with `--msg-id
  [MESSAGE_ID]`

## Message Guidelines

Some thoughts to consider when adding a new message:

- Messages should be as simple as possible but no simpler.

- *Build for the future*. Once a message is promoted to "stable" its
  general structure must never change. You should think very hard
  about what kinds of fields you may wish you had included in the
  future. Consider adding some extra reserved bits for future
  expansion (within reason).

- *Size matters*. SBP is designed to be a lightweight protocol used by
  small, embedded devices. Consider using fixed point representations
  where possible, and don't specify excessive precision or
  range. Avoid non-byte aligned types though, they are a pain to
  decode.

- *Generalize*. SBP is a protocol that exists separately from any
  specific device that uses SBP (e.g. Piksi). It should be with a very
  heavy heart that you include anything device specific in the
  protocol, and even then it should only be added to a device specific
  package.

- *Draft message changes*. There are different ways to change draft
  messages, which are allowed to be in flux. Doing so isn't free of
  consequences, particularly if that message is used by others during
  internal development. Changing a message name, its ID, or its field
  contents is fine, as long as the migrating consumers is a
  well-understood process.

## Releasing New Versions of the Library

### Versions

The `VERSION` file holds the library version: `X.Y.Z` on a release commit and
`X.Y.Z-dev` between releases. The generated files that carry the version
(`version.h`, `sbp.cabal`, `Cargo.toml`, `package.json` and others) follow
`VERSION`, not git tags. The "Generated artifacts" CI check keeps them in step.
Only the release PRs below change `VERSION`.

Tags such as `v7.0.0-tools.1` release the Rust tools only. The release
workflows ignore them.

### Cutting a release

1. Run the [Release PR](https://github.com/swift-nav/libsbp/actions/workflows/release-pr.yaml)
   workflow on `master`. As the version, give `X.Y.Z`, or `major`, `minor` or
   `patch` to bump the last release. Select `dry_run` to see the changes only.

   The workflow opens the PR "Release vX.Y.Z". The PR sets `VERSION`,
   regenerates the files and adds a `CHANGELOG.md` section with the PRs merged
   since the last release. `.github/release.yml` sorts the PRs by label: give
   breaking PRs the `breaking` label before you start.

2. Edit the `CHANGELOG.md` section in the PR. Write your text above
   `<!-- BEGIN GENERATED NOTES -->`. If more PRs merge to `master` before the
   release, run `python3 scripts/release.py release X.Y.Z --refresh` on your
   computer. It merges `master` into the release branch, regenerates, updates
   the PR list and keeps your text.

3. Approve and merge the PR. The
   [Release](https://github.com/swift-nav/libsbp/actions/workflows/release.yaml)
   workflow then:
   - tags the merge commit `vX.Y.Z`,
   - creates the GitHub release with the `CHANGELOG.md` section and the PDF,
   - opens the PR "Start vX.Y.(Z+1)-dev #no_auto_pr" with auto-merge.

   The tag starts the
   [Publish](https://github.com/swift-nav/libsbp/actions/workflows/publish.yaml)
   workflow (PyPI, npm, crates.io and Hackage) and the tag jobs of the Rust
   and Haskell workflows (tool archives on the release, package-registry PR).

4. Approve the "Start vX.Y.(Z+1)-dev" PR. `#no_auto_pr` in its title stops the
   submodule-update bot.

5. Check the Publish run. If an upload job fails, correct the cause and re-run
   the failed jobs. The jobs skip versions that are already published.

Each step of the Release and Publish workflows skips work that is already
done, so you can re-run them.

### Rehearsing

- Run the Publish workflow on `master` with `dry_run`. It builds and checks all
  four packages and uploads nothing.
- On a clean `master` checkout, `python3 scripts/release.py release X.Y.Z --dry-run`
  changes the files and commits nothing. It needs `gh` and `docker`.
- `python3 -m unittest scripts/test_release.py` tests the release tool.

### One-time setup

- `secrets.GH_TOKEN` must have write access to this repository. The release
  PR and the tag use it, because events from `GITHUB_TOKEN` do not start other
  workflows. The workflows stop with an error if the token cannot push.
- GitHub environments `pypi`, `npm`, `crates-io` and `hackage`: allow only
  `v*` tags to deploy.
- Trusted publishing, set by an owner of each package, for the repository
  `swift-nav/libsbp`, the workflow `publish.yaml` and the environment:
  - PyPI project `sbp`: environment `pypi`.
  - npm package `sbp`: environment `npm`.
  - crates.io crates `sbp` and `sbp2json`: environment `crates-io`.
- Hackage: store a maintainer's API key as the secret `HACKAGE_KEY` of the
  `hackage` environment.

### Using Docker

`scripts/release.py` regenerates the files in the `libsbp-build` container. To
run `make` targets in the same container yourself:

```sh
docker run -v $PWD:/mnt/workspace -i -t swiftnav/libsbp-build:2025-10-29
```

You can invoke individual stages like so:

```sh
docker run -v $PWD:/mnt/workspace -i -t swiftnav/libsbp-build:2025-10-29 \
   /bin/bash -c "make python"
```

Check this [link](https://hub.docker.com/r/swiftnav/libsbp-build/tags) for newer
tags. When you change the tag, change it in `.github/workflows/generator.yaml`
and `scripts/release.py` too.

## Installing QuickType

For web clients we generate JSON schema definitions of the SBP message.
This allows web clients to build "native" objects out of SBP JSON.
We use the quick [QuickType](https://github.com/quicktype/quicktype) tool
to generate libraries for JavaScript, TypeScript, and Elm.

In order to run the `make quicktype-*` target you need to install the
quicktype tool first.  No particular version of this tool is required
at the moment.

## Python Troubleshooting

### Tox error: `ERROR: FAIL could not package project`

Tox needs to be run with the Python it was installed with, otherwise you'll get
an error similar to:

```sh
    ERROR: FAIL could not package project - v = InvocationError('/home/ubuntu/dev/libsbp/python/.tox/.tox/bin/python setup.py sdist --formats=zip --dist-dir /home/ubuntu/dev/libsbp/python/.tox/dist', -11)
```

Tox also seems to have issues interacting with conda environments.  The easiest
way to work around this is to remove conda from your path and make sure tox is
installed with a supported (3.8+) Python interpreter.

### Tox error: `ERROR: cowardly refusing to delete envdir`

Tox may fail with the following error:

```sh
    ERROR: cowardly refusing to delete `envdir` (it does not look like a virtualenv): /home/ubuntu/dev/libsbp/python/.tox/py38-nojit
```

This was a bug in old tox 3 releases
(<https://github.com/tox-dev/tox/issues/1354>); upgrading to a current tox 4
release resolves it:

```sh
    pip install --upgrade tox
```

## Contributions

This library is developed internally by Swift Navigation. We welcome
GitHub issues and pull requests, as well as discussions of potential
problems and enhancement suggestions.
