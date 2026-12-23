# kafhe

**Native cross-platform system tray utility and CLI to inhibit system sleep and idle states.**

[![Kafhe CI](https://github.com/atonab/kafhe/actions/workflows/ci.yml/badge.svg)](https://github.com/atonab/kafhe/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/atonab/kafhe?include_prereleases&label=release&color=6f42c1)](https://github.com/atonab/kafhe/releases)
[![License](https://img.shields.io/github/license/atonab/kafhe?color=4c1)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024_Edition-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)

[![Linux](https://img.shields.io/badge/Linux-systemd--logind_D--Bus-2b5b84?logo=linux&logoColor=white)](https://www.freedesktop.org/wiki/Software/systemd/inhibit/)
[![Windows](https://img.shields.io/badge/Windows-SetThreadExecutionState-0078d6?logo=windows&logoColor=white)](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setthreadexecutionstate)
[![Protocol](https://img.shields.io/badge/Tray-StatusNotifierItem-1d99f3?logo=kde&logoColor=white)](https://specifications.freedesktop.org/status-notifier-spec/latest/)
[![Display](https://img.shields.io/badge/Display-Wayland_%7C_X11-ffbc00?logo=wayland&logoColor=black)](https://wayland.freedesktop.org/)

> Documentation: [English](README.en.md) · [Español](README.md) · [Download](https://github.com/atonab/kafhe/releases/latest) · [Contributing](CONTRIBUTING.en.md) · [Guía de Contribución](CONTRIBUTING.md)

[![Download](https://img.shields.io/badge/Download-Latest_Release-2ea44f?logo=github&logoColor=white)](https://github.com/atonab/kafhe/releases/latest)

---

## Overview

`kafhe` is a lightweight daemon and command-line tool written in Rust for Linux and Windows desktop environments.

On **Linux**, `kafhe` communicates directly with `org.freedesktop.login1.Manager` over D-Bus (`systemd-logind`) and holds an `OwnedFd` file descriptor in memory until the timer expires or the lock is manually released.

On **Windows**, `kafhe` uses the native Win32 API `SetThreadExecutionState` to inhibit sleep and display power-off, manages autostart via the registry `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, and is controlled through a named pipe `\\.\pipe\kafhe`.

## Key Features

- **Native D-Bus Inhibition (Linux):** Blocks `idle:sleep` directly through `systemd-logind` via `zbus` with automatic RAII descriptor cleanup.
- **Native Win32 Inhibition (Windows):** Uses `SetThreadExecutionState` with `ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED`, restoring state when the lock is released.
- **System Tray Integration:** Implements StatusNotifierItem via `ksni` with an anti-aliased monochrome icon that adapts to dark and light desktop themes without shifting position on the panel.
- **Flexible Timers:** Supports indefinite locking and countdown timers up to 7 days (`10,080` minutes) with second-level precision.
- **Cross-Platform IPC:** Unix socket (`$XDG_RUNTIME_DIR/kafhe.sock`) on Linux and named pipe (`\\.\pipe\kafhe`) on Windows to control the daemon from any terminal.
- **Custom Duration Dialog:** Optional interactive input prompt on KDE Plasma via `kdialog` (Linux).
- **Native Self-Management:** `kafhe update` and `kafhe uninstall` update and uninstall the binary without remote scripts.

## Requirements

### Linux

- Linux distribution running `systemd-logind` and D-Bus.
- Desktop environment with StatusNotifierItem support (KDE Plasma, COSMIC, GNOME with AppIndicator extension, etc.).
- `kdialog` (optional, required only when selecting the custom duration dialog from the tray menu).
- Rust toolchain (`rustc` and `cargo`, edition 2024) when compiling from source.

### Windows

- Windows 10 or later.
- PowerShell for installation scripts (`scripts\windows.ps1`).
- Rust toolchain with target `x86_64-pc-windows-gnu` when compiling from source.

## Installation

### Quick Install (`curl` — Linux)

Install the latest release binary into `~/.local/bin/kafhe`:

```bash
curl -fsSL https://raw.githubusercontent.com/atonab/kafhe/main/install.sh | sh
```

Configure `~/.local/bin` in your `PATH` according to your shell:

**Bash** (`~/.bashrc` or `~/.profile`):

```bash
export PATH="$HOME/.local/bin:$PATH"
```

**Fish** (`~/.config/fish/config.fish`):

```fish
fish_add_path ~/.local/bin
```

**Zsh** (`~/.zshrc` or `~/.zprofile`):

```zsh
export PATH="$HOME/.local/bin:$PATH"
```

### Installation on Windows (PowerShell)

Run the PowerShell orchestrator:

```powershell
Set-ExecutionPolicy -ExecutionPolicy Bypass -Scope Process -Force
& ".\scripts\windows.ps1" install
```

This installs `kafhe.exe` in `%LOCALAPPDATA%\kafhe\kafhe.exe` and adds it to the user `PATH` if not present.

### Update (`kafhe update`)

Update an existing installation natively:

```bash
kafhe update
```

On Windows you can also use:

```powershell
& ".\scripts\windows.ps1" update
```

### Uninstall (`kafhe uninstall`)

Stop the running daemon, remove the binary, and delete the autostart entry if present:

```bash
kafhe uninstall
```

On Windows you can also use:

```powershell
& ".\scripts\windows.ps1" uninstall
```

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
git clone https://github.com/atonab/kafhe.git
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

Subsequent CLI invocations send commands to the active daemon over IPC (Unix socket on Linux, named pipe on Windows). If no instance is running when a timer or indefinite lock is requested, `kafhe` spawns automatically in the background.

```bash
# Block sleep for a specific duration (defaults to minutes if unit is omitted)
kafhe 30
kafhe 45 mins
kafhe 2 hours
kafhe 1 day
kafhe 1 week

# Block sleep indefinitely
kafhe indefinite | kafhe indefinido | kafhe on | kafhe activar

# Query current timer and lock state
kafhe status | kafhe estado

# Release the sleep lock while keeping the tray icon running
kafhe stop | kafhe detener | kafhe off | kafhe desactivar

# Release the sleep lock and terminate the daemon
kafhe quit | kafhe salir

# Check for updates and install the latest release
kafhe update | kafhe actualizar

# Stop the daemon, remove the binary, and delete the autostart entry
kafhe uninstall | kafhe desinstalar
```

Verify active system locks at any time via `systemd`:

```bash
systemd-inhibit --list
```

## Project Architecture

```text
src/
├── main.rs       # Minimal bootstrap, CLI/daemon dispatch, exit codes
├── core/         # Pure OS-agnostic domain
│   ├── error.rs  # Explicit domain errors
│   ├── timer.rs  # Countdown state machine, limits, formatting
│   ├── command.rs# Shared command enum (CLI, IPC, tray)
│   └── ports.rs  # Inhibitor, Autostart, IpcTransport, DaemonListener, IpcStream traits
├── platform/     # OS-specific code only
│   ├── mod.rs    # Re-exports adapters per OS
│   ├── linux/    # systemd-logind (zbus + OwnedFd), autostart .desktop, Unix socket
│   └── windows/  # SetThreadExecutionState, HKCU\...\Run registry, named pipe
├── cli/          # CLI parsing and dispatch
│   ├── mod.rs
│   └── self_manage.rs  # Native kafhe update / kafhe uninstall
├── tray/         # StatusNotifierItem tray (Linux)
│   ├── mod.rs    # KafheTray and ksni::Tray impl
│   ├── icon.rs   # ARGB32 rendering and light/dark theme detection
│   └── menu.rs   # Context menu built with i18n
└── i18n/         # Localization
    ├── mod.rs    # Locale detection (es default, en secondary)
    ├── es.rs     # Spanish strings
    └── en.rs     # English strings
```

```text
scripts/
├── install.sh           # Lightweight OS selector (Linux or PowerShell for Windows)
├── linux.sh             # Linux orchestrator (install/update/uninstall)
├── linux/
│   ├── install.sh       # Linux installer
│   ├── update.sh        # Linux updater
│   └── uninstall.sh     # Linux uninstaller
├── windows.ps1          # Windows orchestrator (PowerShell)
├── windows/
│   ├── install.ps1      # Windows installer
│   ├── update.ps1       # Windows updater
│   └── uninstall.ps1    # Windows uninstaller
└── locales/
    ├── es.sh            # Spanish messages (shell)
    ├── en.sh            # English messages (shell)
    ├── es.ps1           # Spanish messages (PowerShell)
    └── en.ps1           # English messages (PowerShell)
```

## Contributing

Contributions are welcome. Please review [CONTRIBUTING.en.md](CONTRIBUTING.en.md) (or [CONTRIBUTING.md](CONTRIBUTING.md) in Spanish) before opening a pull request.

## License

This project is licensed under the [MIT License](LICENSE).
