#!/bin/bash

echo "🗑️  Uninstalling mail-cli..."
echo "============================"

# Uninstall binary
if command -v cargo &> /dev/null; then
    echo "🔨 Removing binary..."
    cargo uninstall mail-cli
else
    echo "⚠️  cargo not found, removing binary manually"
    rm -f "$HOME/.cargo/bin/mail-cli"
fi

# Remove configuration directory
echo "🗑️  Removing configuration..."
rm -rf "$HOME/.config/mail-cli"

# Remove from keychain
echo "🔐 Removing stored credentials..."
if command -v security &> /dev/null; then
    # macOS
    security delete-generic-password -s mail-cli -a default 2>/dev/null || true
elif command -v secret-tool &> /dev/null; then
    # Linux
    secret-tool clear service mail-cli username default 2>/dev/null || true
fi

echo ""
echo "✅ Uninstall complete!"
echo ""
echo "mail-cli has been removed from your system."
