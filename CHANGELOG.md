# Changelog

<!-- markdownlint-configure-file { "MD013": false, "MD024": { "siblings_only": true } } -->

All notable changes to swagger-parser-rs, newest release first. The layout is
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/)'s, with sections for the crate's users: Action
required, Features, Bug fixes, Performance and Other changes. The versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

The changes since the last release are the release notes of the commits after its tag; a release gathers them into
its section below.

## [0.1.1] - 2026-12-22

A fix release of `jackson-rs`; the other crates are released at the same version unchanged.

### Bug fixes

- `jackson-rs` words a broken or lone surrogate escape in a field name as jackson-core does (`Broken surrogate pair in field name`, `Unexpected low surrogate in field name`), and counts a raw line break inside a string value in the line of an error's location, as jackson-core 2.23 does.

## [0.1.0] - 2026-11-19

The first release, published to crates.io from the commit tagged `v0.1.0`. It has no earlier version to upgrade from.
