use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub home: Option<PathBuf>,
    pub editor: Option<crate::editor::Editor>,
    // Older settings files were only written after library setup.
    #[serde(default = "legacy_library_configured")]
    pub library_configured: bool,
}
fn legacy_library_configured() -> bool {
    true
}

pub fn base() -> Result<PathBuf> {
    Ok(dirs::config_dir()
        .context("Cannot locate user configuration directory")?
        .join("devdef"))
}
pub fn load() -> Result<Settings> {
    let path = base()?.join("settings.toml");
    if !path.exists() {
        return Ok(Settings::default());
    }
    Ok(toml::from_str(&fs::read_to_string(path)?)?)
}
pub fn home() -> Result<PathBuf> {
    if let Some(value) = env::var_os("DEVDEF_HOME") {
        if value.is_empty() {
            bail!("DEVDEF_HOME must not be empty");
        }
        let path = PathBuf::from(value);
        if !path.is_absolute() {
            bail!("DEVDEF_HOME must be an absolute path");
        }
        return Ok(path);
    }
    let path = load()?.home.unwrap_or(base()?);
    if !path.is_absolute() {
        bail!("Saved library location must be an absolute path");
    }
    Ok(path)
}
pub fn save(home: Option<PathBuf>) -> Result<()> {
    let mut settings = load()?;
    settings.home = home;
    settings.library_configured = true;
    save_settings(&settings)
}
pub fn save_settings(settings: &Settings) -> Result<()> {
    let base = base()?;
    fs::create_dir_all(&base)?;
    save_to(&base.join("settings.toml"), settings)
}
pub fn save_to(path: &Path, settings: &Settings) -> Result<()> {
    write(path, toml::to_string_pretty(settings)?.as_bytes())
}
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut file = tempfile::NamedTempFile::new_in(path.parent().context("Missing parent")?)?;
    if let Ok(metadata) = fs::metadata(path) {
        file.as_file().set_permissions(metadata.permissions())?;
    }
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}
pub fn rule_name(name: &str) -> Result<()> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        bail!("Invalid rule name {name:?}; use letters, numbers, - or _");
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repo {
    pub version: u32,
    pub agents: Vec<String>,
    pub rules: Vec<String>,
}
impl Repo {
    pub fn validate(&self) -> Result<()> {
        if self.version != 1 {
            bail!("Unsupported configuration version {}", self.version);
        }
        if self.agents.is_empty() || self.rules.is_empty() {
            bail!("Select at least one agent and rule set");
        }
        for agent in &self.agents {
            if !["codex", "claude", "pi"].contains(&agent.as_str()) {
                bail!("Unknown agent: {agent}");
            }
        }
        for rule in &self.rules {
            rule_name(rule)?;
        }
        for values in [&self.agents, &self.rules] {
            let unique: std::collections::HashSet<_> = values.iter().collect();
            if unique.len() != values.len() {
                bail!("Duplicate configuration entries");
            }
        }
        Ok(())
    }
}
pub fn discover() -> Result<(PathBuf, Repo)> {
    for dir in env::current_dir()?.ancestors() {
        let path = dir.join("devdef.toml");
        if path.exists() {
            let repo: Repo = toml::from_str(&fs::read_to_string(&path)?)
                .with_context(|| format!("Invalid {}", path.display()))?;
            repo.validate()?;
            return Ok((dir.to_owned(), repo));
        }
    }
    bail!("No devdef.toml found; run devdef init in the target repository")
}

/// Transfer regular rule files without overwriting destinations or removing originals.
pub fn transfer(source: &Path, destination: &Path) -> Result<()> {
    let mut copies = Vec::new();
    for entry in fs::read_dir(source.join("rules"))? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            bail!("Transfer supports regular rule files only; move this library manually");
        }
        let target = destination.join("rules").join(entry.file_name());
        if target.try_exists()? {
            bail!(
                "Destination {} already exists; nothing transferred",
                target.display()
            );
        }
        copies.push((entry.path(), target));
    }
    fs::create_dir_all(destination.join("rules"))?;
    for (source, target) in copies {
        use std::io::Write;
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)?;
        out.write_all(&fs::read(source)?)?;
        out.sync_all()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transfer_preserves_originals_and_refuses_collisions() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("dest");
        fs::create_dir_all(source.join("rules")).unwrap();
        fs::write(source.join("rules/default.md"), "personal rule").unwrap();
        transfer(&source, &dest).unwrap();
        assert_eq!(
            fs::read(source.join("rules/default.md")).unwrap(),
            fs::read(dest.join("rules/default.md")).unwrap()
        );
        fs::write(source.join("rules/other.md"), "another").unwrap();
        assert!(transfer(&source, &dest).is_err());
        assert!(!dest.join("rules/other.md").exists());
    }
    #[test]
    fn names_and_versions() {
        for name in ["", "../secret", "a/b", "a\\b", ".", "x.md"] {
            assert!(rule_name(name).is_err());
        }
        assert!(rule_name("rust-2026_edition").is_ok());
        let repo = Repo {
            version: 2,
            agents: vec!["pi".into()],
            rules: vec!["default".into()],
        };
        assert!(repo.validate().is_err());
    }
}
