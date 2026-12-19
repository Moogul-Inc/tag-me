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

## Tag An Already-Proven Commit

If the latest stable tag is `v1.4.2`, this creates an annotated `v1.5.0` on the given commit and prints `git push origin v1.5.0`.

```sh
tag-me 0123456789abcdef0123456789abcdef01234567 minor
```

## Release, Prove, Then Tag

The repository supplies a command that releases the exact commit and exits successfully only after verifying the live artifact. Review the command and its credentials before running it. It can change remote systems.

In `.tag-me.toml` at the repository root, specify an argument array. The program runs directly with the inherited environment. Keep secrets out of the file and arguments.

```toml
schema_version = 1

[release]
command = ["./scripts/release-and-prove"]
```

Preview first, then run the release using the same full commit SHA and increment.

```sh
tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE> --dry-run
tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE>
```

The dry run skips execution and tagging. If publication succeeded before an interruption, use an idempotent adapter to verify the same artifact on retry. See the [command reference](docs/release-command.md) for environment variables, recovery and an npm/GitHub Actions example.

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

## License

Copyright © 2026 Moogul, Inc. Released under the [MIT License](LICENSE).
