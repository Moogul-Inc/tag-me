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

[Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

</div>

`tag-me` creates the next annotated semantic-version Git tag on a specific,
complete commit SHA. It does not deploy, edit project files, or push anything.

## Why

Many release processes tag code before production succeeds. That makes a tag an
expression of intent, not proof.

`tag-me` starts with the opposite rule:

1. Deploy an immutable commit SHA.
2. Verify that exact commit in production.
3. Tag that commit as the proven release.

This first version is deliberately small. It establishes trustworthy release
identity before adding ecosystem-specific version files and automation.

## Usage

Run the command from the Git worktree you released:

```sh
tag-me <FULL_COMMIT_SHA> <major|minor|patch>
```

For example:

```sh
tag-me 0123456789abcdef0123456789abcdef01234567 minor
```

If the latest stable tag is `v1.4.2`, this creates an annotated `v1.5.0` tag
pointing to that exact commit, with the message `Release v1.5.0`. It then prints:

```sh
git push origin v1.5.0
```

You decide when to run that command. `tag-me` never pushes automatically.

### First tag

With no existing stable `vX.Y.Z` tags:

| Increment | Tag |
| --- | --- |
| `major` | `v1.0.0` |
| `minor` | `v0.1.0` |
| `patch` | `v0.0.1` |

Prerelease tags such as `v1.0.0-rc.1` are ignored when calculating the next
stable version.

## Safety

`tag-me` refuses to continue when:

- the current directory is not a Git worktree;
- the worktree contains tracked or untracked changes;
- the commit is missing or abbreviated;
- the increment is not exactly `major`, `minor`, or `patch`;
- the calculated tag already exists; or
- Git cannot create the annotated tag.

Tags are created locally. No remote operation is automatic.

## Build

Rust 1.85 or newer is required.

```sh
git clone https://github.com/Moogul-Inc/tag-me.git
cd tag-me
cargo test
cargo build --release
```

The binary is written to `target/release/tag-me`.

### Install from a checkout

Cargo can install the binary into its normal binary directory:

```sh
cargo install --path .
```

Or link a local release build:

```sh
mkdir -p "$HOME/.local/bin"
ln -sf "$PWD/target/release/tag-me" "$HOME/.local/bin/tag-me"
```

Ensure `$HOME/.local/bin` is on `PATH`.

## Scope

The v0.1 command owns only Git tag creation. Project version files, package
manager lockfiles, configurable messages, release commits, preflight commands,
dry runs, and Lighthouse/Cloudflare integration are intentionally tracked in
the [roadmap](ROADMAP.md) rather than hidden behind premature abstractions.

## License

Copyright © 2026 Moogul, Inc. Released under the [MIT License](LICENSE).
