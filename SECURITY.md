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

`tag-me` invokes the local `git` executable. It does not use the network, push
tags, manage credentials, or execute project-defined commands in v0.1.
