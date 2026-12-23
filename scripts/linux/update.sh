#!/bin/sh
set -eu

# Actualizador de kafhe para Linux.
# Consulta el último release de GitHub, descarga, verifica SHA256SUMS si existe
# y reemplaza el binario atómicamente.

REPO="atonab/kafhe"
ASSET="kafhe-linux-x86_64"
INSTALL_DIR="${HOME}/.local/bin"
TARGET="${INSTALL_DIR}/kafhe"
API_URL="https://api.github.com/repos/${REPO}/releases/latest"
TMP_DIR="$(mktemp -d)"

trap 'rm -rf "${TMP_DIR}"' EXIT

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

if [ ! -x "${TARGET}" ]; then
    echo "${MSG_ERR_UPDATE}: kafhe no está instalado en ${TARGET}" >&2
    exit 1
fi

# Obtener la última versión del release
download "${API_URL}" "${TMP_DIR}/release.json"

if command -v python3 >/dev/null 2>&1; then
    LATEST=$(python3 -c "import json,sys; print(json.load(open('${TMP_DIR}/release.json'))['tag_name'].lstrip('v'))" 2>/dev/null || true)
elif command -v grep >/dev/null 2>&1; then
    LATEST=$(grep -o '"tag_name": *"[^"]*"' "${TMP_DIR}/release.json" | head -1 | sed 's/.*"tag_name": *"//;s/"//;s/^v//' || true)
else
    LATEST=""
fi

CURRENT=$(kafhe --version 2>/dev/null | sed 's/.* //' || true)

if [ -n "${LATEST}" ] && [ "${LATEST}" = "${CURRENT}" ]; then
    echo "${MSG_UPTODATE}"
    exit 0
fi

# Obtener URL de descarga del asset
if command -v python3 >/dev/null 2>&1; then
    ASSET_URL=$(python3 -c "
import json
data = json.load(open('${TMP_DIR}/release.json'))
for a in data.get('assets', []):
    if a.get('name') == '${ASSET}':
        print(a.get('browser_download_url', ''))
        break
" 2>/dev/null || true)
else
    ASSET_URL=$(grep -o '"browser_download_url": *"[^"]*"' "${TMP_DIR}/release.json" | grep "${ASSET}" | head -1 | sed 's/.*"browser_download_url": *"//;s/"//' || true)
fi

if [ -z "${ASSET_URL}" ]; then
    echo "${MSG_ERR_UPDATE}: asset ${ASSET} no encontrado" >&2
    exit 1
fi

echo "${MSG_DOWNLOADING}"
download "${ASSET_URL}" "${TMP_DIR}/${ASSET}"

# Verificar SHA256SUMS si existe
SUMS_URL=$(grep -o '"browser_download_url": *"[^"]*"' "${TMP_DIR}/release.json" | grep "SHA256SUMS" | head -1 | sed 's/.*"browser_download_url": *"//;s/"//' || true)
if [ -n "${SUMS_URL}" ]; then
    download "${SUMS_URL}" "${TMP_DIR}/SHA256SUMS" 2>/dev/null || true
    if [ -f "${TMP_DIR}/SHA256SUMS" ]; then
        echo "${MSG_VERIFYING}"
        if ! (cd "${TMP_DIR}" && grep " ${ASSET}\$" SHA256SUMS | sha256sum -c - >/dev/null 2>&1); then
            echo "${MSG_ERR_CHECKSUM}" >&2
            exit 1
        fi
    else
        echo "${MSG_WARN_NO_CHECKSUM}"
    fi
fi

# Reemplazo atómico
mv "${TMP_DIR}/${ASSET}" "${TARGET}"
chmod 755 "${TARGET}"
echo "${MSG_UPDATED}"
