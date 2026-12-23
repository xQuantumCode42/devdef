# DevDef v0.1.0 implementation plan

Goal: locally installable cross-platform personal conventions CLI.
Architecture: path/config resolution, pure sync planner, and command/UI entry point.
Stack: Rust, clap, serde/TOML, dialoguer, dirs, similar, tempfile.
Spec: design.md. Execute in this session as authorized; no commits or publishing requested.

- [x] Build config/path module with version validation, safe rule names and location precedence.
- [x] Build sync module; test block preservation, invalid markers, CRLF and stable repeated output.
- [x] Connect edit/init/config/sync; interactive prompts must fail clearly without a terminal.
- [x] Add process tests for three agents, dry-run no writes, missing rules, ancestor discovery and agent removal.
- [x] Run formatting, tests and clippy; build release binary and document local installation.

Review focus: existing handwritten instructions; marker text inside source rules; paths with spaces; conflicting transfer destinations; missing editor; noninteractive first use. Migration must preserve source files and reject collisions before copying. Dry-run must not create a rule library.

