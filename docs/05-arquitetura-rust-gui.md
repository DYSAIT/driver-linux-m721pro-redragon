# Arquitetura do driver em Rust + GUI

## Objetivo

Aplicativo Linux em Rust que:
1. reconhece o Redragon M721-Pro (`04d9:fc5c`);
2. conversa com o protocolo proprietário via hidraw (interface 2);
3. expõe GUI para ler e gravar configurações (DPI, polling, botões, LEDs,
   perfis/macros conforme o protocolo for confirmado).

## Estrutura de workspace proposta

```text
Cargo.toml                (workspace)
crates/
  m721pro-core/           biblioteca: descoberta, I/O hidraw, protocolo
  m721pro-cli/            CLI de probing/diagnóstico e automação
  m721pro-gui/            GUI (egui/eframe)
```

### m721pro-core

- `discover`: varre `/sys/class/hidraw/hidraw*/device/uevent` procurando
  `HID_ID=0003:000004D9:0000FC5C`; escolhe a hidraw cujo report descriptor
  contém Usage Page `0xFFA0` (IF2). Fallback por enumeração `/sys/bus/usb`.
- `hidraw`: open/read/write + `HIDIOCGFEATURE` / `HIDIOCSFEATURE`
  (ioctl via `nix` ou `libc`, sem dependência de hidapi).
- `protocol`: structs/serialização dos reports; **a preencher conforme o
  probing** (IDs 2–6, 7–8). Sem inventar layout antes de confirmar.
- `model`: estado do dispositivo (DPI, polling, botões, RGB, perfil).

Dependências mínimas: `libc` ou `nix` para ioctl; `serde`/`toml` só quando
houver config para persistir. Acesso via udev rule com `TAG+="uaccess"` ou
grupo `input` (sem root no app).

### m721pro-cli

- `m721pro probe`: dump dos feature reports 2–6 e inputs 7/8 em hex.
- `m721pro info`: identifica dispositivo, hidraw, interfaces.
- `m721pro get/set ...`: comandos de configuração (depois do protocolo mapeado).

### m721pro-gui

- Framework: **egui/eframe** (Rust puro, sem webview; cross-distro).
- Reconhecimento: por padrão tenta abrir a hidraw do device; mostra estado
  "conectado / desconectado" e redetecta ao plugar (monitor udev via netlink
  ou polling simples de 1–2 s; começar com polling simples).
- Telas previstas:
  - **Dispositivo**: VID:PID, interfaces, firmware/versão se o protocolo expuser.
  - **DPI**: estágios, DPI por estágio, botões DPI+/- e DPI clutch.
  - **Polling rate**: 125/250/500/1000 Hz.
  - **Botões**: mapa de botões, remapeamento/macros.
  - **Iluminação**: cor, efeito, brilho (se o protocolo suportar).
  - **Perfis**: carregar/aplicar (feature reports grandes 5/6).
  - **Diagnóstico**: dump dos feature/input reports em hex.
- Feedback de erro explícito quando não há permissão na hidraw (apontar a regra udev).

## Roadmap

1. Confirmar protocolo ao vivo com scripts de probing (ler primeiro; escritas
   mínimas e reversíveis).
2. Implementar `m721pro-core` com as operações confirmadas + teste/CLI de probe.
3. CLI `probe`/`info`.
4. GUI egui com telas que o protocolo realmente suportar.
5. Opcional: módulo kernel `hid-m721pro` (HID driver) se for necessário
   corrigir inputs do kernel; não é pré-requisito para configurar via hidraw.
