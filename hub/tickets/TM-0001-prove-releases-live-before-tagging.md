# TM-0001: Prove Releases Live Before Tagging

| Field | Value |
| --- | --- |
| Status | Completed |
| Created | 2026-07-30 |
| Updated | 2026-07-30 |

## Summary

`tag-me` already attaches the next semantic-version tag to a complete commit SHA
that a person says is live. Extend that trust model with an optional `release`
command that can ask the owning repository to publish or deploy the exact commit,
wait for repository-specific proof, and create the tag only after that proof
succeeds.

The feature must remain useful to open-source teams with different languages,
registries, hosting systems, and deployment practices. `tag-me` must not gain
hard-coded knowledge of GitHub Actions, npm, Cargo, PyPI, containers,
Kubernetes, app stores, or any particular hosting provider.

## CLI Contract

The existing command remains fully compatible:

```sh
tag-me <FULL_COMMIT_SHA> <INCREMENT_TYPE>
```

Add the release command:

```sh
tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE>
```

Rename the documented argument and internal domain type from `increment` to
`increment_type` and `IncrementType`. The accepted positional values remain
`major`, `minor`, and `patch`.

Add a dry run:

```sh
tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE> --dry-run
```

The dry run reports the resolved commit, next version, future tag, increment
type, configuration path, release command, and tag push command without running
the release command or creating a tag.

## Repository Configuration

Adopting repositories configure their own release proof in `.tag-me.toml`:

```toml
schema_version = 1

[release]
command = ["path-to-program", "argument-one", "argument-two"]
```

The command is an argument array, not a shell string. `tag-me` must execute it
directly so spaces and metacharacters are not reinterpreted by a shell.

The release command receives a stable environment contract:

```text
TAG_ME_COMMIT_SHA
TAG_ME_VERSION
TAG_ME_TAG
TAG_ME_INCREMENT_TYPE
```

These values tell the repository-owned adapter which exact commit and semantic
version it must release and prove. Existing environment variables are inherited;
secrets do not belong in `.tag-me.toml`, command arguments, or diagnostic output.

The configured command must remain running until the release is proven live:

- Exit `0` means the exact artifact is live and verified.
- Any nonzero exit means the release failed or could not be proven; no tag may be
  created.

## Release Behavior

`tag-me release` must:

1. Require a Git worktree with no tracked or untracked changes.
2. Require a complete commit SHA that resolves to a commit.
3. Calculate the next stable semantic version from existing `vX.Y.Z` tags.
4. Verify that the proposed tag does not exist.
5. Load and validate `.tag-me.toml`.
6. Display the exact release intent before external work begins.
7. Run the configured command with inherited standard input, output, and error so
   progress remains visible.
8. Wait for the command to exit.
9. Stop without creating a tag when the command fails.
10. Revalidate the commit, worktree, and tag after the potentially long-running
    release command.
11. Create the annotated tag only after the release command succeeds and the
    safety checks still pass.
12. Print the exact tag push command without pushing automatically.

The release adapter owns provider-specific idempotency. If publication succeeds
but the local process is interrupted before tagging, rerunning the release must
allow the adapter to verify the already-live artifact and return success without
overwriting or republishing it.

The existing tag-only command must not require configuration and must never run a
release command.

## Design

Keep the executable small and separate responsibilities into focused modules:

- `cli` parses help, version, traditional tagging, release, and dry-run requests.
- `version` owns stable semantic-version parsing and increment calculation.
- `git` owns repository inspection and annotated-tag creation.
- `config` owns versioned `.tag-me.toml` parsing and validation.
- `release` owns the external proof-command boundary and its environment.
- `error` owns user-facing failures and usage output.

The release coordinator depends on an explicit command-running boundary so unit
tests can prove behavior without contacting a registry or deployment system.
Avoid a provider plug-in framework, lifecycle hooks, hidden shell evaluation, or
configuration fields that are not needed by this ticket.

## Changelog And Feature Tracking

