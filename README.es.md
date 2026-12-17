# kafhe

**Utilidad nativa para la bandeja del sistema e interfaz de línea de comandos en Linux para inhibir la suspensión y el reposo mediante D-Bus (`systemd-logind`).**

[![Kafhe CI](https://github.com/atonab/kafhe/actions/workflows/ci.yml/badge.svg)](https://github.com/atonab/kafhe/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/atonab/kafhe?include_prereleases&label=release&color=6f42c1)](https://github.com/atonab/kafhe/releases)
[![License](https://img.shields.io/github/license/atonab/kafhe?color=4c1)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024_Edition-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)

[![D-Bus](https://img.shields.io/badge/D--Bus-systemd--logind-2b5b84?logo=linux&logoColor=white)](https://www.freedesktop.org/wiki/Software/systemd/inhibit/)
[![Protocol](https://img.shields.io/badge/Tray-StatusNotifierItem-1d99f3?logo=kde&logoColor=white)](https://specifications.freedesktop.org/status-notifier-spec/latest/)
[![Display](https://img.shields.io/badge/Display-Wayland_%7C_X11-ffbc00?logo=wayland&logoColor=black)](https://wayland.freedesktop.org/)

> Documentación: [English](README.md) · [Español](README.es.md) · [Descargar](https://github.com/atonab/kafhe/releases/latest) · [Contributing](CONTRIBUTING.md) · [Guía de Contribución](CONTRIBUTING.es.md)

[![Download](https://img.shields.io/badge/Download-Latest_Release-2ea44f?logo=github&logoColor=white)](https://github.com/atonab/kafhe/releases/latest)

---

## Descripción General

`kafhe` es un demonio ligero y herramienta CLI escrita en Rust para entornos de escritorio Linux compatibles con la especificación StatusNotifierItem (como KDE Plasma en Wayland o X11).

En lugar de ejecutar comandos externos en segundo plano, `kafhe` se comunica directamente con `org.freedesktop.login1.Manager` a través de D-Bus y mantiene en memoria un descriptor de archivo `OwnedFd` hasta que finaliza el temporizador o se libera el bloqueo manualmente.

## Características Principales

- **Inhibición Nativa por D-Bus:** Bloquea `idle:sleep` directamente a través de `systemd-logind` mediante `zbus` con liberación automática del descriptor por RAII.
- **Integración con Bandeja del Sistema:** Implementa StatusNotifierItem mediante `ksni` con renderizado monocromático suavizado que se adapta a temas oscuros y claros sin desplazarse en el panel.
- **Temporizadores Flexibles:** Soporta bloqueo indefinido y cuenta regresiva de hasta 7 días (`10,080` minutos) con precisión de segundos.
- **IPC por Socket Unix:** Permite controlar una instancia activa desde cualquier terminal o atajo de teclado mediante `$XDG_RUNTIME_DIR/kafhe.sock`.
- **Diálogo de Tiempo Personalizado:** Entrada interactiva opcional en KDE Plasma mediante `kdialog`.

## Requisitos

- Distribución Linux con `systemd-logind` y D-Bus.
- Entorno de escritorio compatible con StatusNotifierItem (KDE Plasma, COSMIC, GNOME con extensión AppIndicator, etc.).
- `kdialog` (opcional, necesario únicamente al usar la opción de tiempo personalizado desde el menú de la bandeja).
- Toolchain de Rust (`rustc` y `cargo`, edición 2024) para compilar desde el código fuente.

## Instalación

### Instalación Rápida (`curl`)

Instala el binario más reciente en `~/.local/bin/kafhe`:

```bash
curl -fsSL [https://raw.githubusercontent.com/atonab/kafhe/main/install.sh](https://raw.githubusercontent.com/atonab/kafhe/main/install.sh) | sh
```

Asegúrate de que `~/.local/bin` esté incluido en el `PATH` de tu terminal.

### AppImage

Descarga `kafhe-x86_64.AppImage` desde la página de [Releases](https://github.com/atonab/kafhe/releases/latest), dale permisos de ejecución y ábrelo directamente:

```bash
chmod +x kafhe-x86_64.AppImage
./kafhe-x86_64.AppImage
```

### Binario Precompilado

Descarga `kafhe-linux-x86_64` desde la página de [Releases](https://github.com/atonab/kafhe/releases/latest) y colócalo en tu `PATH`:

```bash
chmod +x kafhe-linux-x86_64
install -Dm755 kafhe-linux-x86_64 ~/.local/bin/kafhe
```

### Compilar desde Código Fuente

```bash
git clone [https://github.com/atonab/kafhe.git](https://github.com/atonab/kafhe.git)
cd kafhe
cargo build --release --locked
install -Dm755 target/release/kafhe ~/.local/bin/kafhe
```

## Uso

### Demonio en Bandeja del Sistema

Ejecuta `kafhe` sin argumentos para iniciar el servicio en segundo plano y registrar el icono en la bandeja:

```bash
kafhe
```

- **Clic izquierdo** sobre el icono alterna el bloqueo indefinido entre activo e inactivo.
- **Clic derecho** despliega el menú contextual con el estado actual, intervalos predefinidos, tiempo personalizado y liberación del bloqueo.

### Interfaz de Línea de Comandos

Las ejecuciones posteriores envían instrucciones a la instancia activa mediante `$XDG_RUNTIME_DIR/kafhe.sock`. Si no hay ninguna instancia abierta al solicitar un temporizador o bloqueo indefinido, `kafhe` se inicia automáticamente en segundo plano.

```bash
# Bloquear suspensión por un tiempo determinado (por defecto en minutos si se omite la unidad)
kafhe 30
kafhe 45 mins
kafhe 2 horas
kafhe 1 dia
kafhe 1 semana

# Bloquear suspensión de forma indefinida
kafhe indefinido

# Consultar el estado actual del temporizador y bloqueo
kafhe status

# Liberar el bloqueo manteniendo activo el icono en la bandeja
kafhe stop

# Liberar el bloqueo y cerrar el demonio por completo
kafhe quit
```

Puedes verificar los bloqueos activos del sistema en cualquier momento con:

```bash
systemd-inhibit --list
```

## Arquitectura del Proyecto

```text
src/
├── main.rs       # Runtime asíncrono Tokio, servidor IPC por socket Unix y reloj de 1s
├── timer.rs      # Máquina de estados de cuenta regresiva, límites y formateo de tiempo
├── inhibitor.rs  # Proxy D-Bus hacia org.freedesktop.login1.Manager y ciclo de vida OwnedFd
└── tray.rs       # Implementación StatusNotifierItem y renderizado de icono ARGB32
```

## Contribución

Las contribuciones son bienvenidas. Revisa [CONTRIBUTING.es.md](CONTRIBUTING.es.md) (o [CONTRIBUTING.md](CONTRIBUTING.md) en inglés) antes de enviar un pull request.

## Licencia

Este proyecto está licenciado bajo la [Licencia MIT](LICENSE).
