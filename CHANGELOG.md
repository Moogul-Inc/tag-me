# Changelog

All notable changes to this project will be documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-07-30

### Added

- Repository-configured `release` command that waits for an external proof
  command before creating the release tag.
- Versioned `.tag-me.toml` configuration with direct, non-shell command
  execution.
- Stable release environment containing the exact commit, version, future tag,
  and increment type.
- Mutation-free release dry run with the complete command and tag intent.
- Post-release safety checks that prevent tagging when the worktree or proposed
  tag changed while the release was running.

### Changed

- Name the semantic-version choice `INCREMENT_TYPE` throughout the CLI and
  documentation while preserving the original positional command.

## [0.1.0] - 2026-07-28

### Added

- Exact full-commit tagging with `major`, `minor`, and `patch` increment types.
- Stable `vX.Y.Z` sequencing that ignores prerelease and malformed tags.
- Annotated tags that point at the requested commit rather than whichever commit
  happens to be checked out.
- Protection against dirty worktrees, abbreviated or missing commit IDs,
  duplicate tags, invalid increment types, and semantic-version overflow.
- Explicit tag push-command output without automatic remote writes.
- Dependency-free Rust distribution with isolated Git integration tests,
  open-source project documentation, and continuous integration.

[Unreleased]: https://github.com/Moogul-Inc/tag-me/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/Moogul-Inc/tag-me/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Moogul-Inc/tag-me/releases/tag/v0.1.0
