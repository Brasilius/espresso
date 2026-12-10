//! Interactive pixel-art TUI for `espresso --tui`.

mod art;
mod auth;
mod canvas;
mod layout;
mod palette;
mod term;

use std::io::{self, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use crate::cli::{Config, Mode};
use crate::inhibitor::SleepInhibitor;
use crate::signal;

use auth::{ElevationOutcome, ensure_elevated_for_tui};
use canvas::ScreenBuffer;
use layout::{ActiveStatus, MenuItem, RenderState, render_main, render_splash};
use palette::LATTE_BG;
use term::{
    Key, TerminalGuard, install_resize_handler, is_interactive_tty, poll_key, take_resize_flag,
    terminal_size,
};

const SPLASH_DURATION: Duration = Duration::from_millis(1600);
const SPLASH_REVEAL_DURATION: Duration = Duration::from_millis(750);
const STEAM_TICK: Duration = Duration::from_millis(320);

struct ActiveBrew {
    inhibitor: SleepInhibitor,
    mode: Mode,
    started_at: Instant,
    deadline: Option<Instant>,
    keep_display_awake: bool,
}

impl ActiveBrew {
    fn status(&self, now: Instant) -> ActiveStatus {
        let elapsed = now.saturating_duration_since(self.started_at);
        let remaining = self.deadline.map(|end| end.saturating_duration_since(now));
        ActiveStatus {
            mode: self.mode,
            elapsed,
            remaining,
            keep_display_awake: self.keep_display_awake,
        }
    }
}

pub fn run(initial: Config) -> ExitCode {
    if !is_interactive_tty() {
        eprintln!("espresso: --tui requires an interactive terminal (TTY).");
        return ExitCode::from(2);
    }

    match ensure_elevated_for_tui() {
        ElevationOutcome::AlreadyRoot => {}
        ElevationOutcome::ReexecFinished(code) => return ExitCode::from(code),
        ElevationOutcome::Denied(err) => {
            eprintln!("espresso: {err}");
            return ExitCode::FAILURE;
        }
    }

    signal::install_handlers();
    install_resize_handler();

    let _guard = match TerminalGuard::enter() {
        Ok(g) => g,
        Err(err) => {
            eprintln!("espresso: {err}");
            return ExitCode::FAILURE;
        }
    };

    let (mut cols, mut rows) = terminal_size();
    let mut current = ScreenBuffer::new(cols, rows, LATTE_BG);
    let mut previous: Option<ScreenBuffer> = None;

    // Phase 1: Full-terminal "ESPRESSO" pixel-art splashscreen.
    if run_splash(&mut cols, &mut rows, &mut current, &mut previous) {
        return ExitCode::SUCCESS;
    }

    // Phase 2: Main menu with pixel-art coffee mug (left) and darker brown options menu (right).
    let mut selected_index = MenuItem::ALL
        .iter()
        .position(|item| matches!(item, MenuItem::Duration(m) if *m == initial.mode))
        .unwrap_or(0);
    let mut keep_display_awake = initial.keep_display_awake;
    let mut active_brew: Option<ActiveBrew> = None;
    let mut notice: Option<(String, bool)> = None;
    let mut steam_frame: usize = 0;
    let mut last_steam = Instant::now();

    loop {
        if signal::is_stop_requested() {
            drop(active_brew);
            return ExitCode::SUCCESS;
        }

        // Handle terminal resize (SIGWINCH or size drift).
        let resized = take_resize_flag();
        let (new_cols, new_rows) = terminal_size();
        if resized || new_cols != cols || new_rows != rows {
            cols = new_cols;
            rows = new_rows;
            current.resize_and_clear(cols, rows, LATTE_BG);
            previous = None;
        }

        // Check active inhibitor health & timer completion.
        let now = Instant::now();
        if let Some(brew) = active_brew.as_mut() {
            if let Some(end) = brew.deadline
                && now >= end
            {
                let label = brew.mode.label();
                active_brew = None;
                notice = Some((format!("{label} done • sleep restored"), false));
            } else {
                match brew.inhibitor.is_alive() {
                    Ok(true) => {}
                    Ok(false) => {
                        active_brew = None;
                        notice = Some(("Inhibitor exited unexpectedly".to_string(), true));
                    }
                    Err(err) => {
                        active_brew = None;
                        notice = Some((format!("Inhibitor error: {err}"), true));
                    }
                }
            }
        }

        // Advance steam animation frame.
        if now.saturating_duration_since(last_steam) >= STEAM_TICK {
            steam_frame = steam_frame.wrapping_add(1);
            last_steam = now;
        }

        // Render frame.
        let active_status = active_brew.as_ref().map(|b| b.status(now));
        let (notice_text, notice_is_error) = match notice.as_ref() {
            Some((msg, is_err)) => (Some(msg.as_str()), *is_err),
            None => (None, false),
        };
        let state = RenderState {
            selected_index,
            keep_display_awake,
            active: active_status.as_ref(),
            notice: notice_text,
            notice_is_error,
            steam_frame,
        };
        render_main(&mut current, &state);
        flush_frame(&current, previous.as_ref());
        previous = Some(current.clone());

        // Wait up to 80ms for keyboard input so animations & timers stay smooth.
        if let Some(key) = poll_key(80) {
            match key {
                Key::CtrlC | Key::Esc | Key::Char('q') | Key::Char('Q') => {
                    drop(active_brew);
                    return ExitCode::SUCCESS;
                }
                Key::Up => {
                    if selected_index == 0 {
                        selected_index = MenuItem::ALL.len() - 1;
                    } else {
                        selected_index -= 1;
                    }
                }
                Key::Down => {
                    selected_index = (selected_index + 1) % MenuItem::ALL.len();
                }
                Key::Char('d') | Key::Char('D') => {
                    keep_display_awake = !keep_display_awake;
                    if active_brew.is_some() {
                        notice = Some(("Display flag updated for next brew".to_string(), false));
                    }
                }
                Key::Char('s') | Key::Char('S') => {
                    if active_brew.take().is_some() {
                        notice = Some(("Stopped • sleep restored".to_string(), false));
                    }
                }
                Key::Enter | Key::Space => {
                    let item = MenuItem::ALL[selected_index];
                    match item {
                        MenuItem::Duration(mode) => {
                            // Drop any previous inhibitor before starting the new one.
                            drop(active_brew.take());
                            match SleepInhibitor::start_non_interactive(keep_display_awake) {
                                Ok(inhibitor) => {
                                    let started_at = Instant::now();
                                    let deadline = match mode {
                                        Mode::Infinite => None,
                                        Mode::Timed(d) => Some(started_at + d),
                                    };
                                    active_brew = Some(ActiveBrew {
                                        inhibitor,
                                        mode,
                                        started_at,
                                        deadline,
                                        keep_display_awake,
                                    });
                                    notice = None;
                                }
                                Err(err) => {
                                    notice = Some((err.to_string(), true));
                                }
                            }
                        }
                        MenuItem::ToggleDisplay => {
                            keep_display_awake = !keep_display_awake;
                            if active_brew.is_some() {
                                notice =
                                    Some(("Display flag updated for next brew".to_string(), false));
                            }
                        }
                        MenuItem::StopBrew => {
                            if active_brew.take().is_some() {
                                notice = Some(("Stopped • sleep restored".to_string(), false));
                            } else {
                                notice = Some(("Not currently keeping awake".to_string(), false));
                            }
                        }
                        MenuItem::Quit => {
                            drop(active_brew);
                            return ExitCode::SUCCESS;
                        }
                    }
                }
                Key::Left | Key::Right | Key::Char(_) => {}
            }
        }
    }
}

/// Run the full-terminal "ESPRESSO" splashscreen.
/// Returns `true` if the user requested an immediate exit (`Ctrl+C` or `q`).
fn run_splash(
    cols: &mut usize,
    rows: &mut usize,
    current: &mut ScreenBuffer,
    previous: &mut Option<ScreenBuffer>,
) -> bool {
    let start = Instant::now();
    loop {
        if signal::is_stop_requested() {
            return true;
        }

        let resized = take_resize_flag();
        let (new_cols, new_rows) = terminal_size();
        if resized || new_cols != *cols || new_rows != *rows {
            *cols = new_cols;
            *rows = new_rows;
            current.resize_and_clear(*cols, *rows, LATTE_BG);
            *previous = None;
        }

        let elapsed = start.elapsed();
        let reveal = (elapsed.as_secs_f32() / SPLASH_REVEAL_DURATION.as_secs_f32()).clamp(0.0, 1.0);
        render_splash(current, reveal);
        flush_frame(current, previous.as_ref());
        *previous = Some(current.clone());

        if elapsed >= SPLASH_DURATION {
            *previous = None; // Force a crisp full redraw when transitioning to main menu.
            return false;
        }

        if let Some(key) = poll_key(40) {
            return match key {
                Key::CtrlC => true,
                _ => {
                    *previous = None;
                    false
                }
            };
        }
    }
}

fn flush_frame(current: &ScreenBuffer, previous: Option<&ScreenBuffer>) {
    let seq = current.render_ansi(previous);
    if !seq.is_empty() {
        let mut stdout = io::stdout();
        let _ = stdout.write_all(seq.as_bytes());
        let _ = stdout.flush();
    }
}
