//! Privilege / system-password gate for `espresso --tui`.
//!
//! Opening the TUI requires root privileges so that `systemd-inhibit` (Linux) /
//! sleep assertions never trigger interactive Polkit password prompts on top of
//! the raw-mode TUI. If already running as root (`sudo espresso --tui`), the TUI
//! opens directly; otherwise `espresso` prompts for the system password and
//! re-executes itself under `sudo`. The standard CLI is unaffected.

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, PartialEq, Eq)]
pub enum ElevationOutcome {
    /// Already running as root; proceed to launch the TUI in this process.
    AlreadyRoot,
    /// Re-executed under `sudo` and finished; exit this outer process with this code.
    ReexecFinished(u8),
    /// Could not elevate (e.g. `sudo` missing or executable path unavailable).
    Denied(String),
}

/// Returns `true` when the current process has effective UID 0 (e.g. run via `sudo`).
pub fn is_root() -> bool {
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn geteuid() -> u32;
        }
        // SAFETY: `geteuid` is a standard POSIX query with no memory or aliasing preconditions.
        unsafe { geteuid() == 0 }
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// Ensure the TUI runs with root privileges:
/// - If already root (`sudo espresso --tui`), returns `AlreadyRoot`.
/// - Otherwise prompts for the system password and re-executes `espresso` under `sudo`.
pub fn ensure_elevated_for_tui() -> ElevationOutcome {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(err) => {
            return ElevationOutcome::Denied(format!(
                "unable to locate espresso binary for sudo elevation ({err}): run 'sudo espresso --tui'."
            ));
        }
    };
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    elevate_with(is_root(), &exe, &args, reexec_via_sudo)
}

fn reexec_via_sudo(exe: &Path, args: &[OsString]) -> Result<u8, io::Error> {
    eprintln!(
        "espresso: --tui requires administrator privileges. Enter your system password (or run 'sudo espresso --tui'):"
    );

    // Clear any cached sudo timestamp so the user is explicitly prompted for their password.
    let _ = Command::new("sudo")
        .arg("-k")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let status = Command::new("sudo")
        .args(["-p", "Password: ", "--"])
        .arg(exe)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if status.success() {
        Ok(0)
    } else {
        let code = status
            .code()
            .and_then(|c| u8::try_from(c).ok())
            .filter(|&c| c != 0)
            .unwrap_or(1);
        Ok(code)
    }
}

fn elevate_with<F>(
    running_as_root: bool,
    exe: &Path,
    args: &[OsString],
    run_sudo: F,
) -> ElevationOutcome
where
    F: FnOnce(&Path, &[OsString]) -> Result<u8, io::Error>,
{
    if running_as_root {
        return ElevationOutcome::AlreadyRoot;
    }

    match run_sudo(exe, args) {
        Ok(code) => ElevationOutcome::ReexecFinished(code),
        Err(err) => ElevationOutcome::Denied(format!(
            "unable to authenticate via sudo ({err}): run 'sudo espresso --tui' to open the TUI."
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn root_proceeds_directly_without_reexec() {
        let mut called = false;
        let outcome = elevate_with(
            true,
            &PathBuf::from("/usr/local/bin/espresso"),
            &[OsString::from("--tui")],
            |_, _| {
                called = true;
                Ok(0)
            },
        );
        assert_eq!(outcome, ElevationOutcome::AlreadyRoot);
        assert!(!called);
    }

    #[test]
    fn non_root_reexecs_via_sudo_preserving_args() {
        let mut captured_exe = PathBuf::new();
        let mut captured_args: Vec<OsString> = Vec::new();
        let args = vec![OsString::from("--tui"), OsString::from("--30m")];

        let outcome = elevate_with(
            false,
            &PathBuf::from("/usr/local/bin/espresso"),
            &args,
            |exe, passed_args| {
                captured_exe = exe.to_path_buf();
                captured_args = passed_args.to_vec();
                Ok(0)
            },
        );

        assert_eq!(outcome, ElevationOutcome::ReexecFinished(0));
        assert_eq!(captured_exe, PathBuf::from("/usr/local/bin/espresso"));
        assert_eq!(captured_args, args);
    }

    #[test]
    fn failed_sudo_auth_propagates_nonzero_exit() {
        let outcome = elevate_with(
            false,
            &PathBuf::from("/usr/local/bin/espresso"),
            &[OsString::from("--tui")],
            |_, _| Ok(1),
        );
        assert_eq!(outcome, ElevationOutcome::ReexecFinished(1));
    }

    #[test]
    fn missing_sudo_bars_tui() {
        let outcome = elevate_with(
            false,
            &PathBuf::from("/usr/local/bin/espresso"),
            &[OsString::from("--tui")],
            |_, _| Err(io::Error::new(io::ErrorKind::NotFound, "sudo not found")),
        );
        match outcome {
            ElevationOutcome::Denied(msg) => assert!(msg.contains("sudo espresso --tui")),
            other => panic!("expected Denied, got {other:?}"),
        }
    }
}
