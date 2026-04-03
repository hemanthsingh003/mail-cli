$ErrorActionPreference = "Stop"
$tmpDir = Join-Path $env:TEMP "mail-cli-install"

try {
    Write-Host "📧 Installing mail-cli..."
    Write-Host "========================"

    # Install Rust if missing
    if (-not (Get-Command rustc -ErrorAction SilentlyContinue)) {
        Write-Host "🦀 Rust not found. Installing Rust..."
        Invoke-Expression (irm https://win.rustup.rs/x86_64) -ArgumentList "-y"
        $env:PATH += ";$env:USERPROFILE\.cargo\bin"
    }

    # Clone repo temporarily
    Write-Host "📥 Downloading source code..."
    git clone --depth 1 --branch master https://github.com/hemanthsingh003/mail-cli.git $tmpDir
    Set-Location $tmpDir

    # Build and install
    Write-Host "🔨 Compiling binary (this may take a minute)..."
    cargo install --path . --quiet

    Write-Host "✅ Binary installed to ~/.cargo/bin/mail-cli.exe"
    Write-Host ""
    Write-Host "🔐 Starting authentication..."
    Write-Host ""

    # Run login with console input
    $null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")
    mail-cli login

    Write-Host ""
    Write-Host "🎉 Installation complete!"
    Write-Host ""
    Write-Host "To verify installation run:    mail-cli --version"
    Write-Host "To send an email run:        mail-cli send --to email@example.com --subject `"Hello`" --body `"Message`""
    Write-Host "To test your setup run:      mail-cli test"
    Write-Host "To uninstall run:            irm https://raw.githubusercontent.com/hemanthsingh003/mail-cli/master/uninstall.ps1 | iex"
}
finally {
    Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
}
