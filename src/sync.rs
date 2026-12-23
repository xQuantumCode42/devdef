use crate::settings::{self, Repo};
use anyhow::{bail, Context, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};
const START: &str = "<!-- devdef:begin -->";
const END: &str = "<!-- devdef:end -->";

pub fn render(old: &str, content: Option<&str>) -> Result<String> {
    let starts: Vec<_> = old.match_indices(START).map(|(i, _)| i).collect();
    let ends: Vec<_> = old.match_indices(END).map(|(i, _)| i).collect();
    let range = match (starts.as_slice(), ends.as_slice()) {
        ([], []) => None,
        ([s], [e]) if s < e => Some((*s, e + END.len())),
        _ => bail!("Malformed or duplicate DevDef markers; repair the file before syncing"),
    };
    if let Some((s, e)) = range {
        if s > 0 && !old[..s].ends_with('\n') {
            bail!("DevDef start marker must occupy its own line");
        }
        if !old[e..].is_empty() && !old[e..].starts_with('\n') && !old[e..].starts_with("\r\n") {
            bail!("DevDef end marker must occupy its own line");
        }
    }
    let nl = if old.contains("\r\n") { "\r\n" } else { "\n" };
    let block = content.map(|text| {
        format!(
            "{START}{nl}{}{nl}{END}",
            text.replace("\r\n", "\n").trim_end().replace('\n', nl)
        )
    });
    match (range, block) {
        (Some((s, e)), block) => Ok(format!(
            "{}{}{}",
            &old[..s],
            block.unwrap_or_default(),
            &old[e..]
        )),
        (None, Some(block)) => {
            let separator = if old.is_empty() || old.ends_with("\n\n") || old.ends_with("\r\n\r\n")
            {
                "".to_string()
            } else if old.ends_with('\n') {
                nl.to_string()
            } else {
                format!("{nl}{nl}")
            };
            Ok(format!("{old}{separator}{block}{nl}"))
        }
        (None, None) => Ok(old.to_owned()),
    }
}
pub struct Change {
    pub path: PathBuf,
    pub old: String,
    pub new: String,
}
pub fn plan(root: &Path, home: &Path, repo: &Repo) -> Result<Vec<Change>> {
    repo.validate()?;
    let mut parts = Vec::new();
    for name in &repo.rules {
        let path = home.join("rules").join(format!("{name}.md"));
        let text = fs::read_to_string(&path)
            .with_context(|| format!("Cannot read rule {}", path.display()))?;
        if text.contains(START) || text.contains(END) {
            bail!("Rule {name} contains reserved DevDef markers");
        }
        parts.push(text.trim_end().to_owned());
    }
    let content = parts.join("\n\n");
    let mut changes = Vec::new();
    for (file, active) in [
        (
            "AGENTS.md",
            repo.agents.iter().any(|a| a == "codex" || a == "pi"),
        ),
        ("CLAUDE.md", repo.agents.iter().any(|a| a == "claude")),
    ] {
        let path = root.join(file);
        if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
            bail!("Refusing symlink output {}", path.display());
        }
        let old = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        let new = render(&old, active.then_some(content.as_str()))
            .with_context(|| format!("Cannot update {file}"))?;
        if old != new {
            changes.push(Change { path, old, new });
        }
    }
    Ok(changes)
}
pub fn apply(changes: &[Change]) -> Result<()> {
    // Check every file again before beginning to write.
    for change in changes {
        let current = match fs::read_to_string(&change.path) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        if current != change.old {
            bail!("{} changed during sync; retry", change.path.display());
        }
    }
    for change in changes {
        settings::write(&change.path, change.new.as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_and_repeat() {
        for nl in ["\n", "\r\n"] {
            let old = format!("手寫規範{nl}");
            let new = render(&old, Some("new rule\nsecond")).unwrap();
            assert!(new.starts_with(&old));
            assert_eq!(render(&new, Some("new rule\nsecond")).unwrap(), new);
            let modified = render(&new, Some("changed")).unwrap();
            assert!(modified.starts_with(&old));
            assert!(!modified.contains("new rule"));
        }
    }
    #[test]
    fn reject_malformed() {
        for text in [
            START.to_string(),
            END.to_string(),
            format!("{END}\n{START}"),
            format!("{START}\n{END}\n{END}"),
        ] {
            assert!(render(&text, Some("x")).is_err());
        }
    }
    #[test]
    fn preserve_suffix() {
        let old = format!("before\n{START}\nold\n{END}\nafter");
        assert_eq!(
            render(&old, Some("new")).unwrap(),
            format!("before\n{START}\nnew\n{END}\nafter")
        );
    }
}
