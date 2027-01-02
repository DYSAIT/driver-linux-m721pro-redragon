#!/bin/sh
# Recarrega regras udev após instalar/remover a regra do M721-Pro.
udevadm control --reload-rules >/dev/null 2>&1 || true
udevadm trigger >/dev/null 2>&1 || true
exit 0
