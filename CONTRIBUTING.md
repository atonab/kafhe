# Guía de Contribución para kafhe

> Documentación: [English](CONTRIBUTING.en.md) · [Español](CONTRIBUTING.md) · [README](README.md) · [README en inglés](README.en.md)

Las contribuciones, reportes de errores y mejoras de arquitectura son bienvenidas. Revisa los siguientes lineamientos antes de enviar cambios.

## Entorno de Desarrollo

1. Asegúrate de contar con el toolchain de Rust (`rustc` y `cargo`, edición 2024) instalado en un entorno Linux con `systemd` y D-Bus.
2. Haz un fork del repositorio y crea una rama desde `main` para tu cambio o corrección:

   ```bash
   git checkout -b fix/descripcion-corta
   ```

## Estándares de Código

- **Formato:** Todo el código en Rust debe estar formateado mediante `cargo fmt --all`.
- **Análisis Estático:** Resuelve todas las advertencias del compilador y verifica que `cargo clippy --all-targets -- -D warnings` ejecute sin errores.
- **Dependencias:** Mantén las dependencias externas al mínimo. Evita introducir toolkits gráficos pesados o sobrecarga innecesaria en tiempo de ejecución.
- **Modularidad:** Mantén la separación estricta entre el estado del temporizador (`src/core/timer.rs`), las llamadas D-Bus del sistema (`src/platform/linux/inhibitor.rs`), la orquestación IPC (`src/main.rs`), la presentación en bandeja (`src/tray/`) y los adaptadores específicos de Windows (`src/platform/windows/`).
- **Cero texto hardcodeado:** Prohibido escribir texto visible al usuario fuera de `src/i18n/` (para Rust) y `scripts/locales/` (para scripts). Español (`es`) es el idioma oficial y por defecto; inglés (`en`) es secundario.

## Verificación

Antes de abrir un pull request, comprueba:

1. Pruebas unitarias y compilación:

   ```bash
   cargo test --locked
   cargo build --release --locked
   ```

2. Ciclo de vida de inhibición en D-Bus:

   ```bash
   systemd-inhibit --list
   ```

3. Comunicación CLI por socket Unix (`kafhe 5 mins`, `kafhe status`, `kafhe stop`, `kafhe quit`).

4. Sintaxis de scripts de shell y PowerShell:

   ```bash
   sh -n scripts/linux.sh scripts/linux/*.sh scripts/locales/*.sh
   pwsh -NoProfile -File scripts/windows.ps1 -Command "install"  # Windows (opcional)
   ```

## Pull Requests

- Mantén cada pull request enfocado en un único problema o funcionalidad.
- Redacta mensajes de commit claros y concisos describiendo qué cambió y por qué.
- Al enviar una contribución, aceptas que tus cambios queden licenciados bajo la [Licencia MIT](LICENSE).
