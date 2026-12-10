use std::process::Command;

fn espresso_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_espresso"))
}

#[test]
fn prints_help() {
    let output = espresso_bin().arg("--help").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--infinite"));
    assert!(stdout.contains("--10m"));
    assert!(stdout.contains("--30m"));
    assert!(stdout.contains("--1h"));
    assert!(stdout.contains("--2h"));
    assert!(stdout.contains("--24h"));
    assert!(stdout.contains("--tui"));
    assert!(stdout.contains("5 hours"));
}

#[test]
fn prints_version() {
    let output = espresso_bin().arg("--version").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("espresso "));
}

#[test]
fn errors_on_conflicting_flags() {
    let output = espresso_bin()
        .args(["--10m", "--infinite"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("conflicting options"));
}

#[test]
fn errors_on_unknown_flag() {
    let output = espresso_bin().arg("--bogus").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown option"));
}

#[test]
fn tui_requires_interactive_tty() {
    let output = espresso_bin().arg("--tui").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("TTY"));
}
