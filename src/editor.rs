use anyhow::{bail, Context, Result};
use dialoguer::{Input, Select};
use serde::{Deserialize, Serialize};
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Editor {
    System,
    Command {
        program: String,
        #[serde(default)]
        args: Vec<String>,
    },
}
impl Editor {
    pub fn description(&self) -> String {
        match self {
            Self::System => "System default application".into(),
            Self::Command { program, args } => format!("{program} {}", args.join(" "))
                .trim_end()
                .to_string(),
        }
    }
}
fn locate(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path).filter(|p| p.is_absolute()) {
        #[cfg(windows)]
        let suffixes = [".exe", ".cmd", ".bat", ""];
        #[cfg(not(windows))]
        let suffixes = [""];
        for suffix in suffixes {
            let file = dir.join(format!("{name}{suffix}"));
            if file.is_file() {
                return Some(file);
            }
        }
    }
    None
}
pub fn choose() -> Result<Editor> {
    crate::terminal()?;
    let mut choices = vec![("System default application".to_string(), Editor::System)];
    for (name, args) in [
        ("code", vec!["--wait"]),
        ("codium", vec!["--wait"]),
        ("notepad", vec![]),
        ("nano", vec![]),
        ("vim", vec![]),
        ("nvim", vec![]),
    ] {
        if let Some(path) = locate(name) {
            choices.push((
                name.to_string(),
                Editor::Command {
                    program: path.to_string_lossy().into_owned(),
                    args: args.into_iter().map(str::to_string).collect(),
                },
            ));
        }
    }
    for variable in ["VISUAL", "EDITOR"] {
        if let Ok(value) = env::var(variable) {
            if let Ok(words) = shell_words::split(&value) {
                if let Some(program) = words.first() {
                    choices.push((
                        format!("Use {variable}: {value}"),
                        Editor::Command {
                            program: program.clone(),
                            args: words[1..].to_vec(),
                        },
                    ));
                }
            }
        }
    }
    let mut labels: Vec<_> = choices.iter().map(|(label, _)| label.clone()).collect();
    labels.push("Specify another editor".into());
    labels.push("Cancel".into());
    let index = Select::new()
        .with_prompt("Choose an editor (saved for future edits)")
        .items(&labels)
        .default(0)
        .interact()?;
    if index < choices.len() {
        return Ok(choices[index].1.clone());
    }
    if index == choices.len() + 1 {
        bail!("Editor selection cancelled; settings unchanged");
    }
    let program: String = Input::new()
        .with_prompt("Editor executable name or full path (no quotes needed)")
        .interact_text()?;
    if program.trim().is_empty() {
        bail!("Editor executable must not be empty");
    }
    let args: String = Input::new()
        .with_prompt("Arguments (optional, e.g. --wait; DevDef adds the rule file)")
        .allow_empty(true)
        .interact_text()?;
    Ok(Editor::Command {
        program,
        args: shell_words::split(&args).context("Invalid argument quoting")?,
    })
}
pub fn command(editor: &Editor, path: &Path) -> Command {
    match editor {
        Editor::Command { program, args } => {
            let mut command = Command::new(program);
            command.args(args).arg(path);
            command
        }
        Editor::System => {
            #[cfg(target_os = "windows")]
            let mut command = {
                let mut c = Command::new("rundll32.exe");
                c.arg("url.dll,FileProtocolHandler");
                c
            };
            #[cfg(target_os = "macos")]
            let mut command = Command::new("open");
            #[cfg(not(any(target_os = "windows", target_os = "macos")))]
            let mut command = Command::new("xdg-open");
            command.arg(path);
            command
        }
    }
}
pub fn open(editor: &Editor, path: &Path) -> Result<()> {
    let status = command(editor, path).status().context("Cannot start editor. Run devdef config and choose Change editor to select another application")?;
    if !status.success() {
        bail!("Editor exited unsuccessfully. Run devdef config and choose Change editor to select another application");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn launches_editor_with_rule_path_and_reports_failure() {
        let dir = tempfile::tempdir().unwrap();
        let record = dir.path().join("record.txt");
        let rule = dir.path().join("rule with spaces.md");
        #[cfg(windows)]
        let (script, mut args, source) = (
            dir.path().join("mock editor.cmd"),
            vec![],
            "@echo off\r\n<nul set /p \"=%~2\" > \"%~1\"\r\nexit /b 0\r\n",
        );
        #[cfg(windows)]
        let program = script.to_string_lossy().into_owned();
        #[cfg(not(windows))]
        let (script, program, mut args, source) = (
            dir.path().join("mock editor.sh"),
            "/bin/sh",
            vec![],
            "printf '%s' \"$2\" > \"$1\"\n",
        );
        std::fs::write(&script, source).unwrap();
        #[cfg(not(windows))]
        args.push(script.to_string_lossy().into_owned());
        args.push(record.to_string_lossy().into_owned());
        let editor = Editor::Command {
            program: program.to_string(),
            args,
        };
        open(&editor, &rule).unwrap();
        assert_eq!(
            std::fs::read_to_string(&record).unwrap(),
            rule.to_string_lossy()
        );
        #[cfg(windows)]
        std::fs::write(script, "@exit /b 7\r\n").unwrap();
        #[cfg(not(windows))]
        std::fs::write(script, "exit 7\n").unwrap();
        assert!(open(&editor, &rule)
            .unwrap_err()
            .to_string()
            .contains("devdef config"));
    }
    #[test]
    fn paths_and_arguments_are_separate() {
        let editor = Editor::Command {
            program: "C:/Editor Folder/editor.exe".into(),
            args: vec!["--wait".into(), "a b".into()],
        };
        let cmd = command(&editor, Path::new("folder with spaces/rules.md"));
        assert_eq!(cmd.get_program(), "C:/Editor Folder/editor.exe");
        assert_eq!(
            cmd.get_args().collect::<Vec<_>>(),
            vec!["--wait", "a b", "folder with spaces/rules.md"]
        );
    }
    #[test]
    fn old_settings_and_editor_roundtrip() {
        let old: crate::settings::Settings = toml::from_str("home = '/my/rules'").unwrap();
        assert!(old.editor.is_none());
        for editor in [
            Editor::System,
            Editor::Command {
                program: "editor with spaces".into(),
                args: vec!["--wait".into()],
            },
        ] {
            let settings = crate::settings::Settings {
                home: Some(PathBuf::from("/my/rules")),
                editor: Some(editor.clone()),
                library_configured: true,
            };
            let text = toml::to_string(&settings).unwrap();
            let loaded: crate::settings::Settings = toml::from_str(&text).unwrap();
            assert_eq!(loaded.editor, Some(editor));
            assert_eq!(loaded.home, settings.home);
        }
    }
    #[test]
    fn saved_editor_survives_library_changes_and_reload() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        let mut settings = crate::settings::Settings::default();
        assert!(!settings.library_configured);
        settings.editor = Some(Editor::System);
        crate::settings::save_to(&path, &settings).unwrap();
        let mut reloaded: crate::settings::Settings =
            toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(reloaded.editor, Some(Editor::System));
        assert!(!reloaded.library_configured);
        reloaded.home = Some(dir.path().join("new library"));
        reloaded.library_configured = true;
        crate::settings::save_to(&path, &reloaded).unwrap();
        let reloaded: crate::settings::Settings =
            toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(reloaded.editor, Some(Editor::System));
        assert_eq!(reloaded.home, Some(dir.path().join("new library")));
    }
}
