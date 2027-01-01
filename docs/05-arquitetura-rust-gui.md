# Arquitetura do driver em Rust + GUI (Tauri)

## Stack

- **Backend Rust**: Tauri 2 (`src-tauri/`), sysfs + hidraw via `libc::ioctl`
  (sem hidapi, sem libusb).
- **Frontend**: HTML/CSS/JS estático em `ui/index.html`, usando
  `window.__TAURI__.core.invoke` (`withGlobalTauri: true`), sem npm/bundler.
- Dependências de sistema: `webkit2gtk-4.1`, `gtk+-3.0`, `libsoup-3.0`,
  `javascriptcoregtk-4.1`, `cargo-tauri` 2.12.4.

## Estrutura

```text
src-tauri/
  Cargo.toml                 default-run = "m721pro"
  tauri.conf.json            frontendDist = ../ui; janela 1080x760 centralizada (min 820x600)
  capabilities/default.json  core:default
  icons/icon.png             icone gerado de logo.png
  icons/logo.png, mousetop.png
  src/main.rs                comandos Tauri
  src/device.rs              descoberta sysfs, parser HID, HIDIOCGFEATURE
  src/dpi_table.rs           tabela DPI<->code do sensor 0xD07 (238 valores)
  src/protocol.rs            protocolo Holtek (sessao F5, read F2, write F3, commit F1)
  src/bin/probe.rs           CLI de diagnostico (raw / state / stream)
ui/
  index.html                 GUI (tema preto/vermelho estilo software Redragon)
  logo.png, mousetop.png     imagens da interface
scripts/
  99-redragon-m721pro.rules  udev: hidraw/input do 04d9:fc5c para OWNER dyegoalves
docs/
  01..06                     hardware, HID, input, protocolo, arquitetura, probing
```

## Comandos Tauri (`src-tauri/src/main.rs`)

| Comando | Descrição |
|---|---|
| `discover()` | Varre `/sys/class/hidraw`, filtra `000004D9:0000FC5C`, devolve hidraws, descritores parseados e input devices. Usado para status conectado/desconectado. |
| `control_info()` | Modos de LED (id/label/uses_color/uses_speed), lista de DPI suportados, taxas de polling, número de perfis. |
| `read_state()` | Lê estado real do mouse (perfil ativo, 5 perfis com DPI/polling/LED). |
| `apply_profile(profile, settings)` | Grava DPI + polling + LED do perfil, envia sequência de commit e devolve estado relido. |
| `activate_profile(profile)` | Troca o perfil ativo no mouse (registro `0x2C`) + commit. |
| `list_profiles()` / `save_profile(name, s)` / `load_profile(name)` | Perfis locais em `~/.config/m721pro/profiles/<nome>.json` (nome `[A-Za-z0-9_-]`). |

## Protocolo (`src-tauri/src/protocol.rs`)

Detalhes em [04-protocolo-vendor.md](04-protocolo-vendor.md).

- Toda operação abre sessão `F5 00` e fecha `F5 01` (fechamento garantido mesmo
  em erro — sem ele o ponteiro para de reportar).
- Leitura: `SET_FEATURE` frame `F2` (endereço/len) + 10 ms + `GET_FEATURE`; payload
  começa no offset 8.
- Escrita: `SET_FEATURE` frame `F3`; commit com `{02 F1 02 flag}` para
  `04 01 02 08 10`.
- Escrita completa do perfil: LED `0x449+8p` (7 B), estágio DPI ativo em
  `page+0` (1 B), 5 estágios `page+2+6s` (5 B), polling (`0x32+2p` ou
  `0x38+2(p-3)`, 1 B), commit.

## GUI atual (`ui/index.html`)

Estilo preto/vermelho inspirado no software Redragon Cobra, preenchendo a
janela (max-width 1500px, altura flexível):

- Header: logo, "M721-PRO / GAMING MOUSE", status conectado/desconectado.
- Abas: **DPI · LEDs · POLLING · PERFIS · BOTÕES**.
- Lateral: `mousetop.png` com marcadores numerados e nomes (1 Left click,
  2 Right click, 3 Middle, 4 Forward, 5 Backward, 6 Fire, 7 DPI +, 8 DPI -,
  9 LED mode).
- **DPI**: presets FPS (800) / Geral (1600) aplicam na hora; 5 estágios com
  switch liga/desliga, slider + campo numérico sincronizados (valor fora da
  grade ajusta para o DPI suportado mais próximo), botão "Atual".
- **LEDs**: tiles de efeito, cor (desabilitada em efeitos sem cor), velocidade
  0–8 (desabilitada sem velocidade), brilho 0–3 segmentado.
- **Polling**: cartões 125/250/500/1000 Hz.
- **Perfis**: salvar o perfil editado com nome, listar, **Atualizar**
  (sobrescreve um perfil salvo com o perfil atual), carregar para a tela.
- **Botões**: lista dos 9 botões físicos; remapeamento pendente.
- Barra de perfis 1–5 (bolinha verde = ativo no mouse) e rodapé com
  **Ler do mouse · Usar perfil no mouse · Aplicar**.
- Auto-refresh de conexão a cada 2,5 s sem sobrescrever edições.
- Botões com tamanho padronizado via tokens CSS no `:root`
  (`--btn-h: 34px`, `--btn-px: 14px`, `--btn-fs: 12.5px`): todos herdam
  altura/padding/fonte de `button`; variantes (`.tabs`, `.presets`,
  `.current-btn`, `.effect`, `.seg`, `.profile-row`, `.rate`) só ajustam o
  que é específico (ex.: `.rate` = tile fixo 64px, `.current-btn` =
  `--btn-h - 6px`). Em `max-height: 740px`, `--btn-h` vira 30px e os
  demais derivam.

## Limitações / próximos passos

1. Remapeamento de botões e macros: registros (`0x82 + 4*slot` por perfil,
   macros `0x478 + 200*slot`) ainda não validados neste firmware.
2. DPI limitado à tabela do fabricante: 100–16000 passo 100; 16000–32000 passo 200.
   DPI intermediário exigiria testar codes crus e medir o deslocamento real.
3. Sliders de aceleração/pointer speed/scroll/doubleclick do software oficial
   não foram validados no protocolo — não implementados.
