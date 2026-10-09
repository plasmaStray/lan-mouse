#!/usr/bin/env bash
set -euo pipefail

KCLI="/Library/Application Support/org.pqrs/Karabiner-Elements/bin/karabiner_cli"
"$KCLI" --set-variables '{"disable_remap_for_lan_mouse":1}'

# macOS notification (timeout is controlled by system)
osascript -e 'display notification "🐧 remap disabled" with title "Karabiner"'
