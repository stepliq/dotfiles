#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/common.sh
source "${ROOT}/lib/common.sh"
# shellcheck source=lib/github-bin.sh
source "${ROOT}/lib/github-bin.sh"
dotfiles_skip_apps

VERSION="${VIDDY_VERSION:-1.3.1}"
DEST="$(dotfiles_dest_bin)"
if dotfiles_have_cmd viddy; then
  dotfiles_log "already installed ($(viddy --version 2>/dev/null | head -n1 || true))"
  exit 0
fi

case "$(uname -s):$(uname -m)" in
  Linux:x86_64) suffix=linux-x86_64 ;;
  Linux:aarch64|Linux:arm64) suffix=linux-arm64 ;;
  Linux:i386|Linux:i686) suffix=linux-i686 ;;
  Darwin:x86_64) suffix=macos-x86_64 ;;
  Darwin:arm64) suffix=macos-arm64 ;;
  *)
    dotfiles_warn "unsupported platform: $(uname -s)/$(uname -m)"
    exit 0
    ;;
esac

dotfiles_install_from_url \
  "https://github.com/sachaos/viddy/releases/download/v${VERSION}/viddy-v${VERSION}-${suffix}.tar.gz" \
  viddy "${DEST}"
