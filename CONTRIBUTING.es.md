# Guía de Contribución para kafhe

> Documentación: [English](README.md) · [Español](README.es.md) · [Contributing](CONTRIBUTING.md) · [Guía de Contribución](CONTRIBUTING.es.md)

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
- **Modularidad:** Mantén la separación estricta entre el estado del temporizador (`src/timer.rs`), las llamadas D-Bus del sistema (`src/inhibitor.rs`), la orquestación IPC (`src/main.rs`) y la presentación en bandeja (`src/tray.rs`).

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

## Pull Requests

- Mantén cada pull request enfocado en un único problema o funcionalidad.
- Redacta mensajes de commit claros y concisos describiendo qué cambió y por qué.
- Al enviar una contribución, aceptas que tus cambios queden dedicados al dominio público bajo [The Unlicense](LICENSE).
