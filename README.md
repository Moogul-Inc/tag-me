<div align="center">

```text
████████╗ █████╗  ██████╗       ███╗   ███╗███████╗
╚══██╔══╝██╔══██╗██╔════╝       ████╗ ████║██╔════╝
   ██║   ███████║██║  ███╗█████╗██╔████╔██║█████╗
   ██║   ██╔══██║██║   ██║╚════╝██║╚██╔╝██║██╔══╝
   ██║   ██║  ██║╚██████╔╝      ██║ ╚═╝ ██║███████╗
   ╚═╝   ╚═╝  ╚═╝ ╚═════╝       ╚═╝     ╚═╝╚══════╝
```

**A release tag should mean “this exact commit was proven live.”**

[Documentation](docs/README.md) · [Changelog](CHANGELOG.md) ·
[Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

</div>

`tag-me` creates the next annotated semantic-version Git tag on a specific,
complete commit SHA. It can either tag a commit that was already proven live or
ask the repository to release and prove the commit before tagging it.

Tags are always created locally. `tag-me` never pushes automatically.

## Why

Many release processes tag code before production succeeds. That makes a tag an
expression of intent, not proof.

`tag-me` uses the opposite rule:

1. Release an immutable commit SHA.
2. Verify that exact commit in its real delivery system.
3. Tag the commit as the proven release.

Each repository decides what “live” means. It may be an installable package, a
deployed service, a promoted container, or another observable release outcome.

## Tag An Already-Proven Commit

The original command creates the next tag without running a release:

```sh
tag-me <FULL_COMMIT_SHA> <INCREMENT_TYPE>
```

For example:

```sh
tag-me 0123456789abcdef0123456789abcdef01234567 minor
```

If the latest stable tag is `v1.4.2`, this creates an annotated `v1.5.0` tag on
the requested commit and prints:

```sh
git push origin v1.5.0
```

Use this mode when the commit has already been proven live outside `tag-me`.

## Release, Prove, Then Tag

Repositories can configure a command that performs their release and returns
only after the exact artifact is proven live.

The [release command reference](docs/release-command.md) is the canonical
contract for configuration, environment variables, lifecycle, failures,
recovery, and a generic npm/GitHub Actions integration pattern.

Create `.tag-me.toml` in the repository root:

```toml
schema_version = 1

[release]
command = ["./scripts/release-and-prove"]
```

Then run:

```sh
tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE>
```

`tag-me` calculates the next version, runs the configured command, waits for it,
rechecks the repository, and creates the tag only when the command exits
successfully.

The command receives:

| Environment variable | Example | Meaning |
| --- | --- | --- |
| `TAG_ME_COMMIT_SHA` | `012345...` | Exact commit that must be released |
| `TAG_ME_VERSION` | `1.5.0` | Calculated package or release version |
| `TAG_ME_TAG` | `v1.5.0` | Tag that will be created after proof |
| `TAG_ME_INCREMENT_TYPE` | `minor` | Requested semantic-version increment |

The command is an argument array, not a shell string. `tag-me` executes the
program directly and does not reinterpret shell variables, pipes, redirects, or
metacharacters. Add arguments as separate array entries:

```toml
[release]
command = ["make", "release", "--no-print-directory"]
```

Existing environment variables are inherited so the repository's normal
credential tools can work. Do not place secrets in `.tag-me.toml` or command
arguments.

### Dry Run

Preview the complete release intent without running the configured command or
creating a tag:

```sh
tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE> --dry-run
```

The preview includes the resolved commit, version, tag, increment type,
configuration path, direct command, environment contract, and future tag push
command.

### Recovery

The repository-owned release command should be idempotent. If an artifact became
live but the process stopped before tagging, rerunning `tag-me release` should
let the adapter verify that exact existing artifact and return success. `tag-me`
can then safely finish the local tag.

## Version Calculation

Stable tags matching `vX.Y.Z` form the release sequence. Prerelease and malformed
tags are ignored.

With no existing stable tags:

| Increment type | Tag |
| --- | --- |
| `major` | `v1.0.0` |
| `minor` | `v0.1.0` |
| `patch` | `v0.0.1` |

## Safety

Both commands refuse to continue when:

- the current directory is not a Git worktree;
- the worktree contains tracked or untracked changes;
- the commit is missing or abbreviated;
- the increment type is not exactly `major`, `minor`, or `patch`;
- the calculated tag already exists; or
- Git cannot create the annotated tag.

Release mode additionally refuses missing, malformed, unsupported, or empty
configuration. It rechecks the worktree, commit, and tag after the release
command finishes. A failed release command never creates a tag.

The release command may perform remote and consequential work. Review the
repository's tracked `.tag-me.toml` and release adapter before running it.

## Build

Rust 1.85 or newer is required.

```sh
git clone https://github.com/Moogul-Inc/tag-me.git
cd tag-me
cargo test
cargo build --release --locked
```

The binary is written to `target/release/tag-me`.

### Install From A Checkout

```sh
cargo install --path . --locked
```

Or link a local release build:

```sh
mkdir -p "$HOME/.local/bin"
ln -sf "$PWD/target/release/tag-me" "$HOME/.local/bin/tag-me"
```

Ensure `$HOME/.local/bin` is on `PATH`.

## Scope

`tag-me` owns semantic-version calculation, release-command coordination, and
local annotated-tag creation. The repository-owned command owns all
ecosystem-specific preparation, publication, deployment, verification,
authentication, waiting, and retry behavior.

This boundary lets teams use one trustworthy tagging rule without coupling the
core to their package manager, CI service, cloud, or deployment system.

## Releases And History

- [Version 0.2.0 release notes](docs/releases/v0.2.0.md)
- [Changelog](CHANGELOG.md)
- [Decision records](docs/decisions/0001-prove-releases-before-tagging.md)

## License

Copyright © 2026 Moogul, Inc. Released under the [MIT License](LICENSE).
