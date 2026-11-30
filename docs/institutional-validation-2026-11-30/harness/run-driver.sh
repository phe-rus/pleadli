#!/usr/bin/env bash
set -euo pipefail
app="${1:?police, dpp or prisons}"
case "$app" in police|dpp|prisons) ;; *) exit 1;; esac
run=/tmp/pleadli-016
mkdir -p "$run/$app/data" "$run/$app/records" "$run/$app/downloads"
export PLEADLI_NO_SEED=1 PLEADLI_TRIAL_FRESH=1
if [ "$app" != prisons ]; then export PLEADLI_KEY_FILE_ONLY=1; else unset PLEADLI_KEY_FILE_ONLY; fi
export PLEADLI_DATA_DIR="$run/$app/data" PLEADLI_RECORDS_DIR="$run/$app/records" PLEADLI_DOWNLOADS_DIR="$run/$app/downloads"
export XDG_DATA_HOME="$run/$app/xdg"
export XDG_CONFIG_HOME="$run/$app/config" XDG_CACHE_HOME="$run/$app/cache"
mkdir -p "$XDG_CONFIG_HOME" "$run/$app/documents"
printf 'XDG_DOCUMENTS_DIR="%s"\nXDG_DOWNLOAD_DIR="%s"\n' "$run/$app/documents" "$run/$app/downloads" > "$XDG_CONFIG_HOME/user-dirs.dirs"
export PLEADLI_OPEN_FILE="$run/selected-file.pxpkg"
export PLEADLI_ORCHESTRA_URL=http://localhost:3000
exec /home/laniina/.cargo/bin/tauri-driver
