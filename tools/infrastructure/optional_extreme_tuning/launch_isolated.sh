#!/usr/bin/env bash
set -euo pipefail

# OPTIONAL experimental Create: Bureaucracy server launcher (Linux).
# Run from the Forge server root. Verify CPU topology before using taskset.
SERVER_JAR="${SERVER_JAR:-forge-server.jar}"
if [[ ! -f "$SERVER_JAR" ]]; then
  printf 'ERROR: %s not found. Set SERVER_JAR to the installed Forge server jar.\n' "$SERVER_JAR" >&2
  exit 1
fi

# Linux CPU IDs 2 and 3; verify topology with lscpu on the target host.
# taskset constrains process scheduling; IRQ affinity is configured separately.
exec taskset -c 2,3 java -Xms2G -Xmx9G -XX:MaxGCPauseMillis=35 -jar "$SERVER_JAR" nogui "$@"
