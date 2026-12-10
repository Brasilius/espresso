#!/usr/bin/env sh
set -eu

BINARY_NAME="espresso"
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

is_in_path() {
    case ":$PATH:" in
        *":$1:"*) return 0 ;;
        *) return 1 ;;
    esac
}

choose_install_dir() {
    # Prefer user-writable directories already on $PATH (no sudo required).
    for dir in "$HOME/.local/bin" "$HOME/bin" "/opt/homebrew/bin" "/usr/local/bin"; do
        if is_in_path "$dir" && [ -d "$dir" ] && [ -w "$dir" ]; then
            printf '%s\n' "$dir"
            return 0
        fi
    done

    # If ~/.local/bin is already in $PATH and simply doesn't exist yet, create it.
    if is_in_path "$HOME/.local/bin" && [ ! -e "$HOME/.local/bin" ]; then
        mkdir -p "$HOME/.local/bin"
        printf '%s\n' "$HOME/.local/bin"
        return 0
    fi

    # Fall back to /usr/local/bin (on default $PATH on macOS, Ubuntu, and Fedora).
    printf '%s\n' "/usr/local/bin"
}

install_binary() {
    if ! command -v cargo >/dev/null 2>&1; then
        printf 'Error: cargo is not installed. Install Rust from https://rustup.rs first.\n' >&2
        exit 1
    fi

    printf 'Building %s (release)...\n' "$BINARY_NAME"
    (cd "$SCRIPT_DIR" && cargo build --release)

    src_bin="$SCRIPT_DIR/target/release/$BINARY_NAME"
    if [ ! -f "$src_bin" ]; then
        printf 'Error: expected binary at %s\n' "$src_bin" >&2
        exit 1
    fi

    install_dir=$(choose_install_dir)
    dest_bin="$install_dir/$BINARY_NAME"

    if [ -d "$install_dir" ] && [ -w "$install_dir" ]; then
        install -m 755 "$src_bin" "$dest_bin"
    else
        printf 'Installing to %s requires elevated privileges (sudo)...\n' "$install_dir"
        sudo mkdir -p "$install_dir"
        sudo install -m 755 "$src_bin" "$dest_bin"
    fi

    printf 'Installed %s to %s\n' "$BINARY_NAME" "$dest_bin"

    if command -v "$BINARY_NAME" >/dev/null 2>&1; then
        printf 'Verified: %s\n' "$("$BINARY_NAME" --version)"
    else
        printf 'Note: %s is not currently in your PATH. Restart your shell or add it to PATH.\n' "$install_dir"
    fi
}

uninstall_binary() {
    removed=0
    for dir in "$HOME/.local/bin" "$HOME/bin" "/opt/homebrew/bin" "/usr/local/bin"; do
        target="$dir/$BINARY_NAME"
        if [ -f "$target" ]; then
            if [ -w "$dir" ]; then
                rm -f "$target"
            else
                sudo rm -f "$target"
            fi
            printf 'Removed %s\n' "$target"
            removed=1
        fi
    done

    if [ "$removed" -eq 0 ]; then
        printf '%s was not found in standard PATH directories.\n' "$BINARY_NAME"
    fi
}

case "${1:-}" in
    --uninstall)
        uninstall_binary
        ;;
    -h|--help)
        printf 'Usage: %s [--uninstall]\n' "$0"
        printf 'Builds and installs %s directly into a directory on your PATH.\n' "$BINARY_NAME"
        ;;
    "")
        install_binary
        ;;
    *)
        printf 'Unknown option: %s\nUsage: %s [--uninstall]\n' "$1" "$0" >&2
        exit 2
        ;;
esac
