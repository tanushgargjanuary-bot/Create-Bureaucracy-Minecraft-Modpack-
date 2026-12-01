#!/usr/bin/env bash
set -u

# Create: Bureaucracy RAM-disk world mirror (Linux)
# Override SOURCE_WORLD or BACKUP_WORLD in the environment if required.
SOURCE_WORLD="${SOURCE_WORLD:-/mnt/ramdisk/world}"
BACKUP_WORLD="${BACKUP_WORLD:-/opt/bureaucracy_backup/world}"

while true; do
  # Require the expected tmpfs mount and a Minecraft world marker. This avoids
  # --delete against an empty path if the RAM disk was not mounted at boot.
  if ! mountpoint -q /mnt/ramdisk || [[ ! -f "$SOURCE_WORLD/level.dat" ]]; then
    printf '[%s] ERROR: tmpfs/world source unavailable; refusing to sync.\n' "$(date -Is)" >&2
  else
    mkdir -p "$BACKUP_WORLD"
    printf '[%s] Syncing %s -> %s\n' "$(date -Is)" "$SOURCE_WORLD" "$BACKUP_WORLD"
    if rsync -a --delete -- "$SOURCE_WORLD/" "$BACKUP_WORLD/"; then
      printf '[%s] Sync complete.\n' "$(date -Is)"
    else
      printf '[%s] ERROR: rsync failed (exit %s).\n' "$(date -Is)" "$?" >&2
    fi
  fi
  sleep 300
done
