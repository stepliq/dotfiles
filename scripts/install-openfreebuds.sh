#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/common.sh
source "${ROOT}/lib/common.sh"
dotfiles_skip_apps

ofb_installed() {
  dotfiles_have_cmd openfreebuds_qt && return 0
  dotfiles_have_cmd openfreebuds_cmd && return 0
  if dotfiles_have_cmd flatpak; then
    env -u LD_LIBRARY_PATH flatpak info pw.mmk.OpenFreebuds >/dev/null 2>&1 && return 0
  fi
  return 1
}

ofb_log_installed() {
  if dotfiles_have_cmd openfreebuds_qt; then
    dotfiles_log "$1 ($(command -v openfreebuds_qt))"
  elif dotfiles_have_cmd openfreebuds_cmd; then
    dotfiles_log "$1 ($(command -v openfreebuds_cmd))"
  else
    dotfiles_log "$1 (flatpak pw.mmk.OpenFreebuds)"
  fi
}

if ofb_installed; then
  ofb_log_installed "already installed"
  exit 0
fi

if dotfiles_have_cmd yay; then
  dotfiles_log "installing via yay (AUR)"
  if yay -S --needed --noconfirm openfreebuds && ofb_installed; then
    ofb_log_installed "installed"
    exit 0
  fi
fi

if dotfiles_have_cmd paru; then
  dotfiles_log "installing via paru (AUR)"
  if paru -S --needed --noconfirm openfreebuds && ofb_installed; then
    ofb_log_installed "installed"
    exit 0
  fi
fi

if dotfiles_have_cmd flatpak; then
  dotfiles_log "installing via flatpak"
  if env -u LD_LIBRARY_PATH flatpak install -y flathub pw.mmk.OpenFreebuds && ofb_installed; then
    ofb_log_installed "installed"
    exit 0
  fi
fi

dotfiles_warn "no supported install method (need yay/paru or flatpak)"
