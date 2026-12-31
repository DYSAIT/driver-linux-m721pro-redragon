# Descritores de report HID

Extraídos de `/sys/class/hidraw/hidrawN/device/report_descriptor` (leitura sem root).

## Interface 0 — Mouse (`hidraw0`, 67 bytes)

```text
05 01        Usage Page (Generic Desktop)
09 02        Usage (Mouse)
a1 01        Collection (Application)
  09 01        Usage (Pointer)
  a1 00        Collection (Physical)
    05 09        Usage Page (Button)
    19 01 29 10  Usage Min 1, Usage Max 16      -> 16 botões
    15 00 25 01  Logical 0..1
    75 01 95 10  Report Size 1, Count 16
    81 02        Input (Data,Var,Abs)
    05 01        Usage Page (Generic Desktop)
    09 30 09 31  Usage X, Usage Y
    16 01 80     Logical Min -32767
    26 ff 7f     Logical Max 32767
    75 10 95 02  Report Size 16, Count 2
    81 06        Input (Data,Var,Rel)
    09 38        Usage (Wheel)
    15 81 25 7f  Logical -127..127
    75 08 95 01  Report Size 8, Count 1
    81 06        Input (Data,Var,Rel)
    05 0c        Usage Page (Consumer)
    0a 38 02     Usage (AC Pan)
    95 01        Report Count 1 (Size 8 herdado)
    81 06        Input (Data,Var,Rel)
  c0           End Collection
c0           End Collection
```

Layout do report (8 bytes, sem Report ID):

| Byte | Campo | Tipo |
|---|---|---|
| 0-1 | Buttons 1..16 | bitmap, LE, bit0 = Button 1 |
| 2-3 | X | int16 LE (-32767..32767) |
| 4-5 | Y | int16 LE (-32767..32767) |
| 6 | Wheel (vertical) | int8 (-127..127) |
| 7 | AC Pan (horizontal) | int8 (-127..127) |

Consequência: botões extras (lateral, DPI, etc.) aparecem como Button 1..16
(`BTN_LEFT`..`BTN_TASK`, códigos 0x110..0x11F) no `event3`.

## Interface 1 — Teclado / macros (`hidraw1`, 47 bytes)

```text
05 01 09 06 a1 01   Generic Desktop / Keyboard / Application
05 07               Usage Page (Keyboard/Keypad)
19 e0 29 e7          Usage E0..E7 (modifiers)
15 00 25 01 75 01 95 08 81 02   Input: 8 bits de modificadores
95 01 75 08 81 01              Input: 1 byte constante (reservado)
95 06 75 08 15 00 26 ff 00     Report Size 8, Count 6, Logical 0..255
05 07 19 00 2a ff 00           Usage 0..255
81 00                          Input (Array): 6 keycodes (6KRO)
c0
```

Layout do report (8 bytes, sem Report ID):

| Byte | Campo |
|---|---|
| 0 | Modificadores (bit0 LCtrl … bit7 RGui) |
| 1 | Reservado (0) |
| 2-7 | 6 scancodes HID Keyboard/Keypad (rollover 6KRO) |

Sem report de LED (não há Output/LED no descritor).

## Interface 2 — Vendor (`hidraw2`, 106 bytes)

```text
05 0c 09 01 a1 01          Consumer / Consumer Control / Application
  85 01                       Report ID 1
  05 0c 19 00 2a ff 0f         Usage Page Consumer, Usage 0..0x0FFF
  15 00 26 ff 0f 75 10 95 02   Size 16, Count 2, Logical 0..0x0FFF
  81 00                        Input (Array) -> 2 usages consumer (4 bytes)
  75 08 95 03 81 01            Input Const 3 bytes (padding)
c0

06 a0 ff 09 01 a1 01       Usage Page 0xFFA0 (vendor) / Usage 1 / Application
  85 02 09 02                  Report ID 2, Usage 2
  15 00 26 ff 00 75 08 95 0f   Size 8, Count 15
  b1 02                        Feature (Data,Var,Abs)   -> 15 bytes
  85 03 09 03  95 3f  b1 02    Report ID 3 -> 63 bytes
  85 04 09 04  95 ff  b1 02    Report ID 4 -> 255 bytes
  85 05 09 05  96 ff 03 b1 02  Report ID 5 -> 1023 bytes
  85 06 09 06  96 ff 07 b1 02  Report ID 6 -> 2047 bytes
  85 07 09 07  95 07 81 00     Report ID 7, Input (Array) -> 7 bytes
  85 08 09 08  95 07 81 00     Report ID 8, Input (Array) -> 7 bytes
c0
c0
```

### Relatórios do IF2

| ID | Direção | Tipo | Payload | Total (com ID) | Observação |
|---|---|---|---|---|---|
| 1 | Device→Host | Input | 7 B | 8 B | 2 consumer usages uint16 LE + 3 B padding |
| 2 | Bidirecional | Feature | 15 B | 16 B | candidato a config curta |
| 3 | Bidirecional | Feature | 63 B | 64 B | candidato a config/perfil |
| 4 | Bidirecional | Feature | 255 B | 256 B | candidato a perfil/macro |
| 5 | Bidirecional | Feature | 1023 B | 1024 B | provavelmente bloco grande (macros/firmware) |
| 6 | Bidirecional | Feature | 2047 B | 2048 B | provavelmente bloco grande (macros/firmware) |
| 7 | Device→Host | Input | 7 B | 8 B | evento vendor |
| 8 | Device→Host | Input | 7 B | 8 B | evento vendor |

Não existem Output reports declarados. A escrita de configuração tende a ser via
Feature reports (`SET_REPORT` por control transfer / `HIDIOCSFEATURE` no hidraw2)
e/ou via class requests específicos do vendor.
