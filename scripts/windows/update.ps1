# Actualizador de kafhe para Windows (PowerShell).
# Consulta el último release de GitHub, descarga, verifica SHA256SUMS si existe
# y reemplaza el binario atómicamente.

$ErrorActionPreference = "Stop"
$PSScriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Definition
. (Join-Path $PSScriptRoot "..\locales\$env:LANG_CODE.ps1")

$REPO = "atonab/kafhe"
$ASSET = "kafhe-windows-x86_64.exe"
$INSTALL_DIR = Join-Path $env:LOCALAPPDATA "kafhe"
$TARGET = Join-Path $INSTALL_DIR "kafhe.exe"
$API_URL = "https://api.github.com/repos/${REPO}/releases/latest"
$TMP_DIR = [System.IO.Path]::GetTempPath()
$TMP_DIR = Join-Path $TMP_DIR ([System.IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $TMP_DIR -Force | Out-Null

try {
    if (-not (Test-Path $TARGET)) {
        Write-Error ($MSG_ERR_UPDATE -f "kafhe no está instalado en ${TARGET}")
        exit 1
    }

    Invoke-WebRequest -Uri $API_URL -OutFile (Join-Path $TMP_DIR "release.json") -Headers @{ "User-Agent" = "kafhe" }

    $release = Get-Content (Join-Path $TMP_DIR "release.json") | ConvertFrom-Json
    $latest = $release.tag_name.TrimStart('v')

    $current = & $TARGET --version 2>$null | ForEach-Object { ($_ -split ' ')[-1] }

    if ($latest -eq $current) {
        Write-Host ($MSG_UPTODATE -f $current)
        exit 0
    }

    $asset = $release.assets | Where-Object { $_.name -eq $ASSET } | Select-Object -First 1
    if (-not $asset) {
        Write-Error ($MSG_ERR_UPDATE -f "Asset ${ASSET} no encontrado")
        exit 1
    }

    $assetUrl = $asset.browser_download_url
    Write-Host ($MSG_DOWNLOADING -f $REPO, $ASSET)
    Invoke-WebRequest -Uri $assetUrl -OutFile (Join-Path $TMP_DIR $ASSET) -Headers @{ "User-Agent" = "kafhe" }

    $sumsAsset = $release.assets | Where-Object { $_.name -eq "SHA256SUMS" } | Select-Object -First 1
    if ($sumsAsset) {
        try {
            Invoke-WebRequest -Uri $sumsAsset.browser_download_url -OutFile (Join-Path $TMP_DIR "SHA256SUMS") -Headers @{ "User-Agent" = "kafhe" } -ErrorAction Stop
            Write-Host $MSG_VERIFYING
            $expectedLine = Get-Content (Join-Path $TMP_DIR "SHA256SUMS") | Where-Object { $_ -match $ASSET } | Select-Object -First 1
            if ($expectedLine) {
                $expectedHash = $expectedLine.Split(' ')[0]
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

    Move-Item -Path (Join-Path $TMP_DIR $ASSET) -Destination $TARGET -Force
    Write-Host ($MSG_UPDATED -f $latest)
} finally {
    Remove-Item -Path $TMP_DIR -Recurse -Force -ErrorAction SilentlyContinue
}
