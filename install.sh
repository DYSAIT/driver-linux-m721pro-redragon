#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

bin_dir="$HOME/.local/bin"
apps_dir="$HOME/.local/share/applications"
icon_dir="$HOME/.local/share/icons/hicolor/128x128/apps"
rules_src="70-redragon-m721pro.rules"
rules_dst="/etc/udev/rules.d/70-redragon-m721pro.rules"

install -Dm755 m721pro "$bin_dir/m721pro"
install -Dm644 m721pro.png "$icon_dir/m721pro.png"
install -Dm644 m721pro.desktop "$apps_dir/m721pro.desktop"

old_rules="/etc/udev/rules.d/99-redragon-m721pro.rules"
if [ -e "$old_rules" ] || ! cmp -s "$rules_src" "$rules_dst" 2>/dev/null; then
  echo "Instalando regra udev em $rules_dst (pede sudo)..."
  sudo install -Dm644 "$rules_src" "$rules_dst"
  sudo rm -f "$old_rules"
  sudo udevadm control --reload-rules
  sudo udevadm trigger --subsystem-match=hidraw || true
fi

case ":$PATH:" in
  *":$bin_dir:"*) ;;
  *) echo "Aviso: $bin_dir não está no PATH. Adicione ao seu shell: export PATH=\"\$HOME/.local/bin:\$PATH\"" ;;
esac

echo "m721pro instalado em $bin_dir/m721pro"
