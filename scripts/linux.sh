#!/bin/sh
set -eu

# Orquestador de scripts de kafhe para Linux.
# Recibe una acción (install por defecto, update, uninstall) y delega
# al script correspondiente en scripts/linux/.
# Si se ejecuta de forma remota (curl | sh) y los sub-scripts o locales
# no están en disco, se descargan del repositorio antes de ejecutarse.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ACTION="${1:-install}"

# Detección mínima de locale: es por defecto, en si empieza con "en"
LOCALE_VAL="${LC_ALL:-${LC_MESSAGES:-${LANG:-es}}}"
case "${LOCALE_VAL}" in
    en*) LANG_CODE="en" ;;
    *)   LANG_CODE="es" ;;
esac
export LANG_CODE

# Mensaje de respaldo para el caso en que no haya descargador disponible
# antes de cargar el archivo de locale localizado.
MSG_ERR_NO_DOWNLOADER="Error: se requiere curl o wget."

REMOTE_BASE="https://raw.githubusercontent.com/atonab/kafhe/main"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT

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

# Asegurar que el archivo de locale exista (descargar si es necesario)
LOCALE_SRC="${SCRIPT_DIR}/locales/${LANG_CODE}.sh"
if [ ! -f "${LOCALE_SRC}" ]; then
    mkdir -p "${TMP_DIR}/locales"
    fetch_remote "${REMOTE_BASE}/scripts/locales/${LANG_CODE}.sh" "${TMP_DIR}/locales/${LANG_CODE}.sh"
    LOCALE_SRC="${TMP_DIR}/locales/${LANG_CODE}.sh"
fi
# set +u: los mensajes de locale pueden referenciar variables definidas en cada sub-script
set +u
. "${LOCALE_SRC}"
set -u
export LOCALE_SRC

case "${ACTION}" in
    install|update|uninstall)
        ACTION_SRC="${SCRIPT_DIR}/linux/${ACTION}.sh"
        if [ ! -f "${ACTION_SRC}" ]; then
            mkdir -p "${TMP_DIR}/linux"
            fetch_remote "${REMOTE_BASE}/scripts/linux/${ACTION}.sh" "${TMP_DIR}/linux/${ACTION}.sh"
            chmod +x "${TMP_DIR}/linux/${ACTION}.sh"
            ACTION_SRC="${TMP_DIR}/linux/${ACTION}.sh"
        fi
        exec sh "${ACTION_SRC}" "$@"
        ;;
    *)
        echo "${MSG_ACTION_UNKNOWN}" >&2
        exit 1
        ;;
esac
