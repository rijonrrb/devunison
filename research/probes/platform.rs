use std::process::Command;
#[test]
fn windows_or_macos_target() {
    assert!(cfg!(target_os = "windows") || cfg!(target_os = "macos"));
}
#[test]
fn child_env_isolated() {
    let key = "DEVUNISON_FEASIBILITY_ONLY";
    let output = if cfg!(windows) {
        Command::new("cmd").args(["/d", "/c", "set DEVUNISON_FEASIBILITY_ONLY"]).env(key, "isolated").output()
    } else {
        Command::new("/usr/bin/printenv").arg(key).env(key, "isolated").output()
    }.expect("child launch");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("isolated"));
    assert_ne!(std::env::var(key).ok().as_deref(), Some("isolated"));
}