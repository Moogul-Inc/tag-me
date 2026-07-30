# Roadmap

`tag-me` is growing from one trustworthy primitive: attach the next semantic
release tag to the exact commit already proven live.

## v0.1 — Exact Commit Tagging

- [x] Require a complete Git commit SHA.
- [x] Increment `major`, `minor`, or `patch`.
- [x] Use stable `vX.Y.Z` tags as the release sequence.
- [x] Create annotated tags on the specified commit.
- [x] Refuse dirty worktrees and duplicate tags.
- [x] Print the exact push command without pushing.
- [x] Ship as a dependency-free Rust binary with tests and CI.

## v0.2 — Proven Release Coordination

- [x] Preserve the original tag-only command.
- [x] Name the semantic-version choice `INCREMENT_TYPE`.
- [x] Add an optional `release` command that tags only after repository-owned
      proof succeeds.
- [x] Load a versioned `.tag-me.toml` with a direct command argument array.
- [x] Pass the commit, version, tag, and increment type through a stable
      environment contract.
- [x] Stream release progress and fail without tagging when the command fails.
- [x] Recheck repository safety after the release command.
- [x] Add a mutation-free release dry run.
- [x] Keep provider, registry, ecosystem, and hosting logic outside the core.

## Release Preparation

- [ ] Accept an explicit semantic version and reject malformed versions or ranges.
- [x] Add a project-level configuration file for release commands.
- [ ] Configure tag prefixes, version sources, and message templates.
- [ ] Detect ambiguous version sources and require explicit configuration.
- [ ] Synchronize npm `package.json` and lockfile versions.
- [ ] Synchronize Ruby gemspec and version constants.
- [ ] Support Go module or project metadata when a project publishes a version.
- [ ] Add adapters for future ecosystems without coupling the core to one framework.
- [ ] Create predictable release commits with project-specific templates.
- [ ] Format commit and annotated-tag messages from release variables.
- [ ] Include changelog summaries when a configured changelog provides one.

## Verification And Delivery

- [x] Run a configurable proof command before tagging.
- [x] Add a release dry run showing the command, environment, tag, target commit,
      and push command.
- [ ] Keep the default policy of no automatic push.
- [ ] Add an explicitly designed and confirmed push mode if real workflows justify it.
- [ ] Support cryptographically signed tags.
- [ ] Publish reproducible binaries for macOS, Linux, and Windows.
- [ ] Distribute through Cargo and appropriate package managers.

## First Adoption

- [ ] Add Lighthouse web configuration with `npm run verify` as its preflight.
- [ ] Update Lighthouse web versions and npm lockfiles only through `tag-me`.
- [ ] Document the Cloudflare Pages workflow for semver tags.
- [ ] Prove that the GitHub Actions trigger deploys the exact tagged commit.
- [ ] Document the post-production-verification tagging procedure.

Roadmap items describe intent, not compatibility promises. Proposals and focused
pull requests are welcome.
