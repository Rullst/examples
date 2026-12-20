# Security Policy

This repository holds example applications for the
[Rullst](https://github.com/Rullst/Rullst) framework. It publishes no crate of
its own, so the supported versions, the advisories and the disclosure process
are the framework's.

## Supported versions

The examples follow the Rullst release line that each project's `Cargo.toml`
pins. Which Rullst versions receive security fixes is recorded in one place,
the framework's
[security policy](https://github.com/Rullst/Rullst/blob/main/SECURITY.md#supported-versions).

## Reporting a vulnerability

Please **do not open a public issue or pull request** for a suspected
vulnerability, whether it is in an example or in the framework.

- Report it privately through
  [GitHub's private vulnerability reporting](https://github.com/Rullst/Rullst/security/advisories/new)
  on the framework repository, or
- write to **officialrullst@gmail.com**.

Say which example and which Rullst version (from the example's `Cargo.lock`)
are affected, and include the steps to reproduce. Response targets, severity
handling and credit are described in the framework's
[security policy](https://github.com/Rullst/Rullst/blob/main/SECURITY.md).

A problem that exists only in an example (for instance a missing ownership
check in a demo route) is still worth reporting: the examples are meant to be
copied.
