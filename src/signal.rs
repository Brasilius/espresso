use std::sync::atomic::{AtomicBool, Ordering};

static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

pub fn is_stop_requested() -> bool {
    STOP_REQUESTED.load(Ordering::SeqCst)
}

#[cfg(unix)]
pub fn install_handlers() {
    use std::ffi::c_int;

    const SIGINT: c_int = 2;
    const SIGTERM: c_int = 15;

    extern "C" fn handle_signal(_sig: c_int) {
        STOP_REQUESTED.store(true, Ordering::SeqCst);
    }

    type SigHandler = extern "C" fn(c_int);

    unsafe extern "C" {
        fn signal(sig: c_int, handler: SigHandler) -> usize;
    }

    // SAFETY: `handle_signal` only performs an atomic store, which is async-signal-safe.
    unsafe {
        signal(SIGINT, handle_signal);
        signal(SIGTERM, handle_signal);
    }
}

#[cfg(not(unix))]
pub fn install_handlers() {}
