# DevDef v0.1.0 design

Approved scope: Rust CLI, TOML repo configuration, personal Markdown rule sets outside the source repository. Commands: edit, init, config, sync and sync --dry-run. Built-in agents: Codex and Pi share AGENTS.md; Claude receives the same rules directly in CLAUDE.md. Skills and custom adapters are deferred.

Location precedence: DEVDEF_HOME, saved custom location, platform config directory/devdef. A small settings.toml in the platform config directory remembers the custom location. First-use edit/init offers default or custom location. config shows the effective location and offers changing/resetting it. A change offers using destination rules or transferring existing rules, refuses collisions, and retains originals as a safety copy.

Repo devdef.toml stores version=1, agents and ordered rules names. init asks for agents and rule sets, refuses replacing existing configuration. sync resolves repo configuration by walking upward; output paths are relative to that configuration. Generated files may be committed; personal rules are not copied into the tool source.

Adapters replace only a delimited HTML comment block. Invalid or duplicate delimiters fail before any output is written. Handwritten bytes outside the block are preserved, including CRLF. All inputs and outputs are planned before writing. Dry-run prints unified diffs and performs no writes, including on first use. Identical output is not rewritten. Removed agents have their managed blocks removed on the next sync.

Editor selection: first edit offers system association, detected editors, optional VISUAL/EDITOR suggestions and a custom executable with separate arguments. The saved choice is reused and can be changed through config. Library changes preserve the editor; editor-only setup does not suppress first-use library setup. Rule names are single safe filename stems. No scripts embedded in rules are executed.

Approaches considered in discussion: Rust vs Node CLI; Rust chosen with future npm binary packaging deferred. YAML vs TOML; TOML selected. Home dotfolder vs native platform directory; native directory plus interactive override selected. Direct Claude output chosen to avoid version-dependent import behavior.

Validation: unit and process tests for preservation, malformed blocks, idempotence, dry-run, configuration discovery, missing rules and multiple agents. Native agent loading and macOS/Linux runtime checks must be reported separately from Windows CLI tests.

