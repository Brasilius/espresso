//! Zero-dependency Unix terminal raw mode, alternate screen, size detection, and input reading.

use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

static RESIZE_REQUESTED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Space,
    Esc,
    CtrlC,
    Char(char),
}

/// Check whether stdin and stdout are connected to an interactive terminal.
pub fn is_interactive_tty() -> bool {
    #[cfg(unix)]
    {
        use std::ffi::c_int;
        unsafe extern "C" {
            fn isatty(fd: c_int) -> c_int;
        }
        // SAFETY: `isatty` is a standard POSIX query on file descriptors 0 and 1.
        unsafe { isatty(0) == 1 && isatty(1) == 1 }
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// Register a `SIGWINCH` handler so terminal resizes trigger an immediate redraw.
pub fn install_resize_handler() {
    #[cfg(unix)]
    {
        use std::ffi::c_int;

        const SIGWINCH: c_int = 28;

        extern "C" fn handle_winch(_sig: c_int) {
            RESIZE_REQUESTED.store(true, Ordering::SeqCst);
        }

        type SigHandler = extern "C" fn(c_int);

        unsafe extern "C" {
            fn signal(sig: c_int, handler: SigHandler) -> usize;
        }

        // SAFETY: `handle_winch` only performs an async-signal-safe atomic store.
        unsafe {
            signal(SIGWINCH, handle_winch);
        }
    }
}

pub fn take_resize_flag() -> bool {
    RESIZE_REQUESTED.swap(false, Ordering::SeqCst)
}

/// Query current terminal dimensions `(cols, rows)`.
pub fn terminal_size() -> (usize, usize) {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::ffi::{c_int, c_ulong};

        #[repr(C)]
        struct Winsize {
            ws_row: u16,
            ws_col: u16,
            ws_xpixel: u16,
            ws_ypixel: u16,
        }

        #[cfg(target_os = "linux")]
        const TIOCGWINSZ: c_ulong = 0x5413;
        #[cfg(target_os = "macos")]
        const TIOCGWINSZ: c_ulong = 0x4008_7468;

        unsafe extern "C" {
            fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
        }

        let mut ws = Winsize {
            ws_row: 0,
            ws_col: 0,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };

        // SAFETY: `ws` is a properly initialized `Winsize` struct passed to `TIOCGWINSZ`.
        let rc = unsafe { ioctl(1, TIOCGWINSZ, &mut ws) };
        if rc == 0 && ws.ws_col > 0 && ws.ws_row > 0 {
            return (ws.ws_col as usize, ws.ws_row as usize);
        }
    }

    // Fallback: environment variables or sensible default.
    let cols = std::env::var("COLUMNS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(80);
    let rows = std::env::var("LINES")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(24);
    (cols, rows)
}

/// RAII guard that enters raw mode + alternate screen and restores the terminal on drop.
pub struct TerminalGuard {
    saved_stty: Option<String>,
}

impl TerminalGuard {
    pub fn enter() -> Result<Self, String> {
        let saved_output = Command::new("stty")
            .arg("-g")
            .stdin(Stdio::inherit())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .map_err(|err| format!("failed to query terminal state via stty: {err}"))?;

        let saved_stty = if saved_output.status.success() {
            let state = String::from_utf8_lossy(&saved_output.stdout)
                .trim()
                .to_string();
            if state.is_empty() { None } else { Some(state) }
        } else {
            None
        };

        let status = Command::new("stty")
            .args([
                "-icanon", "-echo", "-isig", "-ixon", "min", "1", "time", "0",
            ])
            .stdin(Stdio::inherit())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|err| format!("failed to enable raw terminal mode: {err}"))?;

        if !status.success() {
            return Err("failed to configure terminal raw mode via stty".to_string());
        }

        // Enter alternate screen buffer and hide cursor.
        let mut stdout = io::stdout();
        let _ = stdout.write_all(b"\x1b[?1049h\x1b[?25l\x1b[2J");
        let _ = stdout.flush();

        Ok(Self { saved_stty })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        // Reset colors, show cursor, leave alternate screen.
        let _ = stdout.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = stdout.flush();

        if let Some(ref saved) = self.saved_stty {
            let _ = Command::new("stty")
                .arg(saved)
                .stdin(Stdio::inherit())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        } else {
            let _ = Command::new("stty")
                .arg("sane")
                .stdin(Stdio::inherit())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

/// Poll stdin for up to `timeout_ms` milliseconds and decode a keypress if available.
pub fn poll_key(timeout_ms: i32) -> Option<Key> {
    let first = poll_byte(timeout_ms)?;
    match first {
        0x03 => Some(Key::CtrlC),
        b'\r' | b'\n' => Some(Key::Enter),
        b' ' => Some(Key::Space),
        0x1b => {
            // Check for ANSI escape sequence (arrows).
            let Some(second) = poll_byte(15) else {
                return Some(Key::Esc);
            };
            if second == b'[' || second == b'O' {
                let Some(third) = poll_byte(15) else {
                    return Some(Key::Esc);
                };
                match third {
                    b'A' => Some(Key::Up),
                    b'B' => Some(Key::Down),
                    b'C' => Some(Key::Right),
                    b'D' => Some(Key::Left),
                    _ => Some(Key::Esc),
                }
            } else {
                Some(Key::Esc)
            }
        }
        b'k' | b'K' => Some(Key::Up),
        b'j' | b'J' => Some(Key::Down),
        b if (0x20..=0x7e).contains(&b) => Some(Key::Char(b as char)),
        _ => None,
    }
}

#[cfg(unix)]
fn poll_byte(timeout_ms: i32) -> Option<u8> {
    use std::ffi::{c_int, c_void};

    #[cfg(target_os = "macos")]
    type NfdsT = std::ffi::c_uint;
    #[cfg(not(target_os = "macos"))]
    type NfdsT = std::ffi::c_ulong;

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: i16,
        revents: i16,
    }

    const POLLIN: i16 = 0x0001;

    unsafe extern "C" {
        fn poll(fds: *mut PollFd, nfds: NfdsT, timeout: c_int) -> c_int;
        fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    }

    let mut pfd = PollFd {
        fd: 0,
        events: POLLIN,
        revents: 0,
    };

    // SAFETY: `pfd` points to a valid `PollFd` for fd 0.
    let ready = unsafe { poll(&mut pfd, 1, timeout_ms) };
    if ready <= 0 || (pfd.revents & POLLIN) == 0 {
        return None;
    }

    let mut byte = 0u8;
    // SAFETY: `byte` is a valid 1-byte buffer on the stack.
    let n = unsafe { read(0, (&mut byte as *mut u8).cast::<c_void>(), 1) };
    if n == 1 { Some(byte) } else { None }
}

#[cfg(not(unix))]
fn poll_byte(_timeout_ms: i32) -> Option<u8> {
    None
}
