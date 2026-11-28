#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/common.sh
source "${ROOT}/lib/common.sh"
# shellcheck source=lib/github-bin.sh
source "${ROOT}/lib/github-bin.sh"
dotfiles_skip_apps

VERSION="${HYPERFINE_VERSION:-2.0.0}"
DEST="$(dotfiles_dest_bin)"
if dotfiles_have_cmd hyperfine; then
  dotfiles_log "already installed ($(hyperfine --version 2>/dev/null | head -n1 || true))"
  exit 0
fi

case "$(uname -s):$(uname -m)" in
  Linux:x86_64) suffix=x86_64-unknown-linux-musl ;;
  Linux:aarch64|Linux:arm64) suffix=aarch64-unknown-linux-musl ;;
  Linux:i386|Linux:i686) suffix=i686-unknown-linux-musl ;;
  Darwin:x86_64) suffix=x86_64-apple-darwin ;;
  Darwin:arm64) suffix=aarch64-apple-darwin ;;
  *)
    dotfiles_warn "unsupported platform: $(uname -s)/$(uname -m)"
    exit 0
    ;;
esac

dotfiles_install_from_url \
  "https://github.com/sharkdp/hyperfine/releases/download/v${VERSION}/hyperfine-v${VERSION}-${suffix}.tar.gz" \
  hyperfine "${DEST}"
