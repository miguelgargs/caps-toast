#!/usr/bin/env bash
set -euo pipefail

# keyboard name is hardcoded because we need it for the test
kbd=/dev/input/by-id/usb-Gaming_KB_Gaming_KB-event-kbd

if (( EUID == 0 )); then
    echo "Run this script as your desktop user." >&2
    exit 1
fi

if [[ ! -r "$kbd" ]]; then
    sudo setfacl -m "u:$(id -un):r" "$kbd"
fi

(: < "$kbd")
echo "Setup completed"
