# kafhe

**Native Linux system tray utility and CLI to inhibit system sleep and idle states via systemd-logind D-Bus.**

[![Kafhe CI](https://github.com/atonab/kafhe/actions/workflows/ci.yml/badge.svg)](https://github.com/atonab/kafhe/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/atonab/kafhe?include_prereleases&label=release&color=6f42c1)](https://github.com/atonab/kafhe/releases)
[![License](https://img.shields.io/github/license/atonab/kafhe?color=4c1)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024_Edition-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)

[![D-Bus](https://img.shields.io/badge/D--Bus-systemd--logind-2b5b84?logo=linux&logoColor=white)](https://www.freedesktop.org/wiki/Software/systemd/inhibit/)
[![Protocol](https://img.shields.io/badge/Tray-StatusNotifierItem-1d99f3?logo=kde&logoColor=white)](https://specifications.freedesktop.org/status-notifier-spec/latest/)
[![Display](https://img.shields.io/badge/Display-Wayland_%7C_X11-ffbc00?logo=wayland&logoColor=black)](https://wayland.freedesktop.org/)

> Documentation: [English](README.md) · [Español](README.es.md) · [Download](https://github.com/atonab/kafhe/releases/latest) · [Contributing](CONTRIBUTING.md) · [Guía de Contribución](CONTRIBUTING.es.md)

[![Download](https://img.shields.io/badge/Download-Latest_Release-2ea44f?logo=github&logoColor=white)](https://github.com/atonab/kafhe/releases/latest)

---

## Overview

`kafhe` is a lightweight, zero-wrapper daemon and command-line tool built in Rust for Linux desktop environments implementing the StatusNotifierItem specification (such as KDE Plasma on Wayland or X11).

Instead of spawning background shell commands, `kafhe` communicates directly with `org.freedesktop.login1.Manager` over D-Bus and holds an `OwnedFd` file descriptor in memory until the timer expires or the lock is manually released.

## Key Features

- **Native D-Bus Inhibition:** Blocks `idle:sleep` directly through `systemd-logind` via `zbus` with automatic RAII descriptor cleanup.
- **System Tray Integration:** Implements StatusNotifierItem via `ksni` with an anti-aliased monochrome icon that adapts to dark and light desktop themes without shifting position on the panel.
- **Flexible Timers:** Supports indefinite locking and countdown timers up to 7 days (`10,080` minutes) with second-level precision.
- **Unix Domain Socket IPC:** Control a running tray instance from any terminal or desktop shortcut via `$XDG_RUNTIME_DIR/kafhe.sock`.
- **Custom Duration Dialog:** Optional interactive input prompt on KDE Plasma via `kdialog`.

## Requirements

- Linux distribution running `systemd-logind` and D-Bus.
- Desktop environment with StatusNotifierItem support (KDE Plasma, COSMIC, GNOME with AppIndicator extension, etc.).
- `kdialog` (optional, required only when selecting the custom duration dialog from the tray menu).
- Rust toolchain (`rustc` and `cargo`, edition 2024) when compiling from source.

## Installation

### Quick Install (`curl`)

Install the latest release binary into `~/.local/bin/kafhe`:

```bash
curl -fsSL [https://raw.githubusercontent.com/atonab/kafhe/main/install.sh](https://raw.githubusercontent.com/atonab/kafhe/main/install.sh) | sh
```

Ensure `~/.local/bin` is included in your shell `PATH`.

### AppImage

Download `kafhe-x86_64.AppImage` from the [Releases](https://github.com/atonab/kafhe/releases/latest) page, grant execution permissions, and run it directly:

```bash
chmod +x kafhe-x86_64.AppImage
./kafhe-x86_64.AppImage
```

### Precompiled Binary

Download `kafhe-linux-x86_64` from the [Releases](https://github.com/atonab/kafhe/releases/latest) page and place it in your `PATH`:

```bash
chmod +x kafhe-linux-x86_64
install -Dm755 kafhe-linux-x86_64 ~/.local/bin/kafhe
```

### Build from Source

```bash
git clone [https://github.com/atonab/kafhe.git](https://github.com/atonab/kafhe.git)
cd kafhe
cargo build --release --locked
install -Dm755 target/release/kafhe ~/.local/bin/kafhe
```

## Usage

### System Tray Daemon

Start `kafhe` without arguments to initialize the background daemon and register the tray icon:

```bash
kafhe
```

- **Left-click** on the tray icon toggles indefinite inhibition on or off.
- **Right-click** opens the context menu with status readout, preset durations, custom time prompt, and release controls.

### Command-Line Interface

Subsequent CLI invocations send commands to the active daemon over `$XDG_RUNTIME_DIR/kafhe.sock`. If no instance is running when a timer or indefinite lock is requested, `kafhe` spawns automatically in the background.

```bash
# Block sleep for a specific duration (defaults to minutes if unit is omitted)
kafhe 30
kafhe 45 mins
kafhe 2 hours
kafhe 1 day
kafhe 1 week

# Block sleep indefinitely
kafhe indefinite

# Query current timer and lock state
kafhe status

# Release the sleep lock while keeping the tray icon running
kafhe stop

# Release the sleep lock and terminate the daemon
kafhe quit
```

Verify active system locks at any time via `systemd`:

```bash
systemd-inhibit --list
```

## Project Architecture

```text
src/
├── main.rs       # Tokio async runtime, Unix socket IPC server, and 1-second ticker
├── timer.rs      # Countdown state machine, clamping, and duration formatter
├── inhibitor.rs  # D-Bus proxy to org.freedesktop.login1.Manager and OwnedFd lifecycle
└── tray.rs       # StatusNotifierItem implementation and ARGB32 icon rendering
```

## Contributing

Contributions are welcome. Please review [CONTRIBUTING.md](CONTRIBUTING.md) (or [CONTRIBUTING.es.md](CONTRIBUTING.es.md) in Spanish) before opening a pull request.

## License

This project is licensed under the [MIT License](LICENSE).
