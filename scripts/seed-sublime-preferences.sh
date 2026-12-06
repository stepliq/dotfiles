#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/common.sh
source "${ROOT}/lib/common.sh"

src="${ROOT}/../sublime/Preferences.sublime-settings"
dst="${HOME}/.config/sublime-text/Packages/User/Preferences.sublime-settings"

mkdir -p "$(dirname "$dst")"

if [[ -L "$dst" ]]; then
  rm -f "$dst"
  cp "$src" "$dst"
  dotfiles_log "replaced Preferences symlink with local copy"
elif [[ ! -e "$dst" ]]; then
  cp "$src" "$dst"
  dotfiles_log "seeded local Sublime Preferences"
else
  dotfiles_log "keeping existing local Sublime Preferences"
fi
