# Orquestador de scripts de kafhe para Windows (PowerShell).
# Recibe una acción (install por defecto, update, uninstall) y delega
# al script correspondiente en scripts/windows/.

$ErrorActionPreference = "Stop"
$SCRIPT_DIR = Split-Path -Parent $MyInvocation.MyCommand.Definition
$ACTION = if ($args.Count -gt 0) { $args[0] } else { "install" }

# Detección mínima de locale: es por defecto, en si empieza con "en"
$LOCALE_VAL = $env:LC_ALL -or $env:LC_MESSAGES -or $env:LANG -or "es"
if ($LOCALE_VAL -match "^en") {
    $env:LANG_CODE = "en"
} else {
    $env:LANG_CODE = "es"
}

switch ($ACTION) {
    "install" { & (Join-Path $SCRIPT_DIR "windows\install.ps1") }
    "update"  { & (Join-Path $SCRIPT_DIR "windows\update.ps1") }
    "uninstall" { & (Join-Path $SCRIPT_DIR "windows\uninstall.ps1") }
    default {
        . (Join-Path $SCRIPT_DIR "locales\$env:LANG_CODE.ps1")
        Write-Error ($MSG_ACTION_UNKNOWN -f $ACTION)
        exit 1
    }
}
