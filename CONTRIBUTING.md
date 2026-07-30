# Contributing

Thanks for helping make release tags more trustworthy.

## Before You Start

Open an issue before a large change. Small fixes can go directly to a pull
request. Keep each change focused and avoid implementing roadmap items “just in
case.”

## Development

Rust 1.85 or newer is required.

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Changes to behavior should start with a failing test. Integration tests create
isolated temporary Git repositories and must not read or mutate the developer's
global Git configuration.

Release-mode changes must preserve the boundary between `tag-me` and an adopting
repository. The core may calculate release identity, execute a configured
program directly, and decide whether local tagging is safe. Package managers,
CI providers, registries, clouds, deployment systems, credentials, polling, and
artifact verification belong in the repository-owned release command.

Configuration changes must remain versioned and fail closed. Never execute a
configured command through a shell, print inherited secrets, or create a tag
after an unsuccessful proof command.

## Pull Requests

- Explain the release problem being solved.
- Include tests for behavior and failure modes.
- Update user-facing documentation when the command changes.
- Keep automatic remote writes out of the tool unless the roadmap and safety
  model have been deliberately revised.

By contributing, you agree that your contribution is licensed under the MIT
License.
