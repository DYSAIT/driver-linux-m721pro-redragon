# Redragon M721-Pro — documentação de mapeamento

Mapeamento realizado em 2026-12-31 no Linux 6.18.70-1-lts, com o mouse
plugado em `usb-0000:00:14.0-5` (`04d9:fc5c`).

## Índice

| Doc | Conteúdo |
|---|---|
| [01-hardware-usb.md](01-hardware-usb.md) | Descritor USB, interfaces, endpoints, strings |
| [02-hid-report-descriptors.md](02-hid-report-descriptors.md) | Descritores de report HID decodificados (3 interfaces) |
| [03-linux-input-hidraw.md](03-linux-input-hidraw.md) | Nós `/dev/hidraw*`, `/dev/input/event*`, capabilities, driver atual |
| [04-protocolo-vendor.md](04-protocolo-vendor.md) | Superfície do protocolo proprietário (feature/input reports) + hipóteses |
| [05-arquitetura-rust-gui.md](05-arquitetura-rust-gui.md) | Plano do driver em Rust e da GUI de configuração |
| [06-probing-ao-vivo.md](06-probing-ao-vivo.md) | Regra udev e scripts para captura ao vivo (requer root) |

## Resumo rápido

- VID:PID `04d9:fc5c` (Holtek Semiconductor), `bcdDevice` 1.22, Full Speed, 100 mA.
- 3 interfaces HID:
  - **IF0** mouse (boot subclass, protocol mouse), EP1 IN 8B @1 ms → `hidraw0` / `event3`.
  - **IF1** teclado (boot subclass, protocol keyboard), EP2 IN 8B @2 ms → `hidraw1` / `event4`.
  - **IF2** vendor (subclass 0, protocol 0), EP3 IN 8B @4 ms → `hidraw2` / `event5`, `event6`, `hiddev0`.
- Todas as interfaces ligadas em `hid-generic`. Nenhum driver específico carregado.
- Relatórios proprietários no IF2: feature IDs 2 a 6 (15 / 63 / 255 / 1023 / 2047 bytes de payload)
  e input IDs 7 e 8 (7 bytes de payload cada).
- Pendente: leitura/análise dos feature reports ao vivo (precisa root). Ver
  [06-probing-ao-vivo.md](06-probing-ao-vivo.md).
