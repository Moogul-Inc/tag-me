# The `release` Command

`tag-me release` coordinates a repository-owned release proof and creates a Git
tag only after that proof succeeds.

```sh
tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE>
```

`INCREMENT_TYPE` must be `major`, `minor`, or `patch`. The original tag-only
command remains available for commits proven live outside `tag-me`:

```sh
tag-me <FULL_COMMIT_SHA> <INCREMENT_TYPE>
```

In both modes, `tag-me` creates an annotated tag locally and prints the exact
`git push` command. It never pushes automatically.

## What `tag-me` Proves

`tag-me` proves that the repository's configured command returned success for
the exact release intent. The repository command defines what “live” means.

Examples include:

- a package is visible in its registry, matches the built artifact, installs,
  and imports;
- a service reports the expected commit from its production health endpoint;
- a container digest was promoted and the running deployment uses that digest;
- a desktop or mobile artifact was accepted by its delivery system.

The adapter must return a nonzero exit status whenever it cannot prove the exact
outcome. A successful build, upload, dispatch, or deployment request is not by
itself proof that a release is live.

## Configuration

Create `.tag-me.toml` in the current repository root:

```toml
schema_version = 1

[release]
command = ["./scripts/release-and-prove"]
```

The schema is strict:

- `schema_version` must be `1`;
- `[release]` must exist;
- `command` must be a nonempty array;
- the program and every argument must be nonempty strings; and
- unknown fields are rejected.

The first array item is the program. Remaining items are passed as arguments.
`tag-me` executes the program directly, without a shell:

```toml
[release]
command = ["npm", "run", "release:prove"]
```

Shell variables, pipes, redirects, and metacharacters are not interpreted. If a
repository intentionally needs shell behavior, point the command at a reviewed,
tracked executable script rather than embedding shell text in configuration.

The child process inherits standard input, output, error, and the existing
environment. Release progress therefore remains visible and existing credential
helpers can work. Never put secrets in `.tag-me.toml`, command arguments, or
printed diagnostics.

## Environment Contract

The release command receives four variables:

| Variable | Meaning | Example |
| --- | --- | --- |
| `TAG_ME_COMMIT_SHA` | Exact commit that must become live | `0123456789abcdef0123456789abcdef01234567` |
| `TAG_ME_VERSION` | Calculated semantic version without `v` | `1.5.0` |
| `TAG_ME_TAG` | Annotated tag created after proof | `v1.5.0` |
| `TAG_ME_INCREMENT_TYPE` | Requested version increment | `minor` |

These names and meanings are the stable adapter boundary for schema version 1.
An adapter should validate every value before starting remote work and verify
that local package or deployment metadata agrees with the proposed version.

## Lifecycle

`tag-me release` performs this sequence:

1. Require a Git worktree with no tracked or untracked changes.
2. Require the supplied value to be a complete SHA that resolves to a commit.
3. Calculate the next version from stable `vX.Y.Z` tags.
4. Require the proposed tag to be unused.
5. Load and validate `.tag-me.toml`.
6. Print the complete release intent.
7. Run the configured command and wait for it to exit.
8. Stop without tagging if the command fails or cannot start.
9. Recheck the worktree, commit resolution, and proposed tag.
10. Create the annotated tag on the requested commit.
11. Print the explicit tag push command.

The post-command checks matter because a release can take long enough for local
or remote activity to change assumptions made at the start.

## Dry Run

Preview the resolved intent without executing the adapter or creating a tag:

```sh
tag-me release <FULL_COMMIT_SHA> <INCREMENT_TYPE> --dry-run
```

The output includes the commit, version, tag, increment type, configuration
path, direct command, four environment values, and future tag push command. A
dry run still requires a clean repository, a full valid commit SHA, an available
tag, and valid configuration.

## Failure And Retry Contract

Any adapter failure leaves the proposed tag uncreated. This includes a missing
program, nonzero exit, cancellation, timeout, failed deployment, inconclusive
verification, or conflicting post-release safety check.

