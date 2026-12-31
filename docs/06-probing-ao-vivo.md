# Probing ao vivo

O usuário atual não tem permissão para abrir `/dev/hidraw2` (root apenas) nem
está no grupo `input`. Para a captura ao vivo:

## 1. Regra udev (recomendado)

Instalar `scripts/99-redragon-m721pro.rules`:

```bash
sudo cp scripts/99-redragon-m721pro.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

A regra dá `0660` grupo `input` e `uaccess` para hidraw/event do device
`04d9:fc5c`; adicionar o usuário ao grupo `input` também funciona:

```bash
sudo usermod -aG input dyegoalves   # relogar depois
```

Alternativa sem mexer em regras: rodar os scripts com `sudo`.

## 2. Dump dos feature reports

```bash
sudo python3 scripts/probe.py /dev/hidraw2
```

Lê os feature reports 2, 3, 4, 5 e 6 (somente leitura) e imprime em hex.
Rode duas vezes e compare, e rode de novo depois de mudar algo no mouse
(botão DPI, software oficial, etc.).

## 3. Dump de streams de input (opcional)

```bash
sudo usbhid-dump -d 04d9:fc5c -i 2 -e stream
```

Captura os input reports do IF2 (inclui IDs 7 e 8 e consumer ID 1).
Parar com Ctrl+C.

## 4. Captura USB (usbmon) durante mudança de configuração

Se for preciso ver control transfers exatos:

```bash
sudo modprobe usbmon
# descobrir bus: lsusb -> Bus 001
sudo cat /sys/kernel/debug/usb/usbmon/1u > /tmp/usbmon.log
```

## O que registrar em docs/04-protocolo-vendor.md

- Hex completo de cada feature report (2..6).
- Diff entre antes/depois de mudar DPI, polling, cor, botão.
- Se algum report der erro/stall (`EIO`/`EPIPE`).
- Quais input reports 7/8 aparecem e quando.
