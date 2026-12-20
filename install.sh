#!/bin/sh
set -eu

REPO="qybaihe/grf"
INSTALL_DIR="${GRF_INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${GRF_VERSION:-latest}"
LOCAL_BIN=""

usage() {
  cat <<'EOF'
grf installer — verified SHA-256 binary installation + 1-shot Agent MCP/Skill setup

Usage:
  curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup
  curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --skill
  curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --mcp
  curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup --version v0.1.0
  sh install.sh [--setup] [--skill|--mcp|--all] [--client <name>] [--version <tag>]
                [--from-local <path>] [--project] [--dry-run] [--uninstall] [--help]

Options:
  --setup             Configure MCP + Skill for detected AI clients, then run doctor --verify-handshake
  --all               Same as --setup (both MCP and Skill)
  --skill             Configure Agent Skill only
  --mcp               Configure MCP server only
  --client <name>     Target client: auto|claude|codex|cursor|kimi|opencode|windsurf|gemini|agents|all
  --version <tag>     Release tag to install (e.g. v0.1.0; default: latest)
  --from-local <path> Install from a local grf binary (offline; skips download)
  --project           Write repo-local .mcp.json and .agents/skills/grf/SKILL.md
  --dry-run           Preview setup changes without writing client configs
  --uninstall         Remove grf MCP entries and skills from client configs

Environment variables:
  GRF_VERSION            Release tag to install (default: latest)
  GRF_INSTALL_DIR        Destination directory (default: $HOME/.local/bin)
  GRF_DOWNLOAD_BASE_URL  Override release download base URL (for mirrors/offline tests)
  GRF_OS                 Override detected OS (Darwin | Linux)
  GRF_ARCH               Override detected CPU arch (arm64 | aarch64 | x86_64)
EOF
}

RUN_SETUP=0
SKIP_DOCTOR=0
SETUP_ARGS=""

append_arg() {
  SETUP_ARGS="${SETUP_ARGS} $1"
}

while [ $# -gt 0 ]; do
  case "$1" in
    -h|--help)
      usage
      exit 0
      ;;
    --setup)
      RUN_SETUP=1
      ;;
    --skill|--skill-only|--mcp|--mcp-only|--all|--project)
      RUN_SETUP=1
      append_arg "$1"
      ;;
    --dry-run|--uninstall)
      RUN_SETUP=1
      SKIP_DOCTOR=1
      append_arg "$1"
      ;;
    --client)
      if [ $# -lt 2 ]; then
        echo "Missing value for $1" >&2
        exit 2
      fi
      case "$2" in
        *[!A-Za-z0-9_,-]*)
          echo "Invalid client name: $2" >&2
          exit 2
          ;;
      esac
      RUN_SETUP=1
      append_arg "--client"
      append_arg "$2"
      shift
      ;;
    --version)
      if [ $# -lt 2 ]; then
        echo "Missing value for --version" >&2
        exit 2
      fi
      VERSION="$2"
      shift
      ;;
    --version=*)
      VERSION="${1#--version=}"
      ;;
    --from-local)
      if [ $# -lt 2 ]; then
        echo "Missing value for --from-local" >&2
        exit 2
      fi
      LOCAL_BIN="$2"
      shift
      ;;
    --from-local=*)
      LOCAL_BIN="${1#--from-local=}"
      ;;
    *)
      echo "Unknown option: $1 (use --help for usage)" >&2
      exit 2
      ;;
  esac
  shift
done

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    echo "Neither sha256sum nor shasum found; refusing unverified install." >&2
    return 1
  fi
}

mkdir -p "${INSTALL_DIR}"

if [ -n "${LOCAL_BIN}" ]; then
  if [ ! -f "${LOCAL_BIN}" ]; then
    echo "Local binary not found: ${LOCAL_BIN}" >&2
    exit 1
  fi
  ACTUAL="$(sha256_file "${LOCAL_BIN}")"
  echo "Installing local binary ${LOCAL_BIN} (SHA-256: ${ACTUAL})..."
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf "$TMP_DIR"' EXIT
  cp "${LOCAL_BIN}" "${TMP_DIR}/grf"
  install -m 755 "${TMP_DIR}/grf" "${INSTALL_DIR}/grf"
