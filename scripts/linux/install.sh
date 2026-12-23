#!/bin/sh
set -eu

# Instalador de kafhe para Linux.
# Descarga en /tmp, verifica SHA256SUMS si existe e instala atómicamente en ~/.local/bin/kafhe.

REPO="atonab/kafhe"
ASSET="kafhe-linux-x86_64"
INSTALL_DIR="${HOME}/.local/bin"
TARGET="${INSTALL_DIR}/kafhe"
BASE_URL="https://github.com/${REPO}/releases/latest/download"
TMP_DIR="$(mktemp -d)"

trap 'rm -rf "${TMP_DIR}"' EXIT

# Obtener la versión actual si el binario ya existe (antes de cargar locale
# para que CURRENT_VERSION esté disponible al interpolar MSG_ALREADY_INSTALLED).
if [ -x "${TARGET}" ]; then
    CURRENT_VERSION="$("${TARGET}" --version 2>/dev/null || echo "")"
fi

# Cargar locale con set +u para evitar errores de variable no definida
# si los mensajes interpolan variables definidas más abajo.
LOCALE_FILE="${LOCALE_SRC:-$(dirname "$0")/../locales/${LANG_CODE:-es}.sh}"
if [ ! -f "${LOCALE_FILE}" ]; then
    LOCALE_FILE="$(dirname "$0")/locales/${LANG_CODE:-es}.sh"
fi
set +u
. "${LOCALE_FILE}"
set -u

download() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$2" "$1"
    else
        echo "${MSG_ERR_NO_DOWNLOADER}" >&2
        exit 1
    fi
}

if [ -x "${TARGET}" ]; then
    echo "${MSG_ALREADY_INSTALLED}"
    exit 0
fi

echo "${MSG_DOWNLOADING}"
download "${BASE_URL}/${ASSET}" "${TMP_DIR}/${ASSET}"

if command -v sha256sum >/dev/null 2>&1; then
    if download "${BASE_URL}/SHA256SUMS" "${TMP_DIR}/SHA256SUMS" 2>/dev/null; then
        echo "${MSG_VERIFYING}"
        if ! (cd "${TMP_DIR}" && grep " ${ASSET}\$" SHA256SUMS | sha256sum -c - >/dev/null 2>&1); then
            echo "${MSG_ERR_CHECKSUM}" >&2
            exit 1
        fi
    else
        echo "${MSG_WARN_NO_CHECKSUM}"
    fi
fi

mkdir -p "${INSTALL_DIR}"
install -m 755 "${TMP_DIR}/${ASSET}" "${TARGET}"
echo "${MSG_INSTALLED}"

case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *) echo "${MSG_PATH_HINT}" ;;
esac
