$ErrorActionPreference = "Stop"

Write-Host "🗑️  Uninstalling mail-cli..."
Write-Host "============================"

# Uninstall binary
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host "🔨 Removing binary..."
    cargo uninstall mail-cli
}
else {
    Write-Host "⚠️  cargo not found, removing binary manually"
    Remove-Item "$env:USERPROFILE\.cargo\bin\mail-cli.exe" -ErrorAction SilentlyContinue
}

# Remove configuration directory
Write-Host "🗑️  Removing configuration..."
Remove-Item -Recurse -Force "$env:APPDATA\mail-cli" -ErrorAction SilentlyContinue

# Remove from Credential Manager
Write-Host "🔐 Removing stored credentials..."
cmdkey /delete:"LegacyGeneric:target=mail-cli" 2>&1 | Out-Null
cmdkey /delete:mail-cli 2>&1 | Out-Null

Write-Host ""
Write-Host "✅ Uninstall complete!"
Write-Host ""
Write-Host "mail-cli has been removed from your system."
