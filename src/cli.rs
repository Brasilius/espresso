use std::fmt;
use std::time::Duration;

pub const DEFAULT_DURATION_SECS: u64 = 5 * 60 * 60; // 5 hours

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Timed(Duration),
    Infinite,
}

impl Mode {
    pub fn label(&self) -> String {
        match self {
            Mode::Infinite => "indefinitely".to_string(),
            Mode::Timed(d) => format_duration(*d),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Run(Config),
    Tui(Config),
    Help,
    Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub mode: Mode,
    pub keep_display_awake: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ParseError {}

pub fn parse_args<I, S>(args: I) -> Result<Action, ParseError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut selected_mode: Option<(Mode, String)> = None;
    let mut keep_display_awake = false;
    let mut use_tui = false;

    for raw in args {
        let arg = raw.as_ref();
        match arg {
            "-h" | "--help" => return Ok(Action::Help),
            "-V" | "--version" => return Ok(Action::Version),
            "-d" | "--display" => keep_display_awake = true,
            "--tui" => use_tui = true,
            "--infinite" => set_mode(&mut selected_mode, Mode::Infinite, arg)?,
            "--10m" => set_mode(
                &mut selected_mode,
                Mode::Timed(Duration::from_secs(10 * 60)),
                arg,
            )?,
            "--30m" => set_mode(
                &mut selected_mode,
                Mode::Timed(Duration::from_secs(30 * 60)),
                arg,
            )?,
            "--1h" => set_mode(
                &mut selected_mode,
                Mode::Timed(Duration::from_secs(60 * 60)),
                arg,
            )?,
            "--2h" => set_mode(
                &mut selected_mode,
                Mode::Timed(Duration::from_secs(2 * 60 * 60)),
                arg,
            )?,
            "--24h" => set_mode(
                &mut selected_mode,
                Mode::Timed(Duration::from_secs(24 * 60 * 60)),
                arg,
            )?,
            other => {
                return Err(ParseError {
                    message: format!("unknown option '{other}'. Run 'espresso --help' for usage."),
                });
            }
        }
    }

    let mode = selected_mode
        .map(|(m, _)| m)
        .unwrap_or(Mode::Timed(Duration::from_secs(DEFAULT_DURATION_SECS)));

    let config = Config {
        mode,
        keep_display_awake,
    };

    if use_tui {
        Ok(Action::Tui(config))
    } else {
        Ok(Action::Run(config))
    }
}

fn set_mode(
    slot: &mut Option<(Mode, String)>,
    new_mode: Mode,
    flag: &str,
) -> Result<(), ParseError> {
    if let Some((_, existing_flag)) = slot {
        return Err(ParseError {
            message: format!(
                "conflicting options '{existing_flag}' and '{flag}': specify at most one duration option."
            ),
        });
    }
    *slot = Some((new_mode, flag.to_string()));
    Ok(())
}

pub fn format_duration(duration: Duration) -> String {
    let total_secs = duration.as_secs();
    if total_secs.is_multiple_of(3600) && total_secs >= 3600 {
        format!("{}h", total_secs / 3600)
    } else if total_secs.is_multiple_of(60) && total_secs >= 60 {
        format!("{}m", total_secs / 60)
    } else {
        format!("{total_secs}s")
    }
}

pub fn usage() -> String {
    format!(
        "\
espresso {} - Keep your machine awake

USAGE:
    espresso [OPTIONS]

OPTIONS:
    (no duration)    Keep awake for 5 hours (default)
    --infinite       Disable sleep indefinitely until stopped
    --10m            Keep awake for 10 minutes
    --30m            Keep awake for 30 minutes
    --1h             Keep awake for 1 hour
    --2h             Keep awake for 2 hours
    --24h            Keep awake for 24 hours
    -d, --display    Also prevent the display from sleeping
    --tui            Launch the interactive pixel-art TUI
    -h, --help       Print this help message
    -V, --version    Print version information

Press Ctrl+C at any time to stop and restore normal sleep behavior.",
        env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_five_hours() {
        let action = parse_args(Vec::<&str>::new()).unwrap();
        assert_eq!(
            action,
            Action::Run(Config {
                mode: Mode::Timed(Duration::from_secs(5 * 3600)),
                keep_display_awake: false,
            })
        );
    }

    #[test]
    fn parses_infinite() {
        let action = parse_args(["--infinite"]).unwrap();
        assert_eq!(
            action,
            Action::Run(Config {
                mode: Mode::Infinite,
                keep_display_awake: false,
            })
        );
    }

    #[test]
    fn parses_all_duration_flags() {
        let cases = [
            ("--10m", 10 * 60),
            ("--30m", 30 * 60),
            ("--1h", 3600),
            ("--2h", 2 * 3600),
            ("--24h", 24 * 3600),
        ];

        for (flag, expected_secs) in cases {
            let action = parse_args([flag]).unwrap();
            assert_eq!(
                action,
                Action::Run(Config {
                    mode: Mode::Timed(Duration::from_secs(expected_secs)),
                    keep_display_awake: false,
                }),
                "failed for {flag}"
            );
        }
    }

    #[test]
    fn parses_display_flag_with_duration() {
        let action = parse_args(["--30m", "--display"]).unwrap();
        assert_eq!(
            action,
            Action::Run(Config {
                mode: Mode::Timed(Duration::from_secs(30 * 60)),
                keep_display_awake: true,
            })
        );
    }

    #[test]
    fn rejects_conflicting_durations() {
        let err = parse_args(["--10m", "--1h"]).unwrap_err();
        assert!(err.message.contains("conflicting options"));

        let err = parse_args(["--infinite", "--24h"]).unwrap_err();
        assert!(err.message.contains("conflicting options"));
    }

    #[test]
    fn rejects_unknown_flag() {
        let err = parse_args(["--5m"]).unwrap_err();
        assert!(err.message.contains("unknown option"));
    }

    #[test]
    fn parses_help_and_version() {
        assert_eq!(parse_args(["--help"]).unwrap(), Action::Help);
        assert_eq!(parse_args(["-h"]).unwrap(), Action::Help);
        assert_eq!(parse_args(["--version"]).unwrap(), Action::Version);
        assert_eq!(parse_args(["-V"]).unwrap(), Action::Version);
    }

    #[test]
    fn parses_tui_flag() {
        let action = parse_args(["--tui"]).unwrap();
        assert_eq!(
            action,
            Action::Tui(Config {
                mode: Mode::Timed(Duration::from_secs(5 * 3600)),
                keep_display_awake: false,
            })
        );

        let action = parse_args(["--tui", "--30m", "-d"]).unwrap();
        assert_eq!(
            action,
            Action::Tui(Config {
                mode: Mode::Timed(Duration::from_secs(30 * 60)),
                keep_display_awake: true,
            })
        );
    }

    #[test]
    fn formats_mode_labels() {
        assert_eq!(Mode::Infinite.label(), "indefinitely");
        assert_eq!(Mode::Timed(Duration::from_secs(600)).label(), "10m");
        assert_eq!(Mode::Timed(Duration::from_secs(1800)).label(), "30m");
        assert_eq!(Mode::Timed(Duration::from_secs(3600)).label(), "1h");
        assert_eq!(Mode::Timed(Duration::from_secs(5 * 3600)).label(), "5h");
        assert_eq!(Mode::Timed(Duration::from_secs(24 * 3600)).label(), "24h");
    }
}
