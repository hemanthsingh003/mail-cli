# mail-cli

A secure, cross-platform command line email client written in Rust.

## Features

- ✅ **One-liner installation** - Copy paste a single command
- ✅ **Secure credential storage** - Uses OS native keychain
- ✅ **App password authentication** - No OAuth required
- ✅ **Zero credentials in binary** - All auth happens locally post-install
- ✅ Cross-platform support (Linux, macOS, Windows)
- ✅ Send emails from command line
- ✅ File attachments (coming soon)

## Installation

### Unix / macOS / Linux

Copy and paste this into your terminal:

```bash
curl -fsSL https://raw.githubusercontent.com/hemanthsingh003/mail-cli/master/install.sh | bash
```

### Windows PowerShell (Run as Administrator)

```powershell
irm https://raw.githubusercontent.com/hemanthsingh003/mail-cli/master/install.ps1 | iex
```

## Uninstall

### One-liner uninstall commands (Recommended)

**Unix/macOS/Linux:**
```bash
curl -fsSL https://raw.githubusercontent.com/hemanthsingh003/mail-cli/master/uninstall.sh | bash
```

**Windows PowerShell:**
```powershell
irm https://raw.githubusercontent.com/hemanthsingh003/mail-cli/master/uninstall.ps1 | iex
```

### Manual uninstall

```bash
cargo uninstall mail-cli && rm -rf ~/.config/mail-cli
```

### Windows manual

```powershell
cargo uninstall mail-cli
Remove-Item -Recurse -Force $env:APPDATA\mail-cli -ErrorAction SilentlyContinue
```

## Usage

### Send an email

```bash
mail-cli send --to recipient@example.com --subject "Hello from CLI" --body "This is a test email"
```

### Send email from file

```bash
mail-cli send --to recipient@example.com --subject "Important" -f message.txt
```

### Send email from stdin

```bash
echo "Hello World" | mail-cli send --to recipient@example.com --subject "Test"
```

### Test configuration

```bash
mail-cli test
```

### Show configuration

```bash
mail-cli config
```

### Login / re-authenticate

```bash
mail-cli login
```

## How it works

1. The one-liner installs Rust if missing
2. Clones repo temporarily to temp directory
3. Compiles optimized release binary
4. Installs binary to your PATH
5. Runs interactive credential setup
6. Stores credentials securely in your OS keychain
7. Cleans up all temporary files

**Important:** No credentials are ever stored in the binary. The compiled executable is completely generic and identical for all users. All authentication happens on your local machine after installation.

## Security

- All credentials stored in OS native secure storage
  - macOS: Keychain
  - Linux: libsecret / GNOME Keyring
  - Windows: Credential Manager
- TLS 1.3 enforced for all connections
- Config file permissions set to 0600 (read/write only for owner)
- No plaintext logging of credentials or email content

## Supported Email Providers

| Provider | SMTP Server | Port |
|----------|-------------|------|
| Gmail | smtp.gmail.com | 587 |
| Outlook / Hotmail | smtp-mail.outlook.com | 587 |
| Office 365 | smtp.office365.com | 587 |
| Yahoo Mail | smtp.mail.yahoo.com | 587 |
| iCloud | smtp.mail.me.com | 587 |
| ProtonMail | smtp.protonmail.ch | 587 |
| SendGrid | smtp.sendgrid.net | 587 |

All providers require an **App Password** (enable 2FA first on your account).

## Build from source

```bash
git clone https://github.com/hemanthsingh003/mail-cli.git
cd mail-cli
cargo install --path .
mail-cli login
```

## License

MIT
