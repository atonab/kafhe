# Instalador de kafhe para Windows (PowerShell).
# Descarga en carpeta temporal, verifica SHA256 si existe e instala en %LOCALAPPDATA%\kafhe\kafhe.exe.

$ErrorActionPreference = "Stop"
$PSScriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Definition
. (Join-Path $PSScriptRoot "..\locales\$env:LANG_CODE.ps1")

$REPO = "atonab/kafhe"
$ASSET = "kafhe-windows-x86_64.exe"
$INSTALL_DIR = Join-Path $env:LOCALAPPDATA "kafhe"
$TARGET = Join-Path $INSTALL_DIR "kafhe.exe"
$BASE_URL = "https://github.com/${REPO}/releases/latest/download"
$TMP_DIR = [System.IO.Path]::GetTempPath()
$TMP_DIR = Join-Path $TMP_DIR ([System.IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $TMP_DIR -Force | Out-Null

try {
    if (Test-Path $TARGET) {
        Write-Host ($MSG_ALREADY_INSTALLED -f $TARGET)
        exit 0
    }

    Write-Host ($MSG_DOWNLOADING -f $REPO, $ASSET)
    Invoke-WebRequest -Uri "${BASE_URL}/${ASSET}" -OutFile (Join-Path $TMP_DIR $ASSET)

    if (Get-Command sha256sum -ErrorAction SilentlyContinue) {
        try {
            Invoke-WebRequest -Uri "${BASE_URL}/SHA256SUMS" -OutFile (Join-Path $TMP_DIR "SHA256SUMS") -ErrorAction Stop
            Write-Host $MSG_VERIFYING
            $expected = Get-Content (Join-Path $TMP_DIR "SHA256SUMS") | Where-Object { $_ -match $ASSET } | Select-Object -First 1
            if ($expected) {
                $expectedHash = $expected.Split(' ')[0]
                $actualHash = (Get-FileHash (Join-Path $TMP_DIR $ASSET) -Algorithm SHA256).Hash
                if ($actualHash -ne $expectedHash) {
                    Write-Error $MSG_ERR_CHECKSUM
                    exit 1
                }
            }
        } catch {
            Write-Warning $MSG_WARN_NO_CHECKSUM
        }
    }

    New-Item -ItemType Directory -Path $INSTALL_DIR -Force | Out-Null
    Move-Item -Path (Join-Path $TMP_DIR $ASSET) -Destination $TARGET -Force
    Write-Host ($MSG_INSTALLED -f $TARGET)

    $userPaths = [Environment]::GetEnvironmentVariable("PATH", "User") -split ';'
    if ($userPaths -notcontains $INSTALL_DIR) {
        Write-Host ($MSG_PATH_HINT -f $INSTALL_DIR)
    }
} finally {
    Remove-Item -Path $TMP_DIR -Recurse -Force -ErrorAction SilentlyContinue
}
