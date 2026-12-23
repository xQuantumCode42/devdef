use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
fn run(repo: &Path, home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_devdef"))
        .current_dir(repo)
        .env("DEVDEF_HOME", home)
        .args(args)
        .output()
        .unwrap()
}
fn ok(result: Output) -> String {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
fn fixture() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("repo with spaces");
    let home = temp.path().join("personal rules");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(home.join("rules")).unwrap();
    fs::write(home.join("rules/default.md"), "# Rules\n使用繁體中文\n").unwrap();
    ok(run(
        &repo,
        &home,
        &["init", "--agents", "codex,claude,pi", "--rules", "default"],
    ));
    (temp, repo, home)
}
#[test]
fn sync_three_agents_preserves_and_is_idempotent() {
    let (_temp, repo, home) = fixture();
    fs::write(repo.join("AGENTS.md"), "Handwritten\r\n").unwrap();
    fs::write(repo.join("CLAUDE.md"), "@existing.md\n").unwrap();
    let before = fs::read(repo.join("AGENTS.md")).unwrap();
    assert!(ok(run(&repo, &home, &["sync", "--dry-run"])).contains("使用繁體中文"));
    assert_eq!(fs::read(repo.join("AGENTS.md")).unwrap(), before);
    ok(run(&repo, &home, &["sync"]));
    let first = fs::read_to_string(repo.join("AGENTS.md")).unwrap();
    assert!(first.starts_with("Handwritten\r\n"));
    assert!(first.contains("使用繁體中文"));
    assert!(fs::read_to_string(repo.join("CLAUDE.md"))
        .unwrap()
        .starts_with("@existing.md\n"));
    assert!(ok(run(&repo, &home, &["sync"])).contains("0 file(s)"));
    assert_eq!(fs::read_to_string(repo.join("AGENTS.md")).unwrap(), first);
    fs::write(home.join("rules/default.md"), "new rule\n").unwrap();
    let nested = repo.join("child");
    fs::create_dir(&nested).unwrap();
    ok(run(&nested, &home, &["sync"]));
    assert!(fs::read_to_string(repo.join("AGENTS.md"))
        .unwrap()
        .contains("new rule"));
    assert!(!nested.join("AGENTS.md").exists());
}
#[test]
fn invalid_second_file_prevents_all_writes() {
    let (_temp, repo, home) = fixture();
    fs::write(repo.join("CLAUDE.md"), "<!-- devdef:begin -->\nbroken").unwrap();
    assert!(!run(&repo, &home, &["sync"]).status.success());
    assert!(!repo.join("AGENTS.md").exists());
}
#[test]
fn missing_library_dry_run_creates_nothing() {
    let (temp, repo, _home) = fixture();
    let absent = temp.path().join("absent");
    assert!(!run(&repo, &absent, &["sync", "--dry-run"]).status.success());
    assert!(!absent.exists());
    assert!(!repo.join("AGENTS.md").exists());
}
#[test]
fn removed_agent_loses_only_managed_content() {
    let (_temp, repo, home) = fixture();
    fs::write(repo.join("CLAUDE.md"), "Keep me\n").unwrap();
    ok(run(&repo, &home, &["sync"]));
    fs::write(
        repo.join("devdef.toml"),
        "version = 1\nagents = ['pi']\nrules = ['default']\n",
    )
    .unwrap();
    ok(run(&repo, &home, &["sync"]));
    let claude = fs::read_to_string(repo.join("CLAUDE.md")).unwrap();
    assert!(claude.starts_with("Keep me\n"));
    assert!(!claude.contains("使用繁體中文"));
    assert!(ok(run(&repo, &home, &["sync"])).contains("0 file(s)"));
}
#[test]
fn invalid_rules_and_config_are_rejected() {
    let (_temp, repo, home) = fixture();
    fs::write(home.join("rules/default.md"), "<!-- devdef:end -->").unwrap();
    assert!(!run(&repo, &home, &["sync"]).status.success());
    fs::write(
        repo.join("devdef.toml"),
        "version = 1\nagents = ['pi']\nrules = ['../secret']\n",
    )
    .unwrap();
    assert!(!run(&repo, &home, &["sync"]).status.success());
    assert!(!run(
        &repo,
        &home,
        &["init", "--agents", "pi", "--rules", "default"]
    )
    .status
    .success());
}
