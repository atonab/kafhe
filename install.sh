printf '%s\n' '#!/bin/sh
set -eu

REPO="atonab/kafhe"
ASSET="kafhe-linux-x86_64"
INSTALL_DIR="${HOME}/.local/bin"
URL="https://github.com/${REPO}/releases/latest/download/${ASSET}"

mkdir -p "${INSTALL_DIR}"

echo "Downloading ${ASSET} from ${REPO}..."
if command -v curl >/dev/null 2>&1; then
    curl -fsSL "${URL}" -o "${INSTALL_DIR}/kafhe"
elif command -v wget >/dev/null 2>&1; then
    wget -qO "${INSTALL_DIR}/kafhe" "${URL}"
else
    echo "Error: curl or wget is required." >&2
    exit 1
fi

chmod +x "${INSTALL_DIR}/kafhe"
echo "Installed kafhe to ${INSTALL_DIR}/kafhe"
echo "Make sure ${INSTALL_DIR} is in your PATH."' > install.sh
and chmod +x install.sh
