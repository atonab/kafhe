#!/bin/sh
set -eu

# Orquestador de scripts de kafhe para Linux.
# Recibe una acción (install por defecto, update, uninstall) y delega
# al script correspondiente en scripts/linux/.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ACTION="${1:-install}"

# Detección mínima de locale: es por defecto, en si empieza con "en"
LOCALE_VAL="${LC_ALL:-${LC_MESSAGES:-${LANG:-es}}}"
case "${LOCALE_VAL}" in
    en*) LANG_CODE="en" ;;
    *)   LANG_CODE="es" ;;
esac
export LANG_CODE

case "${ACTION}" in
    install)
        exec "${SCRIPT_DIR}/linux/install.sh"
        ;;
    update)
        exec "${SCRIPT_DIR}/linux/update.sh"
        ;;
    uninstall)
        exec "${SCRIPT_DIR}/linux/uninstall.sh"
        ;;
    *)
        . "${SCRIPT_DIR}/locales/${LANG_CODE}.sh"
        echo "${MSG_ACTION_UNKNOWN}" >&2
        exit 1
        ;;
esac
