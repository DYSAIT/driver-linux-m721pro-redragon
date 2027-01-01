# Regra udev, execução e diagnóstico

## 1. Regra udev (acesso sem root)

`scripts/99-redragon-m721pro.rules` dá `MODE=0660` e `OWNER=dyegoalves` ao
hidraw/input do `04d9:fc5c` (ajuste o usuário se necessário):

```bash
sudo cp scripts/99-redragon-m721pro.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

Alternativa: rodar comandos que abrem `/dev/hidraw2` com `sudo` (o binário
deve ser chamado pelo caminho absoluto, pois `sudo` não usa `~/.cargo/bin`).

## 2. Rodar a GUI

```bash
cargo tauri dev
```

Reiniciar após mudar `ui/` ou `tauri.conf.json` (assets são embutidos no build).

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
