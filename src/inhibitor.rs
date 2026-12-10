use std::fmt;
use std::io::Read;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
pub struct InhibitorError {
    pub message: String,
}

impl fmt::Display for InhibitorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for InhibitorError {}

pub struct SleepInhibitor {
    child: Child,
    _stdin: Option<ChildStdin>,
}

impl SleepInhibitor {
    pub fn start(keep_display_awake: bool) -> Result<Self, InhibitorError> {
        Self::start_with_options(keep_display_awake, true)
    }

    /// Start the sleep inhibitor without allowing interactive Polkit password prompts
    /// (used inside the raw-mode TUI so the terminal is never hijacked).
    pub fn start_non_interactive(keep_display_awake: bool) -> Result<Self, InhibitorError> {
        Self::start_with_options(keep_display_awake, false)
    }

    fn start_with_options(
        keep_display_awake: bool,
        allow_interactive_auth: bool,
    ) -> Result<Self, InhibitorError> {
        let (program, mut args) = command_spec(keep_display_awake, std::process::id())?;
        #[cfg(target_os = "linux")]
        if !allow_interactive_auth {
            args.insert(0, "--no-ask-password".to_string());
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (allow_interactive_auth, &mut args);

        let mut command = Command::new(program);
        command
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        let mut child = command.spawn().map_err(|err| InhibitorError {
            message: format!("failed to launch '{program}': {err}"),
        })?;

        let stdin = child.stdin.take();

        // Give the inhibitor a brief moment to fail fast (e.g. missing D-Bus / logind).
        thread::sleep(Duration::from_millis(100));

        if let Some(status) = child.try_wait().map_err(|err| InhibitorError {
            message: format!("failed to check '{program}' status: {err}"),
        })? {
            let mut stderr_output = String::new();
            if let Some(mut stderr) = child.stderr.take() {
                let _ = stderr.read_to_string(&mut stderr_output);
            }
            let detail = stderr_output.trim();
            let message = if detail.is_empty() {
                format!("'{program}' exited immediately with status {status}")
            } else {
                format!("'{program}' exited immediately ({status}): {detail}")
            };
            return Err(InhibitorError { message });
        }

        Ok(Self {
            child,
            _stdin: stdin,
        })
    }

    pub fn is_alive(&mut self) -> Result<bool, InhibitorError> {
        match self.child.try_wait() {
            Ok(None) => Ok(true),
            Ok(Some(_)) => Ok(false),
            Err(err) => Err(InhibitorError {
                message: format!("failed to poll sleep inhibitor process: {err}"),
            }),
        }
    }
}

impl Drop for SleepInhibitor {
    fn drop(&mut self) {
        // Closing stdin first lets `systemd-inhibit ... cat` exit gracefully.
        self._stdin.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(target_os = "macos")]
pub fn command_spec(
    keep_display_awake: bool,
    pid: u32,
) -> Result<(&'static str, Vec<String>), InhibitorError> {
    let mut args = vec!["-i".to_string()];
    if keep_display_awake {
        args.push("-d".to_string());
    }
    args.push("-w".to_string());
    args.push(pid.to_string());
    Ok(("caffeinate", args))
}

#[cfg(target_os = "linux")]
pub fn command_spec(
    _keep_display_awake: bool,
    _pid: u32,
) -> Result<(&'static str, Vec<String>), InhibitorError> {
    Ok((
        "systemd-inhibit",
        vec![
            "--what=idle:sleep".to_string(),
            "--who=espresso".to_string(),
            "--why=Keeping machine awake via espresso".to_string(),
            "--mode=block".to_string(),
            "cat".to_string(),
        ],
    ))
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn command_spec(
    _keep_display_awake: bool,
    _pid: u32,
) -> Result<(&'static str, Vec<String>), InhibitorError> {
    Err(InhibitorError {
        message: "espresso is only supported on macOS and Linux".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_command_spec_defaults() {
        let (prog, args) = command_spec(false, 4242).unwrap();
        assert_eq!(prog, "caffeinate");
        assert_eq!(args, vec!["-i", "-w", "4242"]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_command_spec_with_display() {
        let (prog, args) = command_spec(true, 4242).unwrap();
        assert_eq!(prog, "caffeinate");
        assert_eq!(args, vec!["-i", "-d", "-w", "4242"]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_command_spec_uses_systemd_inhibit() {
        let (prog, args) = command_spec(false, 4242).unwrap();
        assert_eq!(prog, "systemd-inhibit");
        assert_eq!(
            args,
            vec![
                "--what=idle:sleep",
                "--who=espresso",
                "--why=Keeping machine awake via espresso",
                "--mode=block",
                "cat",
            ]
        );
    }
}
