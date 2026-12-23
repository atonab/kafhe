#!/bin/sh
set -eu

# Desinstalador de kafhe para Linux.
# Elimina el binario ~/.local/bin/kafhe y la entrada de autostart si existe.

INSTALL_DIR="${HOME}/.local/bin"
TARGET="${INSTALL_DIR}/kafhe"
AUTOSTART_DIR="${XDG_CONFIG_HOME:-${HOME}/.config}/autostart"
DESKTOP_FILE="${AUTOSTART_DIR}/kafhe.desktop"

# Cargar locale con set +u para evitar errores de variable no definida
# si los mensajes interpolan variables definidas más arriba.
LOCALE_FILE="${LOCALE_SRC:-$(dirname "$0")/../locales/${LANG_CODE:-es}.sh}"
if [ ! -f "${LOCALE_FILE}" ]; then
    LOCALE_FILE="$(dirname "$0")/locales/${LANG_CODE:-es}.sh"
fi
set +u
. "${LOCALE_FILE}"
set -u

if [ -f "${DESKTOP_FILE}" ]; then
    rm -f "${DESKTOP_FILE}"
    echo "${MSG_AUTOSTART_REMOVED}"
fi

if [ -x "${TARGET}" ]; then
    rm -f "${TARGET}"
    echo "${MSG_BINARY_REMOVED}"
fi

echo "${MSG_UNINSTALLED}"
