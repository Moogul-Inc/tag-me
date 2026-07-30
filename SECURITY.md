# Security Policy

## Supported Versions

Until the first stable release, security fixes are made on the latest release
only.

## Reporting A Vulnerability

Please do not open a public issue for a suspected vulnerability. Use GitHub's
private vulnerability reporting for the
[`Moogul-Inc/tag-me`](https://github.com/Moogul-Inc/tag-me/security/advisories/new)
repository.

Include the affected version, operating system, Git version, reproduction steps,
and potential impact. Do not include credentials, signing keys, or private
repository contents.

## Security Boundaries

`tag-me` invokes the local `git` executable. Tag-only mode does not use the
network, push tags, or manage credentials.

Release mode also executes the program listed in the repository's tracked
`.tag-me.toml`. That command inherits the current environment and may use the
network or perform consequential release work. Review the configuration and
repository-owned release adapter before running it. Keep credentials in the
platform's normal secret store or credential helper, never in `.tag-me.toml` or
command arguments.

`tag-me` executes configured programs directly rather than through a shell. It
does not expand variables, pipes, redirects, or metacharacters from
configuration. It never pushes the resulting Git tag automatically.
