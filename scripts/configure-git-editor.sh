#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/common.sh
source "${ROOT}/lib/common.sh"

editor="${HOME}/.local/bin/git-subl"
[[ -x $editor ]] || dotfiles_die "missing $editor (link sublime/git-subl first)"

current="$(git config --global --get core.editor || true)"
if [[ $current == "$editor" ]]; then
  dotfiles_log "core.editor already $editor"
  exit 0
fi

git config --global core.editor "$editor"
dotfiles_log "set core.editor=$editor"
