#!/usr/bin/env bash
# Snako installer for Unix (Linux/macOS)
# Usage: curl -sSL https://raw.githubusercontent.com/ankitvashisht12/snako/main/scripts/install.sh | bash

set -euo pipefail

# Configuration
REPO="ankitvashisht12/snako"
BINARY_NAME="snako"
INSTALL_DIR="${SNAKO_INSTALL_DIR:-$HOME/.local/bin}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

info() { echo -e "${GREEN}[INFO]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

# Print banner
banner() {
    echo -e "${GREEN}"
    echo "   ____  _   _    _    _  _____  "
    echo "  / ___|| \\ | |  / \\  | |/ / _ \\ "
    echo "  \\___ \\|  \\| | / _ \\ | ' / | | |"
    echo "   ___) | |\\  |/ ___ \\| . \\ |_| |"
    echo "  |____/|_| \\_/_/   \\_\\_|\\_\\___/ "
    echo -e "${NC}"
    echo "  Terminal Snake Game Installer"
    echo ""
}

# Detect OS
detect_os() {
    case "$(uname -s)" in
        Linux*)  echo "linux" ;;
        Darwin*) echo "macos" ;;
        *)       error "Unsupported OS: $(uname -s). This installer supports Linux and macOS." ;;
    esac
}

# Detect architecture
detect_arch() {
    case "$(uname -m)" in
        x86_64|amd64)  echo "x86_64" ;;
        aarch64|arm64) echo "aarch64" ;;
        *)             error "Unsupported architecture: $(uname -m). This installer supports x86_64 and aarch64." ;;
    esac
}

# Get the latest release version from GitHub
get_latest_version() {
    local version
    version=$(curl -sS "https://api.github.com/repos/${REPO}/releases/latest" 2>/dev/null | \
        grep '"tag_name":' | \
        sed -E 's/.*"([^"]+)".*/\1/')

    if [ -z "$version" ]; then
        error "Failed to fetch latest version. Please check your internet connection."
    fi

    echo "$version"
}

# Check for required commands
check_requirements() {
    if ! command -v curl &> /dev/null; then
        error "curl is required but not installed. Please install curl first."
    fi

    if ! command -v tar &> /dev/null; then
        error "tar is required but not installed. Please install tar first."
    fi
}

# Main installation function
main() {
    banner

    check_requirements

    info "Installing Snako..."

    OS=$(detect_os)
    ARCH=$(detect_arch)
    VERSION=${SNAKO_VERSION:-$(get_latest_version)}

    info "Detected: OS=$OS, ARCH=$ARCH"
    info "Version: $VERSION"

    # Construct download URL based on OS
    local asset_name
    if [ "$OS" = "macos" ]; then
        asset_name="snako-macos-${ARCH}.tar.gz"
    else
        asset_name="snako-linux-${ARCH}.tar.gz"
    fi

    DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${VERSION}/${asset_name}"

    info "Downloading from: $DOWNLOAD_URL"

    # Create temp directory
    TMP_DIR=$(mktemp -d)
    trap "rm -rf $TMP_DIR" EXIT

    # Download
    if ! curl -sL "$DOWNLOAD_URL" -o "$TMP_DIR/snako.tar.gz"; then
        error "Failed to download Snako. Please check the URL and try again."
    fi

    # Extract
    if ! tar xzf "$TMP_DIR/snako.tar.gz" -C "$TMP_DIR"; then
        error "Failed to extract archive."
    fi

    # Create install directory if it doesn't exist
    mkdir -p "$INSTALL_DIR"

    # Install binary
    mv "$TMP_DIR/$BINARY_NAME" "$INSTALL_DIR/"
    chmod +x "$INSTALL_DIR/$BINARY_NAME"

    info "Installed to: $INSTALL_DIR/$BINARY_NAME"

    # Check if install dir is in PATH
    if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
        warn ""
        warn "$INSTALL_DIR is not in your PATH"
        warn ""
        warn "Add it to your shell configuration:"
        warn ""

        # Detect shell and suggest appropriate config file
        local shell_name
        shell_name=$(basename "$SHELL")

        case "$shell_name" in
            bash)
                warn "  echo 'export PATH=\"\$PATH:$INSTALL_DIR\"' >> ~/.bashrc"
                warn "  source ~/.bashrc"
                ;;
            zsh)
                warn "  echo 'export PATH=\"\$PATH:$INSTALL_DIR\"' >> ~/.zshrc"
                warn "  source ~/.zshrc"
                ;;
            fish)
                warn "  fish_add_path $INSTALL_DIR"
                ;;
            *)
                warn "  export PATH=\"\$PATH:$INSTALL_DIR\""
                ;;
        esac
        warn ""
    fi

    echo ""
    info "Installation complete!"
    echo ""
    echo -e "  Run ${BLUE}snako${NC} to start playing!"
    echo ""
}

main "$@"