Remote release work may already have succeeded when a later local step is
interrupted. Adapters should therefore be idempotent:

1. Calculate or build the expected immutable artifact.
2. Check whether the proposed version or deployment already exists.
3. If absent, publish or deploy it.
4. If present, compare immutable identity such as a digest or integrity value.
5. Continue only when the existing outcome is exactly the expected one.
6. Prove it through the same consumer-visible path used after a new release.
7. Fail closed when identity differs.

Rerunning the same `tag-me release` command can then recover after publication
without overwriting an immutable version or creating an unproven tag.

## Generic npm And GitHub Actions Pattern

`tag-me` contains no npm or GitHub-specific release logic. An npm package can
adopt the generic boundary like this:

```toml
# .tag-me.toml
schema_version = 1

[release]
command = ["npm", "run", "release:prove"]
```

```json
{
  "scripts": {
    "release:prove": "node scripts/release-prove.mjs"
  }
}
```

The repository-owned `release-prove.mjs` should:

1. Validate all four `TAG_ME_*` variables and local package metadata.
2. Require `TAG_ME_COMMIT_SHA` to be pushed and reachable from the release
   branch.
3. Generate a unique request ID.
4. Dispatch a `workflow_dispatch` workflow with the full SHA, version, and
   request ID using `gh workflow run`.
5. Find only the workflow run containing that request ID.
6. Stream and wait for that exact run with `gh run watch --exit-status`.
7. Exit nonzero for dispatch, lookup, timeout, cancellation, or workflow
   failure.

The workflow should use explicit inputs instead of a tag trigger:

```yaml
name: publish
run-name: publish ${{ inputs.version }} from ${{ inputs.release_sha }} [${{ inputs.request_id }}]

on:
  workflow_dispatch:
    inputs:
      release_sha:
        description: Full commit SHA to publish
        required: true
        type: string
      version:
        description: Exact package version to publish
        required: true
        type: string
      request_id:
        description: Unique adapter request identifier
        required: true
        type: string

permissions:
  contents: read

jobs:
  publish:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          ref: ${{ inputs.release_sha }}
          fetch-depth: 0
          persist-credentials: false
      - uses: actions/setup-node@v6
        with:
          node-version-file: ".nvmrc"
          registry-url: "https://registry.npmjs.org"
      - run: npm ci
      - run: npm test
      - run: node scripts/publish-and-prove.mjs
        env:
          NODE_AUTH_TOKEN: ${{ secrets.NPM_TOKEN }}
          RELEASE_VERSION: ${{ inputs.version }}
```

This is an architectural starting point, not a drop-in security policy. Before
publication, the workflow should additionally:

- validate the SHA, version, request ID, and release-branch ancestry;
- require successful CI for the exact SHA;
- require package and lockfile versions to match the input;
- build one tarball and record its digest or `dist.integrity`;
- publish that exact tarball only if the version is absent;
- treat a matching existing artifact as successful recovery;
- fail if an existing artifact has different identity;
- poll an authenticated registry read until the version is visible; and
- install the exact registry version in a clean directory and import it.

After the adapter succeeds, `tag-me` creates the inert evidence tag. Pushing that
tag must not publish the package again.

## Ownership Boundary

`tag-me` owns:

- semantic-version calculation;
- immutable release intent;
- direct adapter execution and visible progress;
- pre- and post-release Git safety checks;
- local annotated-tag creation; and
- explicit push-command output.

The repository adapter owns:

- authentication and authorization;
- building, publishing, deploying, and promoting;
- provider-specific waiting and observability;
- artifact or deployment identity;
- consumer-visible proof;
- idempotent retry and recovery; and
- any eventual tag push performed after human or agent review.

Keeping this boundary narrow lets different teams share one trustworthy tagging
rule without coupling `tag-me` to a package manager, CI provider, registry,
cloud, or runtime platform.
