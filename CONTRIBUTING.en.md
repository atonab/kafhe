# Contributing to kafhe

> Documentation: [English](README.en.md) · [Español](README.md) · [Contributing](CONTRIBUTING.en.md) · [Guía de Contribución](CONTRIBUTING.md)

Contributions, bug reports, and architectural improvements are welcome. Please review the guidelines below before submitting changes.

## Development Setup

1. Ensure you have a working Rust toolchain (`rustc` and `cargo`, edition 2024) installed on a Linux environment running `systemd` and D-Bus.
2. Fork the repository and create a feature or fix branch from `main`:

   ```bash
   git checkout -b fix/short-description
   ```

## Code Standards

- **Formatting:** All Rust code must be formatted using `cargo fmt --all`.
- **Linting:** Resolve all compiler warnings and ensure `cargo clippy --all-targets -- -D warnings` passes without errors.
- **Dependencies:** Keep external crates to a minimum. Avoid introducing heavy GUI toolkits or unnecessary runtime overhead.
- **Modularity:** Maintain strict separation between timer state (`src/core/timer.rs`), D-Bus system calls (`src/platform/linux/inhibitor.rs`), IPC orchestration (`src/main.rs`), tray presentation (`src/tray/`), and Windows-specific adapters (`src/platform/windows/`).
- **Zero hardcoded text:** Prohibited to write user-visible text outside `src/i18n/` (for Rust) and `scripts/locales/` (for scripts). Spanish (`es`) is the official and default language; English (`en`) is secondary.

## Verification

Before submitting a pull request, verify:

1. Unit tests and compilation:

   ```bash
   cargo test --locked
   cargo build --release --locked
   ```

2. D-Bus inhibition lifecycle:

   ```bash
   systemd-inhibit --list
   ```

3. Unix socket CLI commands (`kafhe 5 mins`, `kafhe status`, `kafhe stop`, `kafhe quit`).

4. Shell script and PowerShell syntax:

   ```bash
   sh -n scripts/linux.sh scripts/linux/*.sh scripts/locales/*.sh
   pwsh -NoProfile -File scripts/windows.ps1 -Command "install"  # Windows (optional)
   ```

## Pull Requests

- Keep pull requests focused on a single issue or feature.
- Write clear, concise commit messages describing what changed and why.
- By submitting a contribution, you agree that your changes will be licensed under the [MIT License](LICENSE).
