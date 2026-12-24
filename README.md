# DevDef

[繁體中文](readme-zh.md) | English

Maintain personal development rules in Markdown and sync them to Codex, Claude Code, and Pi. Update your rules, then sync each project without reinstalling DevDef.

## Install

Install [Node.js 22 or newer](https://nodejs.org/en/download), which includes npm. You do not need Rust or the DevDef source code.

Run this from any directory:

```sh
npm install -g devdef
devdef --version
```

You can now use `devdef` from any project. Windows, macOS, and Linux packages support x64 and ARM64.

If the command is not found, reopen your terminal and check that npm’s global executable directory is on PATH.

To update:

```sh
npm install -g devdef@latest
```

To uninstall:

```sh
npm uninstall -g devdef
```

Updating or uninstalling the tool keeps your personal rule library.

## Get started

**1. Write your personal rules**

Run this from any directory:

```sh
devdef edit
```

On first use, DevDef guides you through choosing a rule library location, then opens `rules/default.md` inside that library, rather than in your current project. If you choose the system default, the file is located at:

| System | Default rule file |
|---|---|
| Windows | `%APPDATA%\devdef\rules\default.md` |
| macOS | `~/Library/Application Support/devdef/rules/default.md` |
| Linux | `~/.config/devdef/rules/default.md`, or `$XDG_CONFIG_HOME/devdef/rules/default.md` if `XDG_CONFIG_HOME` is set |

For example, on Windows this is usually `C:\Users\YourName\AppData\Roaming\devdef\rules\default.md`. You do not need to locate it manually: `devdef edit` opens it for you. Write rules in plain language, for example:

```markdown
- Reply in Traditional Chinese.
- Read the project’s existing instructions before changing code.
- Keep READMEs concise and focused on user tasks.
```

**2. Set up a project**

Run this once from your target project’s root directory and select your agents and rule sets:

```sh
devdef init
```

**3. Preview and sync**

```sh
devdef sync --dry-run  # Preview changes without writing files
devdef sync            # Apply changes
```

Rules for Codex and Pi go into `AGENTS.md`; rules for Claude Code go into `CLAUDE.md`. DevDef preserves handwritten content outside its managed block and leaves unchanged files untouched.

After editing your rules, run `devdef sync` in each project again. You can also run it from a project subdirectory. You may need to restart an active agent session for it to load the updated rules.

You can commit `devdef.toml` and generated instruction files with your project. Your personal rule library stays separate.

## Manage rules and storage

```sh
devdef edit rust       # Create or edit rules/rust.md
devdef config          # Change the library location or restore the default
devdef config --show   # Show the current location
```

To store your rules in your own folder, such as `D:\MyRules`:

1. Run `devdef config` from any directory.
2. Select **Change library location**, then **Choose a custom path**.
3. Enter the full library folder path, such as `D:\MyRules`. On macOS or Linux, you can enter `~/MyRules`.
4. If the old location contains rules, select **Transfer existing rules** to copy them to the new location and keep the originals, or **Use rules at the new location** to use the destination’s rules. Conflicting files are never overwritten.

Your choice is saved automatically. Afterward, `devdef edit` opens `D:\MyRules\rules\default.md`, and `devdef sync` reads your rules from that library. You do not need to specify the path each time. To return to the default location, select **Change library location**, then **Restore system default** in `devdef config`.

For everyday use, configure the location with `devdef config`. The `DEVDEF_HOME` environment variable is for scripts or temporary overrides and takes precedence over your saved choice. If DevDef reports that it is active, unset it in your current terminal before configuring the location:

```powershell
# PowerShell
Remove-Item Env:DEVDEF_HOME
devdef config
```

```sh
# Bash / Zsh
unset DEVDEF_HOME
devdef config
```

If you previously set `DEVDEF_HOME` in your system environment or shell startup file, remove it there too so that it does not override your choice in future terminals.

## Change agents or rule sets

Each project’s `devdef.toml` records which agents it uses and which personal rule sets to apply. For example:

```toml
version = 1
agents = ["codex", "claude", "pi"]
rules = ["default", "rust"]
```

This configuration reads `rules/default.md` from your personal library, appends `rules/rust.md`, and writes the combined rules into this project’s `AGENTS.md` and `CLAUDE.md`.

To change your selections, edit this configuration and run `devdef sync` in that project. Sync goes from your personal library to the current project. It does not write project edits back to your personal library. Other projects are updated only when you sync them separately.

Rule names use letters, numbers, `-`, or `_`, without `.md`. Removing an agent removes its managed block on the next sync while preserving handwritten content.

## Add rules just for this project

Edit the project’s instruction file: `AGENTS.md` for Codex/Pi, or `CLAUDE.md` for Claude Code. Write project-specific rules outside the two DevDef markers, for example above them:

```markdown
# Rules for this project

- Use PostgreSQL.
- Run cargo test after changing code.

<!-- devdef:begin -->
DevDef fills the space between these markers with your personal rules.
<!-- devdef:end -->
```

The project rules in this example apply only to this project. When you run `devdef sync` again, DevDef updates only the content between the markers and keeps your handwritten rules above them. Avoid editing content between the markers: the next sync replaces it.

If you use both Codex/Pi and Claude Code, add your project rules to both `AGENTS.md` and `CLAUDE.md`. DevDef does not sync this handwritten content between files.

## Choose an editor

The first time you run `devdef edit`, DevDef asks which application you want to use:

- **System default application** opens Markdown files with your system’s default application.
- Editors listed in the menu are detected from commands available on your computer.
- **Specify another editor** lets you enter a command name or the full path to an editor executable. Enter any startup arguments at the next prompt, or press Enter to leave them empty.

For example, to use VS Code, select `code` if it appears. Otherwise, select **Specify another editor**, enter `code`, and enter `--wait` for the arguments. Executable paths do not need quotes, even if they contain spaces. DevDef adds the rule file path for you.

Your choice is saved. Future `devdef edit` and `devdef edit rust` commands use the same editor, without requiring environment variables.

To change your editor:

1. Run `devdef config` from any directory.
2. Select **Change editor**.
3. Choose another editor. Your next `devdef edit` uses the new choice.

Use `devdef config --show` to see your current choice. If the system default only previews Markdown, or your editor has been removed, follow the steps above to choose an application that can edit text. Selecting **Cancel** keeps your previous setting.
