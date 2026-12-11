#!/usr/bin/env bash
# REL-9: Linux-CI-Vorbereitung fuer musl-Cross-Objekte.
# Debian/Ubuntu-clang findet die multiarch-musl-Header nicht automatisch;
# das Skript installiert musl-dev und legt einen clang-Wrapper an, der bei
# --target=*musl den passenden -isystem-Pfad ergaenzt. Keine Secrets.
set -euo pipefail

if [ "$(uname -s)" != "Linux" ]; then
    echo "setup_linux: skip (not Linux)"
    exit 0
fi

SUDO=""
if [ "$(id -u)" -ne 0 ]; then
    if command -v sudo >/dev/null 2>&1; then
        SUDO="sudo"
    else
        echo "setup_linux: sudo missing and not root" >&2
        exit 1
    fi
fi

ARCH="$(uname -m)"
case "$ARCH" in
    x86_64|amd64) MUSL_ARCH="x86_64" ;;
    aarch64|arm64) MUSL_ARCH="aarch64" ;;
    *) echo "setup_linux: unknown arch '$ARCH'" >&2; exit 1 ;;
esac

$SUDO apt-get update -qq
$SUDO apt-get install -y -qq musl-dev musl-tools ca-certificates >/dev/null

if [ "$MUSL_ARCH" = "aarch64" ]; then
    $SUDO dpkg --add-architecture amd64
    $SUDO apt-get update -qq
    $SUDO apt-get install -y -qq musl-dev:amd64 >/dev/null || true
fi
if [ "$MUSL_ARCH" = "x86_64" ]; then
    # arm64-musl-Header fuer Cross-Objekte (aarch64-unknown-linux-musl);
    # arm64-Pakete kommen auf amd64-Hosts aus ports.ubuntu.com.
    CODENAME="$(. /etc/os-release && printf '%s' "${UBUNTU_CODENAME:-jammy}")"
    $SUDO dpkg --add-architecture arm64
    if [ -f /etc/apt/sources.list ]; then
        $SUDO sed -i 's/^deb /deb [arch=amd64,i386] /' /etc/apt/sources.list || true
    fi
    echo "deb [arch=arm64] http://ports.ubuntu.com/ubuntu-ports $CODENAME main restricted universe multiverse" \
        | $SUDO tee /etc/apt/sources.list.d/arm64.list >/dev/null
    $SUDO apt-get update -qq || true
    $SUDO apt-get install -y -qq musl-dev:arm64 >/dev/null || true
fi

REAL_CLANG="$(command -v clang || true)"
if [ -z "$REAL_CLANG" ]; then
    echo "setup_linux: clang missing" >&2
    exit 1
fi
if [ "$REAL_CLANG" = "/usr/local/bin/clang" ]; then
    if grep -q "wasmrust-musl-wrapper" /usr/local/bin/clang 2>/dev/null; then
        echo "setup_linux: clang wrapper already present"
        exit 0
    fi
    REAL_CLANG="/usr/bin/clang"
fi
if [ ! -x "$REAL_CLANG" ]; then
    echo "setup_linux: real clang missing ($REAL_CLANG)" >&2
    exit 1
fi

TMP="$(mktemp)"
{
    echo '#!/bin/sh'
    echo '# wasmrust-musl-wrapper'
    echo 'for arg in "$@"; do'
    echo '  case "$arg" in'
    echo '    *musl*)'
    printf '      arch=%s\n' "$MUSL_ARCH"
    echo '      case "$arg" in *aarch64*) arch=aarch64 ;; *x86_64*) arch=x86_64 ;; esac'
    printf '      exec "%s" -isystem "/usr/include/${arch}-linux-musl" "$@"\n' "$REAL_CLANG"
    echo '      ;;'
    echo '  esac'
    echo 'done'
    printf 'exec "%s" "$@"\n' "$REAL_CLANG"
} > "$TMP"
$SUDO install -m 0755 "$TMP" /usr/local/bin/clang
rm -f "$TMP"
echo "setup_linux: ok (musl $MUSL_ARCH, wrapper /usr/local/bin/clang)"
