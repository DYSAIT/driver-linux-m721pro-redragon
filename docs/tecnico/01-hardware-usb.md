# Hardware USB

Caminho sysfs: `/sys/bus/usb/devices/1-5` (Bus 001 Device 003)
Controladora: `usb-0000:00:14.0` (xHCI)

## Device descriptor

| Campo | Valor |
|---|---|
| idVendor | `0x04d9` (Holtek Semiconductor, Inc.) |
| idProduct | `0xfc5c` |
| bcdDevice | `0x0122` (1.22) |
| bcdUSB | 2.00 |
| bDeviceClass/Sub/Proto | 0 / 0 / 0 |
| bMaxPacketSize0 | 8 |
| iManufacturer | 0 (sem string) |
| iProduct | 2 → `USB Gaming Mouse` |
| iSerial | 0 (sem serial) |
| bNumConfigurations | 1 |
| Velocidade | Full Speed (12 Mbps) |

## Configuration descriptor

| Campo | Valor |
|---|---|
| wTotalLength | `0x54` (84 bytes) |
| bNumInterfaces | 3 |
| bmAttributes | `0xA0` (bus powered + remote wakeup) |
| MaxPower | 100 mA |

## Interfaces e endpoints

| IF | Classe HID | SubClass | Protocol | EP | Tipo | MaxPkt | Interval | wDescriptorLength |
|---|---|---|---|---|---|---|---|---|
| 0 | 3 (HID) | 1 (Boot) | 2 (Mouse) | `0x81` IN | Interrupt | 8 | 1 ms | 67 |
| 1 | 3 (HID) | 1 (Boot) | 1 (Keyboard) | `0x82` IN | Interrupt | 8 | 2 ms | 47 |
| 2 | 3 (HID) | 0 | 0 | `0x83` IN | Interrupt | 8 | 4 ms | 106 |

Todas as interfaces têm `bcdHID` 1.10, `bCountryCode` 0, 1 descritor de report.
Não há endpoints OUT.

## Strings

Apenas `iProduct` = `"USB Gaming Mouse"`. Sem fabricante/modelo/serial no USB
(nenhuma string distingue M721-Pro de outros clones Holtek `04d9:fc5c`).
