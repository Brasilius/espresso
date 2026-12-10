# espresso

A lightweight, zero-dependency Rust CLI utility to keep your machine awake for a set duration or indefinitely.

## Usage

```sh
espresso              # Keep awake for 5 hours (default)
espresso --infinite   # Disable sleep indefinitely until stopped
espresso --10m        # Keep awake for 10 minutes
espresso --30m        # Keep awake for 30 minutes
espresso --1h         # Keep awake for 1 hour
espresso --2h         # Keep awake for 2 hours
espresso --24h        # Keep awake for 24 hours
```

Additional flags:

- `-d`, `--display` — Also prevent the display from sleeping
- `--tui` — Launch the interactive pixel-art TUI (prompts for your system password or requires running with `sudo espresso --tui`; standard CLI usage does not require elevated privileges)
- `-h`, `--help` — Show help message
- `-V`, `--version` — Show version

Press `Ctrl+C` at any time to stop `espresso` and immediately restore normal sleep behavior.

## Installation

Run the install script — it builds `espresso` and automatically installs it into a directory already on your `$PATH` (no manual PATH setup required):

```sh
./install.sh
```

To uninstall:

```sh
./install.sh --uninstall
```

Alternatively, install via Cargo:

```sh
cargo install --path .
```

## How It Works

- **macOS**: Uses `/usr/bin/caffeinate` tied to the `espresso` PID (`-w <pid>`) so sleep assertions are automatically released even if the process is killed.
- **Linux (Fedora, Ubuntu, and other systemd distros)**: Uses `systemd-inhibit --what=idle:sleep --mode=block` over a pipe tied to `espresso`'s lifetime, ensuring the inhibitor lock is cleanly released on exit or termination.

## CI/CD

GitHub Actions (`.github/workflows/ci.yml`) automatically checks formatting, runs Clippy, runs tests, and builds release binaries across:

- **macOS** (`macos-latest`)
- **Linux Ubuntu** (`ubuntu-latest`)
- **Linux Fedora** (`fedora:latest` container)

Pushing a version tag (e.g., `v0.1.0`) packages and publishes the binaries to a GitHub Release.
