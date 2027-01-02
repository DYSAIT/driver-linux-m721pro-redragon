# Regra udev, execução e diagnóstico

## 1. Regra udev (acesso sem root)

`scripts/70-redragon-m721pro.rules` dá `MODE=0660` e `TAG+="uaccess"` só ao
hidraw do `04d9:fc5c` (acesso liberado ao usuário da sessão local). O número
70 é anterior ao `70-uaccess.rules`/`73-seat-late.rules`, que processam a tag
`uaccess`; regra com número maior chega tarde:

```bash
sudo cp scripts/70-redragon-m721pro.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

Alternativa: rodar comandos que abrem `/dev/hidraw2` com `sudo` (o binário
deve ser chamado pelo caminho absoluto, pois `sudo` não usa `~/.cargo/bin`).

## 2. Rodar a GUI

```bash
cargo tauri dev
```

Reiniciar após mudar `ui/` ou `tauri.conf.json` (assets são embutidos no build;
alternativa: `cargo build --manifest-path src-tauri/Cargo.toml` e rodar
`src-tauri/target/debug/m721pro`).

### Ícone do dragão no título e na dock (KDE Wayland/Arch)

O `tauri.conf.json` já traz `bundle.icon: ["icons/icon.png"]`, que o Tauri
embute como ícone padrão da janela no Linux. Na dock, o KDE casa a janela pelo
`app_id` Wayland, que é `m721pro` (nome do binário). Para o ícone aparecer na
dock, instale o desktop entry e o ícone com esse nome:

```bash
install -Dm644 src-tauri/icons/icon.png ~/.local/share/icons/hicolor/128x128/apps/m721pro.png
install -Dm644 /dev/stdin ~/.local/share/applications/m721pro.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=Redragon M721-Pro
Comment=Configurador Redragon M721-Pro
Exec=/caminho/para/driver-linux-m721pro-redragon/src-tauri/target/debug/m721pro
Icon=m721pro
Terminal=false
Categories=Utility;Settings;
StartupNotify=true
EOF
kbuildsycoca6 --noincremental
update-desktop-database ~/.local/share/applications
```

Conferir o `app_id` enviado ao compositor:

```bash
WAYLAND_DEBUG=1 ./src-tauri/target/debug/m721pro 2>&1 | grep -E 'set_app_id|set_title'
# -> xdg_toplevel#...set_title("Redragon M721-Pro")
# -> xdg_toplevel#...set_app_id("m721pro")
```

### Modal de informações / links externos

O ícone `i` no cabeçalho abre o modal com specs de hardware e referências. Os
links chamam o comando Tauri `open_url`, que valida `http://`/`https://` e
executa `xdg-open <url>`; requer `xdg-open` instalado (pacote `xdg-utils`).


## 3. Binário de diagnóstico `probe`

Construir:

```bash
cargo build --manifest-path src-tauri/Cargo.toml --bin probe
```

Modos:

```bash
# GET_FEATURE cru dos IDs 2..6, 2 leituras cada (sem sessao F5: retorna
# apenas frame curto de status, ver docs/04)
./src-tauri/target/debug/probe /dev/hidraw2

# Estado decodificado (protocolo real: F5/F2/F5), imprime JSON
./src-tauri/target/debug/probe /dev/hidraw2 state

# Stream de input reports da IF2 por N segundos
./src-tauri/target/debug/probe /dev/hidraw2 stream 8
```

Exemplo de saída validada no M721-Pro (antes de qualquer gravação):

```json
{ "active_profile": 2,
  "profiles": [ { "dpi_stages": [
      {"enabled": true, "dpi": 1000}, {"dpi": 2000}, {"dpi": 4000},
      {"dpi": 8000}, {"dpi": 16000} ],
    "active_stage": 0, "polling_hz": 500,
    "led": { "mode": "flash", "color": [255,0,0], "speed": 7, "brightness": 3 } }, ... ] }
```

## 4. Dump de streams de input (opcional)

```bash
sudo usbhid-dump -d 04d9:fc5c -i 2 -e stream
```

## 5. Captura USB (usbmon), se precisar

```bash
sudo modprobe usbmon
sudo cat /sys/kernel/debug/usb/usbmon/1u > /tmp/usbmon.log
```

## Diagnóstico de problemas

- "Sem acesso ao mouse": regra udev não aplicada — rode os 3 comandos do item 1
  ou desconecte/reconecte o mouse.
- Escrita não surte efeito: verifique a sequência de commit
  `{02 F1 02 flag}` (flags `04 01 02 08 10`) dentro da sessão `F5` — ver
  [04-protocolo-vendor.md](04-protocolo-vendor.md).
