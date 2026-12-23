#!/bin/sh
set -eu

# Selector ligero de instalación de kafhe.
# Detecta el sistema operativo y delega al script correspondiente.
# Si se ejecuta por pipe (curl | sh) y scripts/linux.sh no existe en disco,
# lo descarga del repositorio remoto antes de delegar.

OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
SCRIPT_DIR="$(dirname "$0")"
LINUX_SH="${SCRIPT_DIR}/scripts/linux.sh"
REMOTE_BASE="https://raw.githubusercontent.com/atonab/kafhe/main"

# Mensaje de respaldo mínimo si no hay descargador disponible.
MSG_ERR_NO_DOWNLOADER="Error: se requiere curl o wget."

fetch_remote() {
    # $1 = ruta remota, $2 = destino local
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$2" "$1"
    else
        echo "${MSG_ERR_NO_DOWNLOADER}" >&2
        exit 1
    fi
}

case "${OS}" in
    linux*)
        if [ ! -f "${LINUX_SH}" ]; then
            TMP_DIR="$(mktemp -d)"
            trap 'rm -rf "${TMP_DIR}"' EXIT
            fetch_remote "${REMOTE_BASE}/scripts/linux.sh" "${TMP_DIR}/linux.sh"
            exec sh "${TMP_DIR}/linux.sh" "$@"
        fi
        exec sh "${LINUX_SH}" "$@"
        ;;
    msys*|mingw*|cygwin*|windows*)
        exec powershell -NoProfile -ExecutionPolicy Bypass -File "${SCRIPT_DIR}/scripts/windows.ps1" "$@"
        ;;
    *)
        . "${SCRIPT_DIR}/scripts/locales/es.sh"
        echo "${MSG_ERR_UNSUPPORTED_OS}" >&2
        exit 1
        ;;
esac
