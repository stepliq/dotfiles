#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=lib/common.sh
source "${ROOT}/scripts/lib/common.sh"
dotfiles_skip_apps

if ! dotfiles_have_cmd cargo; then
  dotfiles_warn "cargo not found; skip ofb"
  exit 0
fi

dotfiles_log "building ofb"
cargo install --path "${ROOT}/ofb" --root "${HOME}/.local" --force

if [[ -x "${HOME}/.local/bin/ofb" ]]; then
  "${HOME}/.local/bin/ofb" install-completions zsh >/dev/null 2>&1 || true
  dotfiles_log "installed ofb ($(command -v ofb || echo "${HOME}/.local/bin/ofb"))"
else
  dotfiles_warn "ofb binary missing after cargo install"
fi
