# DevDef v0.2.0 npm packaging

User-approved scope: version 0.2.0, npm global installation from any directory, no Rust prerequisite for users, English/Chinese user instructions. Publication is a separate external action and has not been requested or performed.

The npm package contains the launcher and all six native executables (Windows/macOS/Linux x64 and ARM64). It has no runtime npm dependencies or install scripts. Native binaries are built before packing. The launcher inherits the terminal and working directory, forwards arguments and interrupt signals, and preserves the native exit status. Personal settings and Markdown files remain managed by the Rust CLI.

## Build and inspect locally

Requires Node.js 22+ and Rust for maintainers only:

```sh
cargo build --release --locked
npm test
npm run pack:local
```

`dist/local-<platform>-<arch>/devdef-0.2.0.tgz` is a host-only preview. Its metadata is private and restricted to the host OS/CPU. It can be installed with npm but cannot be published. This path allows local acceptance without pretending that other architectures were built.

Root `npm pack` / `npm publish` runs a prepack guard that refuses incomplete native payloads. `npm run pack:release` requires all six executables under native/<platform>-<arch>/ and matching Cargo/npm versions. Complete release packing must run on Linux or macOS; Windows cannot preserve Unix executable permission bits. The release script restores executable permissions before validation. It stages only package runtime files and user READMEs, removes maintainer scripts, marks executables as executable, and writes dist/release/devdef-0.2.0.tgz.

## Build complete release payload

Run the manual **Build npm package** workflow in GitHub Actions. It builds on native runners, uses musl on Linux and static CRT on Windows, combines the six targets, and performs npm installation smoke tests on each native runner. No npm credentials are used and nothing is published. Download the devdef-npm workflow artifact after all smoke jobs pass.

Publication, when separately authorized, uses the complete release tarball, not the local preview or source checkout. Registry name availability and account ownership must be checked at publication time. Both READMEs have been prepared with final installation instructions ahead of publication. After publication, verify a registry installation. No tags, pushes, release uploads or npm publications were performed locally.

## Validation

Windows x64 / Node 26.13.1:

- Rust v0.2.0 release executable built with static CRT.
- npm tests: 2 passed, 1 POSIX launcher test skipped on Windows.
- npm pack produced a roughly 686 KB local preview containing only package.json, launcher, platform map, two READMEs and the Windows executable.
- Offline npm global install into an isolated prefix succeeded with install scripts disabled; no Rust executable was invoked during installation or CLI execution.
- From a separate working directory, the installed npm command reported devdef 0.2.0, initialized three agents, previewed changes, synchronized both instruction files and reported zero changes on a repeated sync.
- Installed npm launcher also opened the interactive config menu in a real terminal; selecting Done returned successfully without changing personal settings.
- Public registry lookup for devdef returned E404; this does not reserve or guarantee the name.

Not yet verified: remote workflow runs, macOS/Linux/Windows ARM execution, registry publication/install, clean-machine runtime dependencies. Root prepack guard must reject absent targets before publication; a complete multi-platform tarball can only be produced once all native builds are present.

Latest pre-publication audit: [v0.2.0 release check](release-check-0.2.0.md).
