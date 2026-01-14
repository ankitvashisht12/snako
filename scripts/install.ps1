# Snako installer for Windows PowerShell
# Usage: iwr https://raw.githubusercontent.com/ankitvashisht12/snako/main/scripts/install.ps1 | iex

$ErrorActionPreference = "Stop"

# Configuration
$Repo = "ankitvashisht12/snako"
$BinaryName = "snako.exe"
$InstallDir = "$env:LOCALAPPDATA\snako\bin"

# Colors
function Write-Info($msg) { Write-Host "[INFO] $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "[WARN] $msg" -ForegroundColor Yellow }
function Write-Err($msg) { Write-Host "[ERROR] $msg" -ForegroundColor Red }

# Print banner
function Show-Banner {
    Write-Host ""
    Write-Host "   ____  _   _    _    _  _____  " -ForegroundColor Green
    Write-Host "  / ___|| \ | |  / \  | |/ / _ \ " -ForegroundColor Green
    Write-Host "  \___ \|  \| | / _ \ | ' / | | |" -ForegroundColor Green
    Write-Host "   ___) | |\  |/ ___ \| . \ |_| |" -ForegroundColor Green
    Write-Host "  |____/|_| \_/_/   \_\_|\_\___/ " -ForegroundColor Green
    Write-Host ""
    Write-Host "  Terminal Snake Game Installer"
    Write-Host ""
}

# Get latest version from GitHub
function Get-LatestVersion {
    try {
        $Release = Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest"
        return $Release.tag_name
    }
    catch {
        Write-Err "Failed to fetch latest version. Please check your internet connection."
        exit 1
    }
}

# Main installation
function Install-Snako {
    Show-Banner

    Write-Info "Installing Snako..."

    # Detect architecture
    $Arch = if ([Environment]::Is64BitOperatingSystem) { "x86_64" } else { "x86" }
    if ($Arch -eq "x86") {
        Write-Err "32-bit Windows is not supported. Please use a 64-bit system."
        exit 1
    }

    Write-Info "Detected: Windows $Arch"

    # Get version
    $Version = Get-LatestVersion
    Write-Info "Version: $Version"

    # Construct download URL
    $AssetName = "snako-windows-x86_64.zip"
    $DownloadUrl = "https://github.com/$Repo/releases/download/$Version/$AssetName"

    Write-Info "Downloading from: $DownloadUrl"

    # Create temp directory
    $TempDir = Join-Path $env:TEMP "snako-install"
    if (Test-Path $TempDir) {
        Remove-Item -Recurse -Force $TempDir
    }
    New-Item -ItemType Directory -Path $TempDir | Out-Null

    $TempZip = Join-Path $TempDir "snako.zip"

    try {
        # Download
        Invoke-WebRequest -Uri $DownloadUrl -OutFile $TempZip -UseBasicParsing

        # Create install directory
        if (!(Test-Path $InstallDir)) {
            New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
        }

        # Extract
        Expand-Archive -Path $TempZip -DestinationPath $TempDir -Force

        # Find the binary (might be in a subdirectory)
        $Binary = Get-ChildItem -Path $TempDir -Filter $BinaryName -Recurse | Select-Object -First 1

        if ($null -eq $Binary) {
            Write-Err "Could not find $BinaryName in the downloaded archive."
            exit 1
        }

        # Copy to install directory
        Copy-Item -Path $Binary.FullName -Destination $InstallDir -Force

        Write-Info "Installed to: $InstallDir\$BinaryName"

        # Add to PATH if not present
        $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
        if ($UserPath -notlike "*$InstallDir*") {
            [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
            Write-Info "Added $InstallDir to your PATH"
            Write-Warn ""
            Write-Warn "Please restart your terminal for the PATH changes to take effect."
            Write-Warn ""
        }

        Write-Host ""
        Write-Info "Installation complete!"
        Write-Host ""
        Write-Host "  Run " -NoNewline
        Write-Host "snako" -ForegroundColor Cyan -NoNewline
        Write-Host " to start playing!"
        Write-Host ""
    }
    catch {
        Write-Err "Installation failed: $_"
        exit 1
    }
    finally {
        # Cleanup
        if (Test-Path $TempDir) {
            Remove-Item -Recurse -Force $TempDir -ErrorAction SilentlyContinue
        }
    }
}

# Run installation
Install-Snako