Use `CHANGELOG.md` as the only feature history:

- The existing `0.1.0` entry records the complete traditional tagging baseline.
- Behavior changes accumulate under `[Unreleased]` using `Added`, `Changed`, and
  `Fixed` sections.
- At release time, move those bullets under a dated version heading.
- Keep bullets user-facing and outcome-oriented rather than listing files or
  internal refactors.
- Maintain comparison links for every released version.

This backward-compatible feature release is `0.2.0`. Do not claim `1.0.0` or
`1.1.0` stability as part of this ticket.

## Test-First Implementation

Start every behavior change with a failing test. Coverage must prove:

- The existing two-positional-argument command behaves exactly as before.
- Help consistently names `INCREMENT_TYPE`.
- Traditional tagging does not require `.tag-me.toml`.
- Missing configuration fails before any external command or tag mutation.
- Unsupported schema versions and malformed or empty commands fail clearly.
- The configured program receives the exact release environment.
- Commands execute directly without shell interpolation.
- Release progress is visible through inherited standard streams.
- A failing release command never creates a tag.
- A successful release command creates the expected annotated tag.
- A dry run executes no release command and creates no tag.
- A dirty worktree, changed commit resolution, or newly occupied tag detected
  after the release command prevents tag creation.
- A retry can complete tagging after a repository adapter proves an already-live
  artifact.

## Documentation

Update the README, roadmap, contribution guidance, help text, and changelog so a
new user can distinguish:

- tag-only mode, where the user supplies an already-proven commit;
- release mode, where a repository adapter performs and proves the release;
- dry-run mode, which previews the complete intent;
- local tag creation from the separate, explicit tag push.

Document the configuration schema and release environment without presenting one
provider or ecosystem as the default.

## Acceptance Criteria

- [x] `tag-me <FULL_COMMIT_SHA> <INCREMENT_TYPE>` remains backward compatible.
- [x] `tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE>` loads a versioned,
      repository-owned release command.
- [x] The release command receives the documented commit, version, tag, and
      increment-type environment values.
- [x] The release command is executed directly rather than through a shell.
- [x] No tag is created before the configured command proves success.
- [x] Failure, interruption, malformed configuration, and post-release safety
      conflicts leave the repository untagged.
- [x] Dry-run output is complete and performs no release or tag mutation.
- [x] The original no-automatic-push policy remains unchanged.
- [x] The implementation contains no provider-, registry-, ecosystem-, or
      hosting-specific release logic.
- [x] README, roadmap, contribution guidance, help, and changelog describe the
      final behavior accurately.
- [x] Unit and isolated CLI tests cover the successful and failing paths.
- [x] `cargo test`, `cargo fmt --check`, and
      `cargo clippy --all-targets -- -D warnings` pass.
- [x] The crate version and changelog are prepared as `0.2.0`.
- [x] The verified implementation is committed, pushed, and represented by a
      finalized annotated `v0.2.0` tag.

## Verification

Run:

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Inspect the final annotated tag and confirm it resolves to the verified release
commit. Do not push the tag before the release commit and its continuous
integration checks have succeeded.

## Evidence

- Release commit:
  `8da85837dc147c811c01273aa85becd55ef89cdc`
- GitHub Actions CI run:
  `https://github.com/Moogul-Inc/tag-me/actions/runs/30544962537`
- Annotated release tag: `v0.2.0`
- `v0.2.0` resolves to the release commit above with message
  `Release v0.2.0`.
- The previously documented `0.1.0` baseline was verified from its exact commit
  in an isolated worktree and received its missing annotated `v0.1.0` tag before
  the `v0.2.0` tag was calculated.
- The current public contract lives in
  [`docs/release-command.md`](../../docs/release-command.md), while the README
  remains the short adoption path.
- Reproducible GitHub Release copy lives in
  [`docs/releases/v0.2.0.md`](../../docs/releases/v0.2.0.md) and is published at
  `https://github.com/Moogul-Inc/tag-me/releases/tag/v0.2.0`.