else
  OS="${GRF_OS:-$(uname -s)}"
  ARCH="${GRF_ARCH:-$(uname -m)}"

  case "$OS" in
    Darwin)
      case "$ARCH" in
        arm64|aarch64) TARGET="aarch64-apple-darwin" ;;
        x86_64)        TARGET="x86_64-apple-darwin" ;;
        *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
      esac
      ;;
    Linux)
      case "$ARCH" in
        x86_64|amd64)  TARGET="x86_64-unknown-linux-gnu" ;;
        aarch64|arm64) TARGET="aarch64-unknown-linux-gnu" ;;
        *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
      esac
      ;;
    *)
      echo "Unsupported OS: $OS" >&2
      echo "For Windows, run: \$env:GRF_SETUP_ARGS=\"--setup\"; irm https://raw.githubusercontent.com/qybaihe/grf/main/install.ps1 | iex" >&2
      echo "Or download from: https://github.com/${REPO}/releases" >&2
      exit 1
      ;;
  esac

  ARCHIVE="grf-${TARGET}.tar.gz"

  if [ -n "${GRF_DOWNLOAD_BASE_URL:-}" ]; then
    BASE_URL="${GRF_DOWNLOAD_BASE_URL%/}"
  elif [ "$VERSION" = "latest" ]; then
    BASE_URL="https://github.com/${REPO}/releases/latest/download"
  else
    case "$VERSION" in
      v*) TAG="$VERSION" ;;
      *)  TAG="v${VERSION}" ;;
    esac
    BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
  fi

  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf "$TMP_DIR"' EXIT

  echo "Downloading ${ARCHIVE} (${VERSION})..."
  curl -fsSL "${BASE_URL}/${ARCHIVE}" -o "${TMP_DIR}/${ARCHIVE}"
  curl -fsSL "${BASE_URL}/SHA256SUMS.txt" -o "${TMP_DIR}/SHA256SUMS.txt"

  EXPECTED="$(awk -v file="$ARCHIVE" '$2 == file || $2 == ("*" file) { print $1; exit }' "${TMP_DIR}/SHA256SUMS.txt")"
  if [ -z "$EXPECTED" ]; then
    echo "Failed to find SHA-256 checksum for ${ARCHIVE} in SHA256SUMS.txt" >&2
    exit 1
  fi

  ACTUAL="$(sha256_file "${TMP_DIR}/${ARCHIVE}")"
  if [ "$EXPECTED" != "$ACTUAL" ]; then
    echo "SHA-256 verification failed for ${ARCHIVE}!" >&2
    echo "  expected: ${EXPECTED}" >&2
    echo "  actual:   ${ACTUAL}" >&2
    exit 1
  fi

  echo "Verified SHA-256: ${ACTUAL}"
  tar -xzf "${TMP_DIR}/${ARCHIVE}" -C "${TMP_DIR}"
  if [ -f "${TMP_DIR}/grf-${TARGET}/grf" ]; then
    install -m 755 "${TMP_DIR}/grf-${TARGET}/grf" "${INSTALL_DIR}/grf"
  else
    install -m 755 "${TMP_DIR}/grf" "${INSTALL_DIR}/grf"
  fi
fi

echo "Installed grf to ${INSTALL_DIR}/grf"
"${INSTALL_DIR}/grf" --version

if [ "$RUN_SETUP" = "1" ]; then
  echo ""
  # shellcheck disable=SC2086
  "${INSTALL_DIR}/grf" setup ${SETUP_ARGS}
  if [ "$SKIP_DOCTOR" = "0" ]; then
    echo ""
    "${INSTALL_DIR}/grf" doctor --verify-handshake
  fi
fi

case ":${PATH:-}:" in
  *":${INSTALL_DIR}:"*)
    ;;
  *)
    echo ""
    echo "Add ${INSTALL_DIR} to your PATH to run 'grf' directly:"
    echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
    ;;
esac
