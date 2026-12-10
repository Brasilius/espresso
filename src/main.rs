mod cli;
mod inhibitor;
mod signal;
mod tui;

use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

use cli::{Action, Config, Mode, parse_args, usage};
use inhibitor::SleepInhibitor;

const POLL_INTERVAL: Duration = Duration::from_millis(200);

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    let config = match parse_args(&args) {
        Ok(Action::Help) => {
            println!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Ok(Action::Version) => {
            println!("espresso {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Ok(Action::Run(cfg)) => cfg,
        Ok(Action::Tui(cfg)) => return tui::run(cfg),
        Err(err) => {
            eprintln!("espresso: {err}");
            return ExitCode::from(2);
        }
    };

    run(config)
}

fn run(config: Config) -> ExitCode {
    signal::install_handlers();

    let mut inhibitor = match SleepInhibitor::start(config.keep_display_awake) {
        Ok(inh) => inh,
        Err(err) => {
            eprintln!("espresso: {err}");
            return ExitCode::FAILURE;
        }
    };

    let display_note = if config.keep_display_awake {
        " (including display)"
    } else {
        ""
    };

    match config.mode {
        Mode::Infinite => {
            println!(
                "espresso: keeping machine awake indefinitely{display_note} (press Ctrl+C to stop)"
            );
        }
        Mode::Timed(duration) => {
            println!(
                "espresso: keeping machine awake for {}{display_note} (press Ctrl+C to stop)",
                cli::format_duration(duration)
            );
        }
    }

    let deadline = match config.mode {
        Mode::Infinite => None,
        Mode::Timed(duration) => Some(Instant::now() + duration),
    };

    loop {
        if signal::is_stop_requested() {
            drop(inhibitor);
            println!("\nespresso: stopped, normal sleep behavior restored.");
            return ExitCode::SUCCESS;
        }

        if let Some(end) = deadline
            && Instant::now() >= end
        {
            drop(inhibitor);
            println!(
                "espresso: {} elapsed, normal sleep behavior restored.",
                config.mode.label()
            );
            return ExitCode::SUCCESS;
        }

        match inhibitor.is_alive() {
            Ok(true) => {}
            Ok(false) => {
                // If Ctrl+C was pressed, the child may have received SIGINT first.
                if signal::is_stop_requested() {
                    println!("\nespresso: stopped, normal sleep behavior restored.");
                    return ExitCode::SUCCESS;
                }
                eprintln!("espresso: sleep inhibitor exited unexpectedly.");
                return ExitCode::FAILURE;
            }
            Err(err) => {
                eprintln!("espresso: {err}");
                return ExitCode::FAILURE;
            }
        }

        let sleep_for = match deadline {
            Some(end) => end
                .saturating_duration_since(Instant::now())
                .min(POLL_INTERVAL),
            None => POLL_INTERVAL,
        };
        thread::sleep(sleep_for);
    }
}
