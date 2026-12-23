mod editor;
mod settings;
mod sync;
use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use dialoguer::{Input, MultiSelect, Select};
use settings::Repo;
use std::{
    env, fs,
    io::{self, IsTerminal},
    path::PathBuf,
};

#[derive(Parser)]
#[command(version, about = "Personal Markdown conventions for coding agents")]
struct Cli {
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Edit a personal rule set from any directory
    Edit {
        #[arg(default_value = "default")]
        rule: String,
    },
    /// Select agents and rule sets for the current directory
    Init {
        #[arg(long, value_delimiter = ',')]
        agents: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        rules: Vec<String>,
    },
    /// Change the rule library location or editor
    Config {
        #[arg(long)]
        show: bool,
    },
    /// Sync the closest ancestor devdef.toml into agent instruction files
    Sync {
        #[arg(long)]
        dry_run: bool,
    },
}
fn terminal() -> Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        bail!("Interactive setup requires a terminal. Set DEVDEF_HOME to an absolute path; for init also pass --agents and --rules.");
    }
    Ok(())
}
fn custom_path() -> Result<PathBuf> {
    let value: String = Input::new()
        .with_prompt("Absolute library path (or ~/...)")
        .interact_text()?;
    let path = if let Some(rest) = value
        .strip_prefix("~/")
        .or_else(|| value.strip_prefix("~\\"))
    {
        dirs::home_dir()
            .context("Cannot locate home directory")?
            .join(rest)
    } else {
        PathBuf::from(value)
    };
    if !path.is_absolute() {
        bail!("Please use an absolute path");
    }
    if path.exists() && !path.is_dir() {
        bail!("Library path must be a directory");
    }
    Ok(path)
}
fn setup() -> Result<PathBuf> {
    if env::var_os("DEVDEF_HOME").is_none() && !settings::load()?.library_configured {
        terminal()?;
        println!("Default library: {}", settings::base()?.display());
        let choice = Select::new()
            .with_prompt("Where should your personal rules live?")
            .items(["Use system default", "Choose a custom path"])
            .default(0)
            .interact()?;
        let home = if choice == 1 {
            Some(custom_path()?)
        } else {
            None
        };
        settings::save(home)?;
    }
    let home = settings::home()?;
    fs::create_dir_all(home.join("rules"))?;
    let default = home.join("rules/default.md");
    if !default.exists() {
        settings::write(
            &default,
            b"# Personal conventions\n\nWrite your development rules here.\n",
        )?;
    }
    Ok(home)
}
fn configure(show: bool) -> Result<()> {
    let old = settings::home()?;
    println!("Effective library: {}", old.display());
    println!(
        "Editor: {}",
        settings::load()?
            .editor
            .map(|e| e.description())
            .unwrap_or_else(|| "Not selected (choose on first edit)".into())
    );
    if show {
        return Ok(());
    }
    terminal()?;
    let action = Select::new()
        .with_prompt("Settings")
        .items(["Change library location", "Change editor", "Done"])
        .default(0)
        .interact()?;
    if action == 2 {
        return Ok(());
    }
    if action == 1 {
        let selected = editor::choose()?;
        let mut saved = settings::load()?;
        saved.editor = Some(selected);
        settings::save_settings(&saved)?;
        println!("Editor saved. Run devdef edit to use it.");
        return Ok(());
    }
    if env::var_os("DEVDEF_HOME").is_some() {
        bail!("DEVDEF_HOME overrides saved settings. Unset it before changing the saved location.");
    }
    let choice = Select::new()
        .with_prompt("Library settings")
        .items([
            "Keep current location",
            "Choose a custom path",
            "Restore system default",
        ])
        .default(0)
        .interact()?;
    if choice == 0 {
        return Ok(());
    }
    let selected = if choice == 1 {
        Some(custom_path()?)
    } else {
        None
    };
    let destination = selected.clone().unwrap_or(settings::base()?);
    if destination == old {
        return Ok(());
    }
    if old.join("rules").is_dir() {
        let mode = Select::new()
            .with_prompt("Existing rules")
            .items([
                "Use rules at the new location",
                "Transfer existing rules (keep originals as backup)",
                "Cancel",
            ])
            .default(2)
            .interact()?;
        if mode == 2 {
            return Ok(());
        }
        if mode == 1 {
            settings::transfer(&old, &destination)?;
        }
    }
    settings::save(selected)?;
    println!("Library: {}", destination.display());
    Ok(())
}
fn edit(rule: &str) -> Result<()> {
    settings::rule_name(rule)?;
    let home = setup()?;
    let path = home.join("rules").join(format!("{rule}.md"));
    if !path.exists() {
        settings::write(&path, format!("# {rule}\n\n").as_bytes())?;
    }
    let mut saved = settings::load()?;
    let selected = match saved.editor.clone() {
        Some(editor) => editor,
        None => {
            let selected = editor::choose()?;
            saved.editor = Some(selected.clone());
            settings::save_settings(&saved)?;
            selected
        }
    };
    editor::open(&selected, &path)?;
    println!("Rules: {}", path.display());
    Ok(())
}
fn init(mut agents: Vec<String>, mut rules: Vec<String>) -> Result<()> {
    let root = env::current_dir()?;
    let path = root.join("devdef.toml");
    if path.exists() {
        bail!("devdef.toml already exists; edit it to change agent or rule selections");
    }
    let home = setup()?;
    if agents.is_empty() {
        terminal()?;
        let choices = ["codex", "claude", "pi"];
        agents = MultiSelect::new()
            .with_prompt("Agents (Space: toggle, Enter: confirm)")
            .items(choices)
            .interact()?
            .into_iter()
            .map(|i| choices[i].to_string())
            .collect();
    }
    if rules.is_empty() {
        terminal()?;
        let mut available: Vec<String> = fs::read_dir(home.join("rules"))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
            .filter_map(|e| e.path().file_stem()?.to_str().map(str::to_owned))
            .collect();
        available.sort();
        rules = MultiSelect::new()
            .with_prompt("Rule sets (Space: toggle, Enter: confirm; edit devdef.toml to reorder)")
            .items(&available)
            .interact()?
            .into_iter()
            .map(|i| available[i].clone())
            .collect();
    }
    let repo = Repo {
        version: 1,
        agents,
        rules,
    };
    repo.validate()?;
    sync::plan(&root, &home, &repo)?;
    // Never replace an existing repo configuration, including one created during prompting.
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(toml::to_string_pretty(&repo)?.as_bytes())?;
    println!(
        "Created {}. Run devdef sync --dry-run to preview.",
        path.display()
    );
    Ok(())
}
fn run() -> Result<()> {
    match Cli::parse().command {
        Action::Edit { rule } => edit(&rule),
        Action::Init { agents, rules } => init(agents, rules),
        Action::Config { show } => configure(show),
        Action::Sync { dry_run } => {
            let (root, repo) = settings::discover()?;
            let changes = sync::plan(&root, &settings::home()?, &repo)?;
            for change in &changes {
                println!(
                    "{}",
                    similar::TextDiff::from_lines(&change.old, &change.new)
                        .unified_diff()
                        .header(
                            &format!("a/{}", change.path.file_name().unwrap().to_string_lossy()),
                            &format!("b/{}", change.path.file_name().unwrap().to_string_lossy())
                        )
                );
            }
            if !dry_run {
                sync::apply(&changes)?;
            }
            println!(
                "{} file(s) {}",
                changes.len(),
                if dry_run {
                    "would change (dry-run; no files written)"
                } else {
                    "updated"
                }
            );
            Ok(())
        }
    }
}
fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error:#}");
        std::process::exit(1);
    }
}
