# Changelog

All notable changes to this project will be documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-07-30

### Added

- `tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE>` for running a
  repository-owned proof command before creating the release tag.
- Versioned `.tag-me.toml` configuration with direct, non-shell command
  execution.
- Stable release environment containing `TAG_ME_COMMIT_SHA`,
  `TAG_ME_VERSION`, `TAG_ME_TAG`, and `TAG_ME_INCREMENT_TYPE`.
- Mutation-free release dry run with the complete command and tag intent.
- Post-release safety checks that prevent tagging when the worktree or proposed
  tag changed while the release was running.
- Visible adapter progress through inherited standard streams and clear failure
  when the configured command cannot start or exits unsuccessfully.
- Recovery contract for idempotent repository adapters that prove an
  already-live immutable artifact before tagging.
- Canonical `release` command reference with failure and retry semantics plus a
  generic npm/GitHub Actions integration pattern.
- Reproducible public release notes for version 0.2.0.

### Changed

- Name the semantic-version choice `INCREMENT_TYPE` throughout the CLI and
  documentation while preserving the original positional command.
- Preserve local-only annotated-tag creation in both modes. `tag-me` prints the
  exact push command but never performs a remote push automatically.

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
