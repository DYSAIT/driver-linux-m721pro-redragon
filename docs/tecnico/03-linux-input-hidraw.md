# Mapeamento no Linux

## Bound driver

Todas as interfaces estão em `hid-generic`:
`/sys/bus/hid/devices/0003:04D9:FC5C.0001/.0002/.0003`.

Kernel tem `CONFIG_HID_REDRAGON=m` e `CONFIG_HID_HOLTEK=m` compilados, mas
nenhum deles casou com `04d9:fc5c` (o modalias não ativou esses drivers).
`CONFIG_HIDRAW=y`.

## Hidraw

| Interface HID | hidraw | dev | Phys |
|---|---|---|---|
| 0003:04D9:FC5C.0001 (IF0) | `/dev/hidraw0` | 243:0 | `usb-0000:00:14.0-5/input0` |
| 0003:04D9:FC5C.0002 (IF1) | `/dev/hidraw1` | 243:1 | `usb-0000:00:14.0-5/input1` |
| 0003:04D9:FC5C.0003 (IF2) | `/dev/hidraw2` | 243:2 | `usb-0000:00:14.0-5/input2` |

Permissões atuais: `crw------- root root`. Acesso exige root ou regra udev
(ver [06-probing-ao-vivo.md](06-probing-ao-vivo.md)).

Interface 2 também expõe a API legada `hiddev`:
`/dev/usb/hiddev0` (char 180:96).

## Input subsystem

| input | event | Nome | Phys | Handlers | Caps relevantes |
|---|---|---|---|---|---|
| input3 | `/dev/input/event3` | USB Gaming Mouse | `.../input0` | `event3 mouse0` | EV=0x17 (SYN,KEY,REL,MSC); KEY=16 botões `0x110..0x11F`; REL=0x1943 (X, Y, HWHEEL, WHEEL, WHEEL_HI_RES, HWHEEL_HI_RES) |
| input4 | `/dev/input/event4` | USB Gaming Mouse | `.../input1` | `sysrq kbd event4` | EV=0x100013 (SYN,KEY,MSC,REP); layout teclado completo (mods + 6KRO), sem LED |
| input5 | `/dev/input/event5` | USB Gaming Mouse Consumer Control | `.../input2` | `kbd event5` | EV=0x1f; REL=0x1040 (HWHEEL + HWHEEL_HI_RES); ABS=bit 32 (`ABS_VOLUME`); grande mapa de teclas consumer |
| input6 | `/dev/input/event6` | USB Gaming Mouse | `.../input2` | `event6` | EV=0x9 (SYN, ABS); ABS=bit 40 (`ABS_MISC`) — provável canal dos input reports vendor 7/8 |

Observações:
- `mouse0` é o dispositivo de ponteiro principal (IF0).
- `event4` é usado pelo kernel para macros/atalhos enviados como teclado (IF1).
- `event5` (IF2) cobre consumer control (report ID 1) — teclas de mídia, etc.
- `event6` (IF2) só vê `ABS_MISC` para os reports vendor 7/8; para dados crus
  proprietários usar `hidraw2`.

## Ferramentas presentes na máquina

`lsusb`, `usbhid-dump`, `cargo`/`rustc`. Não há `hid-record`/`hid-decode`
(hid-tools) nem Python `hidapi`.
