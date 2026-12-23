# Desinstalador de kafhe para Windows (PowerShell).
# Elimina el binario %LOCALAPPDATA%\kafhe\kafhe.exe y la entrada de autostart del registro.

$ErrorActionPreference = "Stop"
$PSScriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Definition
. (Join-Path $PSScriptRoot "..\locales\$env:LANG_CODE.ps1")

$INSTALL_DIR = Join-Path $env:LOCALAPPDATA "kafhe"
$TARGET = Join-Path $INSTALL_DIR "kafhe.exe"
$REG_KEY = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$REG_VALUE = "kafhe"

if (Test-Path $REG_KEY) {
    if (Get-ItemProperty -Path $REG_KEY -Name $REG_VALUE -ErrorAction SilentlyContinue) {
        Remove-ItemProperty -Path $REG_KEY -Name $REG_VALUE
        Write-Host $MSG_AUTOSTART_REMOVED
    }
}

if (Test-Path $TARGET) {
    Remove-Item -Path $TARGET -Force
    Write-Host $MSG_BINARY_REMOVED
}

Write-Host $MSG_UNINSTALLED
