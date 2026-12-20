# grf Windows installer — verified SHA-256 binary installation + 1-shot Agent MCP/Skill setup
# Usage:
#   $env:GRF_SETUP_ARGS="--setup"; irm https://raw.githubusercontent.com/qybaihe/grf/main/install.ps1 | iex
#   $env:GRF_VERSION="v0.1.0"; irm https://raw.githubusercontent.com/qybaihe/grf/main/install.ps1 | iex

param(
    [switch]$Help,
    [switch]$Setup,
    [switch]$All,
    [switch]$Skill,
    [switch]$Mcp,
    [switch]$Project,
    [switch]$DryRun,
    [switch]$Uninstall,
    [string]$Client,
    [string]$Version,
    [string]$FromLocal
)

$ErrorActionPreference = "Stop"

if ($Help) {
    Write-Host @"
grf Windows installer — verified SHA-256 binary installation + 1-shot Agent MCP/Skill setup

Usage:
  `$env:GRF_SETUP_ARGS="--setup"; irm https://raw.githubusercontent.com/qybaihe/grf/main/install.ps1 | iex
  .\install.ps1 [-Setup] [-Skill] [-Mcp] [-Client <name>] [-Version <tag>] [-FromLocal <path>] [-Project] [-DryRun] [-Uninstall] [-Help]

Environment variables:
  GRF_VERSION            Release tag to install (default: latest, e.g. v0.1.0)
  GRF_INSTALL_DIR        Destination directory (default: %LOCALAPPDATA%\grf\bin)
  GRF_DOWNLOAD_BASE_URL  Override release download base URL
  GRF_SETUP_ARGS         Optional setup flags (e.g. "--setup", "--skill", "--mcp --client claude")
"@
    exit 0
}

$Repo = "qybaihe/grf"
if (-not $Version) {
    $Version = if ($env:GRF_VERSION) { $env:GRF_VERSION } else { "latest" }
}
$InstallDir = if ($env:GRF_INSTALL_DIR) { $env:GRF_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "grf\bin" }

$Arch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
if ($Arch -ne "X64" -and $Arch -ne "Arm64") {
    throw "Unsupported Windows architecture: $Arch"
}
$Target = "x86_64-pc-windows-msvc"
$Archive = "grf-$Target.zip"

if ($env:GRF_DOWNLOAD_BASE_URL) {
    $BaseUrl = $env:GRF_DOWNLOAD_BASE_URL.TrimEnd("/")
} elseif ($Version -eq "latest") {
    $BaseUrl = "https://github.com/$Repo/releases/latest/download"
} else {
    $Tag = if ($Version.StartsWith("v")) { $Version } else { "v$Version" }
    $BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
}

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("grf-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$GrfExe = Join-Path $InstallDir "grf.exe"

try {
    if ($FromLocal) {
        if (-not (Test-Path $FromLocal)) {
            throw "Local binary not found: $FromLocal"
        }
        $Hash = (Get-FileHash -Path $FromLocal -Algorithm SHA256).Hash.ToLowerInvariant()
        Write-Host "Installing local binary $FromLocal (SHA-256: $Hash)..."
        Copy-Item $FromLocal $GrfExe -Force
    } else {
        $ArchivePath = Join-Path $TmpDir $Archive
        $SumsPath = Join-Path $TmpDir "SHA256SUMS.txt"

        Write-Host "Downloading $Archive ($Version)..."
        Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath -UseBasicParsing
        Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS.txt" -OutFile $SumsPath -UseBasicParsing

        $Expected = $null
        foreach ($line in Get-Content $SumsPath) {
            $parts = $line -split "\s+"
            if ($parts.Length -ge 2) {
                $name = $parts[1].TrimStart("*")
                if ($name -eq $Archive) {
                    $Expected = $parts[0].ToLowerInvariant()
                    break
                }
            }
        }

        if (-not $Expected) {
            throw "Failed to find SHA-256 checksum for $Archive in SHA256SUMS.txt"
        }

        $Actual = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($Actual -ne $Expected) {
            throw "SHA-256 verification failed for $Archive! expected=$Expected actual=$Actual"
        }

        Write-Host "Verified SHA-256: $Actual"
        $ExtractDir = Join-Path $TmpDir "extract"
        Expand-Archive -Path $ArchivePath -DestinationPath $ExtractDir -Force

        $BinSource = if (Test-Path (Join-Path $ExtractDir "grf.exe")) { $ExtractDir } else { Join-Path $ExtractDir "grf-$Target" }
        Copy-Item (Join-Path $BinSource "grf.exe") $GrfExe -Force
    }

    Write-Host "Installed grf to $GrfExe"
    & $GrfExe --version

    $SetupArgs = @()
    $RunSetup = $false
    $SkipDoctor = $false
    if ($Setup) { $RunSetup = $true }
    if ($All) { $RunSetup = $true; $SetupArgs += "--all" }
    if ($Skill) { $RunSetup = $true; $SetupArgs += "--skill" }
    if ($Mcp) { $RunSetup = $true; $SetupArgs += "--mcp" }
    if ($Project) { $RunSetup = $true; $SetupArgs += "--project" }
    if ($DryRun) { $RunSetup = $true; $SkipDoctor = $true; $SetupArgs += "--dry-run" }
    if ($Uninstall) { $RunSetup = $true; $SkipDoctor = $true; $SetupArgs += "--uninstall" }
    if ($Client) { $RunSetup = $true; $SetupArgs += @("--client", $Client) }

    if ($env:GRF_SETUP_ARGS) {
        $RunSetup = $true
        foreach ($tok in ($env:GRF_SETUP_ARGS -split "\s+")) {
            if ($tok -and $tok -ne "--setup") {
                if ($tok -eq "--dry-run" -or $tok -eq "--uninstall") { $SkipDoctor = $true }
                $SetupArgs += $tok
            }
        }
    }

    if ($RunSetup) {
        Write-Host ""
        & $GrfExe setup @SetupArgs
        if (-not $SkipDoctor) {
            Write-Host ""
            & $GrfExe doctor --verify-handshake
        }
    }

    $PathParts = ($env:PATH -split ";") | ForEach-Object { $_.TrimEnd("\") }
    if ($PathParts -notcontains $InstallDir.TrimEnd("\")) {
        Write-Host ""
        Write-Host "Add $InstallDir to your PATH to run 'grf' directly:"
        Write-Host "  setx PATH `"$InstallDir;%PATH%`""
    }
} finally {
    Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue
}
