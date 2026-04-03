#!/bin/bash
set -e

TMP_DIR=$(mktemp -d)
trap 'rm -rf "$TMP_DIR"' EXIT

echo "📧 Installing mail-cli..."
echo "========================"

# Install Rust if missing
if ! command -v rustc &> /dev/null; then
    echo "🦀 Rust not found. Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    export PATH="$HOME/.cargo/bin:$PATH"
    source "$HOME/.cargo/env"
fi

# Clone repo temporarily
echo "📥 Downloading source code..."
git clone --depth 1 --branch master https://github.com/hemanthsingh003/mail-cli.git "$TMP_DIR"
cd "$TMP_DIR"

# Build and install
echo "🔨 Compiling binary (this may take a minute)..."
cargo install --path . --quiet

echo "✅ Binary installed to ~/.cargo/bin/mail-cli"
echo ""
echo "🔐 Starting authentication..."
echo ""

# Run login with terminal input directly (not from pipe)
mail-cli login < /dev/tty

echo ""
echo "🎉 Installation complete!"
echo ""
echo "To verify installation run:    mail-cli --version"
echo "To send an email run:        mail-cli send --to email@example.com --subject \"Hello\" --body \"Message\""
echo "To test your setup run:      mail-cli test"
echo "To uninstall run:            curl -fsSL https://raw.githubusercontent.com/hemanthsingh003/mail-cli/master/uninstall.sh | bash"
