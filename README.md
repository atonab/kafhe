# kafhe

**Utilidad nativa multiplataforma para la bandeja del sistema e interfaz de línea de comandos para inhibir la suspensión y el reposo del sistema.**

[![Kafhe CI](https://github.com/atonab/kafhe/actions/workflows/ci.yml/badge.svg)](https://github.com/atonab/kafhe/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/atonab/kafhe?include_prereleases&label=release&color=6f42c1)](https://github.com/atonab/kafhe/releases)
[![License](https://img.shields.io/github/license/atonab/kafhe?color=4c1)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024_Edition-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)

[![Linux](https://img.shields.io/badge/Linux-systemd--logind_D--Bus-2b5b84?logo=linux&logoColor=white)](https://www.freedesktop.org/wiki/Software/systemd/inhibit/)
[![Windows](https://img.shields.io/badge/Windows-SetThreadExecutionState-0078d6?logo=windows&logoColor=white)](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setthreadexecutionstate)
[![Protocol](https://img.shields.io/badge/Tray-StatusNotifierItem-1d99f3?logo=kde&logoColor=white)](https://specifications.freedesktop.org/status-notifier-spec/latest/)
[![Display](https://img.shields.io/badge/Display-Wayland_%7C_X11-ffbc00?logo=wayland&logoColor=black)](https://wayland.freedesktop.org/)

> Documentación: [Español](README.md) · [English](README.en.md) · [Descargar](https://github.com/atonab/kafhe/releases/latest) · [Guía de Contribución](CONTRIBUTING.md) · [Contributing](CONTRIBUTING.en.md)

[![Download](https://img.shields.io/badge/Download-Latest_Release-2ea44f?logo=github&logoColor=white)](https://github.com/atonab/kafhe/releases/latest)

---

## Descripción General

`kafhe` es un demonio ligero y herramienta CLI escrita en Rust para entornos de escritorio Linux y Windows.

En **Linux**, `kafhe` se comunica directamente con `org.freedesktop.login1.Manager` a través de D-Bus (`systemd-logind`) y mantiene en memoria un descriptor de archivo `OwnedFd` hasta que finaliza el temporizador o se libera el bloqueo manualmente.

En **Windows**, `kafhe` utiliza la API nativa Win32 `SetThreadExecutionState` para inhibir la suspensión y el apagado de la pantalla, gestiona el inicio automático mediante el registro `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` y se controla a través de un canal con nombre (named pipe) `\\.\pipe\kafhe`.

## Características Principales

- **Inhibición Nativa por D-Bus (Linux):** Bloquea `idle:sleep` directamente a través de `systemd-logind` mediante `zbus` con liberación automática del descriptor por RAII.
- **Inhibición Nativa Win32 (Windows):** Usa `SetThreadExecutionState` con `ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED`, restaurando el estado al soltar el bloqueo.
- **Integración con Bandeja del Sistema:** Implementa StatusNotifierItem mediante `ksni` con renderizado monocromático suavizado que se adapta a temas oscuros y claros sin desplazarse en el panel.
- **Temporizadores Flexibles:** Soporta bloqueo indefinido y cuenta regresiva de hasta 7 días (`10,080` minutos) con precisión de segundos.
- **IPC Multiplataforma:** Socket Unix (`$XDG_RUNTIME_DIR/kafhe.sock`) en Linux y named pipe (`\\.\pipe\kafhe`) en Windows para controlar el daemon desde cualquier terminal.
- **Diálogo de Tiempo Personalizado:** Entrada interactiva opcional en KDE Plasma mediante `kdialog` (Linux).
- **Autogestión Nativa:** `kafhe update` y `kafhe uninstall` actualizan y desinstalan el binario sin scripts remotos.

## Requisitos

### Linux

- Distribución Linux con `systemd-logind` y D-Bus.
- Entorno de escritorio compatible con StatusNotifierItem (KDE Plasma, COSMIC, GNOME con extensión AppIndicator, etc.).
- `kdialog` (opcional, necesario únicamente al usar la opción de tiempo personalizado desde el menú de la bandeja).
- Toolchain de Rust (`rustc` y `cargo`, edición 2024) para compilar desde el código fuente.

### Windows

- Windows 10 o superior.
- PowerShell para los scripts de instalación (`scripts\windows.ps1`).
- Toolchain de Rust con target `x86_64-pc-windows-gnu` para compilar desde el código fuente.

## Instalación

### Instalación Rápida (`curl` — Linux)

Instala el binario más reciente en `~/.local/bin/kafhe`:

```bash
curl -fsSL https://raw.githubusercontent.com/atonab/kafhe/main/install.sh | sh
```

Configura `~/.local/bin` en tu `PATH` según tu shell:

**Bash** (`~/.bashrc` o `~/.profile`):

```bash
export PATH="$HOME/.local/bin:$PATH"
```

**Fish** (`~/.config/fish/config.fish`):

```fish
fish_add_path ~/.local/bin
```

**Zsh** (`~/.zshrc` o `~/.zprofile`):

```zsh
export PATH="$HOME/.local/bin:$PATH"
```

### Instalación en Windows (PowerShell)

Ejecuta el orquestador de PowerShell:

```powershell
Set-ExecutionPolicy -ExecutionPolicy Bypass -Scope Process -Force
& ".\scripts\windows.ps1" install
```

Esto instala `kafhe.exe` en `%LOCALAPPDATA%\kafhe\kafhe.exe` y lo añade al `PATH` de usuario si no está presente.

### Actualización (`kafhe update`)

Actualiza la instalación de forma nativa:

```bash
kafhe update
```

En Windows también puedes usar:

```powershell
& ".\scripts\windows.ps1" update
```

### Desinstalación (`kafhe uninstall`)

Cierra la instancia activa, elimina el binario y borra la entrada de inicio automático si existe:

```bash
kafhe uninstall
```

En Windows también puedes usar:

```powershell
& ".\scripts\windows.ps1" uninstall
```

### AppImage (Linux)

Descarga `kafhe-x86_64.AppImage` desde la página de [Releases](https://github.com/atonab/kafhe/releases/latest), dale permisos de ejecución y ábrelo directamente:

```bash
chmod +x kafhe-x86_64.AppImage
./kafhe-x86_64.AppImage
```

### Binario Precompilado

Descarga el binario correspondiente desde la página de [Releases](https://github.com/atonab/kafhe/releases/latest) y colócalo en tu `PATH`:

**Linux:**

```bash
chmod +x kafhe-linux-x86_64
install -Dm755 kafhe-linux-x86_64 ~/.local/bin/kafhe
```

**Windows:**

```powershell
# Coloca kafhe-windows-x86_64.exe en un directorio de tu PATH
```

### Compilar desde Código Fuente

```bash
git clone https://github.com/atonab/kafhe.git
cd kafhe
cargo build --release --locked
```

**Linux:**

```bash
install -Dm755 target/release/kafhe ~/.local/bin/kafhe
```

**Windows:**

```powershell
# Copia target/release/kafhe.exe a un directorio de tu PATH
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

Las ejecuciones posteriores envían instrucciones a la instancia activa mediante IPC (socket Unix en Linux, named pipe en Windows). Si no hay ninguna instancia abierta al solicitar un temporizador o bloqueo indefinido, `kafhe` se inicia automáticamente en segundo plano.

```bash
# Bloquear suspensión por un tiempo determinado (por defecto en minutos si se omite la unidad)
kafhe 30
kafhe 45 mins
kafhe 2 horas
kafhe 1 dia
kafhe 1 semana

# Bloquear suspensión de forma indefinida
kafhe indefinite | kafhe indefinido | kafhe on | kafhe activar

# Consultar el estado actual del temporizador y bloqueo
kafhe status | kafhe estado

# Liberar el bloqueo manteniendo activo el icono en la bandeja
kafhe stop | kafhe detener | kafhe off | kafhe desactivar

# Liberar el bloqueo y cerrar el demonio por completo
kafhe quit | kafhe salir

# Buscar actualizaciones e instalar el último release
kafhe update | kafhe actualizar

# Detener el demonio, eliminar el binario y borrar la entrada de inicio automático
kafhe uninstall | kafhe desinstalar
```

Puedes verificar los bloqueos activos del sistema en cualquier momento con:

```bash
systemd-inhibit --list
```

## Arquitectura del Proyecto

```text
src/
├── main.rs       # Bootstrap mínimo, despacho CLI/daemon, códigos de salida
├── core/         # Dominio puro agnóstico al SO
│   ├── error.rs  # Errores de dominio explícitos
│   ├── timer.rs  # Máquina de estados de cuenta regresiva, límites, formateo
│   ├── command.rs# Enum de comandos compartido (CLI, IPC, bandeja)
│   └── ports.rs  # Rasgos Inhibitor, Autostart, IpcTransport, DaemonListener, IpcStream
├── platform/     # Código específico del SO únicamente
│   ├── mod.rs    # Re-exporta adaptadores según el SO
│   ├── linux/    # systemd-logind (zbus + OwnedFd), autostart .desktop, socket Unix
│   └── windows/  # SetThreadExecutionState, registro HKCU\...\Run, named pipe
├── cli/          # Despacho y parseo de CLI
│   ├── mod.rs
│   └── self_manage.rs  # kafhe update / kafhe uninstall nativos
├── tray/         # Bandeja del sistema StatusNotifierItem (Linux)
│   ├── mod.rs    # KafheTray e implementación ksni::Tray
│   ├── icon.rs   # Renderizado ARGB32 y detección de tema claro/oscuro
│   └── menu.rs   # Menú contextual construido con i18n
└── i18n/         # Localización
    ├── mod.rs    # Detección de locale (es por defecto, en secundario)
    ├── es.rs     # Cadenas en español
    └── en.rs     # Cadenas en inglés
```

```text
scripts/
├── install.sh           # Selector ligero de SO (Linux o PowerShell para Windows)
├── linux.sh             # Orquestador Linux (install/update/uninstall)
├── linux/
│   ├── install.sh       # Instalador Linux
│   ├── update.sh        # Actualizador Linux
│   └── uninstall.sh     # Desinstalador Linux
├── windows.ps1          # Orquestador Windows (PowerShell)
├── windows/
│   ├── install.ps1      # Instalador Windows
│   ├── update.ps1       # Actualizador Windows
│   └── uninstall.ps1    # Desinstalador Windows
└── locales/
    ├── es.sh            # Mensajes en español (shell)
    ├── en.sh            # Mensajes en inglés (shell)
    ├── es.ps1           # Mensajes en español (PowerShell)
    └── en.ps1           # Mensajes en inglés (PowerShell)
```

## Contribución

Las contribuciones son bienvenidas. Revisa [CONTRIBUTING.md](CONTRIBUTING.md) (o [CONTRIBUTING.en.md](CONTRIBUTING.en.md) en inglés) antes de enviar un pull request.

## Licencia

Este proyecto está licenciado bajo la [Licencia MIT](LICENSE).
