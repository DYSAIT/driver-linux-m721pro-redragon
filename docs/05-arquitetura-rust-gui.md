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
  tauri.conf.json            frontendDist = ../ui; janela 1200x820 central (min 420x520); bundle.icon
  capabilities/default.json  core:default
  icons/icon.png             icone do app (128x128) usado no titulo/dock e modal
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

Comandos que tocam `/dev/hidraw*` ou o disco rodam em
`tauri::async_runtime::spawn_blocking` (helper `blocking`) — o protocolo dorme
10 ms por frame e travaria a UI se rodasse na thread principal. `control_info`
é só memória e segue síncrono.

| Comando | Descrição |
|---|---|
| `discover()` | Varre `/sys/class/hidraw`, filtra `000004D9:0000FC5C`, devolve hidraws, descritores parseados e input devices. Usado para status conectado/desconectado. |
| `control_info()` | Modos de LED (id/label/uses_color/uses_speed), lista de DPI suportados, taxas de polling, número de perfis. |
| `read_state()` | Lê estado real do mouse (perfil ativo, 5 perfis com DPI/polling/LED) — 1 sessão F5 com 12 leituras. |
| `read_active()` | Leitura leve para polling: perfil ativo (`0x2C`), página do perfil (32 B) e LED do perfil (7 B) — 3 leituras HID; devolve `ActiveState { active_profile, active_stage, led }`. |
| `apply_profile(profile, settings)` | Grava DPI + polling + LED do perfil, envia sequência de commit e devolve estado relido. Força a cor padrão do estágio no LED quando `active_stage >= 1`. |
| `activate_profile(profile)` | Troca o perfil ativo no mouse (registro `0x2C`) + commit. |
| `apply_stage_color()` | Regrava no LED do perfil ativo a cor do estágio de DPI ativo (personalizada no 1, padrão nos demais) + commit; devolve estado relido. |
| `set_stage_color(stage, color)` | Salva a cor de estágio em `~/.config/m721pro/stage_colors.json` (atômico); aceita só `stage == 0`, senão erro. |
| `list_profiles()` / `save_profile(name, s)` / `load_profile(name)` | Presets locais em `~/.config/m721pro/profiles/<nome>.json` (nome `[A-Za-z0-9_-]`). Gravação atômica: arquivo `.{nome}.json.tmp` + `rename`, para não corromper o JSON em queda no meio da escrita. |
| `list_led_modes()` / `save_led_mode(name, led)` | Modos de LED personalizados em `~/.config/m721pro/led_modes.json` (nome vazio ou modo inválido gera erro; mesmo nome sobrescreve; gravação atômica). |
| `open_url(url)` | Valida `http://`/`https://` e abre no navegador padrão via `xdg-open` (usado pelos links do modal de informações). |

`protocol.rs` serializa sessões F5 no mesmo hidraw com `DEV_LOCK` (mutex), para
polling da UI e "Aplicar" não se sobreporem.

### Perfis do mouse vs presets

- **Perfil N (1–5)**: slot na memória do mouse (páginas `PROFILE_PAGES`).
  É o que o firmware usa em modo standalone; só existem 5. A barra 1–5 da UI
  edita esses slots; "Aplicar" grava LED + DPI + polling + commit no slot.
- **Preset**: arquivo JSON no PC (`~/.config/m721pro/profiles/`), quantidade
  livre. "Carregar" traz os valores para o editor; "Aplicar" grava num dos 5
  slots do mouse. Sobrescrever slot não cria slot novo.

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
- Cores de estágio de DPI: `STAGE_COLORS` (estágio 1 personalizável, 2–5
  fixos); `apply_stage_color()` regrava a cor do estágio ativo no LED do
  perfil; `apply_profile()` força a cor padrão quando `active_stage >= 1`.
  Detalhes em [04-protocolo-vendor.md](04-protocolo-vendor.md).
- Sessões F5 protegidas por `DEV_LOCK` (mutex global) dentro do processo.

## GUI atual (`ui/index.html`)

Estilo preto/vermelho inspirado no software Redragon Cobra, preenchendo a
janela (max-width 1500px, altura flexível):

- Header: "M721-PRO / GAMING MOUSE" centralizado (sem imagem de logo; ícone
  fica na barra de título/dock), botão `i` (modal de informações) e status
  conectado/desconectado à direita (posicionado absoluto para não deslocar o
  título).
- Abas: **DPI · LEDs · POLLING · PRESETS · BOTÕES**.
- Lateral: `mousetop.png` com marcadores numerados e nomes (1 Left click,
  2 Right click, 3 Middle, 4 Forward, 5 Backward, 6 Fire, 7 DPI +, 8 DPI -,
  9 LED mode).
- **DPI**: presets FPS (800) / Geral (1600) aplicam na hora; 5 estágios com
  switch liga/desliga, slider + campo numérico sincronizados (valor fora da
  grade ajusta para o DPI suportado mais próximo), botão "Atual". Estágio 1
  mostra color picker da cor personalizada e label "Estágio 1 · personalizado";
  estágios 2–5 mostram swatch fixo. Trocar o estágio ativo (aqui ou no botão
  físico) regrava a cor do estágio no LED do perfil.
- **LEDs**: tiles de efeito, modos personalizados (swatch + nome; selecionar
  aplica ao draft e edições no LED atualizam o modo selecionado), salvar modo
  atual por nome, cor (desabilitada em efeitos sem cor), velocidade 0–8
  (desabilitada sem velocidade), brilho 0–3 segmentado. Escolher cor com o
  estágio 1 ativo no perfil ativo também salva a cor personalizada do estágio 1.
- **Polling**: cartões 125/250/500/1000 Hz.
- **Presets**: salvar o perfil editado como preset com nome, listar,
  **Atualizar** (sobrescreve um preset com o perfil atual), carregar para a
  tela.
- **Botões**: lista dos 9 botões físicos; remapeamento pendente.
- Barra de perfis do mouse 1–5 (bolinha verde = ativo no mouse; tooltip
  indica o slot no hardware) e rodapé com
  **Ler do mouse · Usar perfil no mouse · Aplicar**.
- Modal de informações (`<dialog id="infoModal">`, aberto pelo botão `i` do
  header): identificação USB, 3 interfaces HID, protocolo/firmware, referências
  clicáveis (abrem via comando `open_url`/`xdg-open`) e docs locais. Fecha por
  "Fechar", Esc ou clique no backdrop.
- Auto-refresh de 1 s (`setInterval`), pausado quando `busy`, `polling`,
  `document.hidden` ou draft sujo (`isDirty`). A cada ciclo: `discover()` a
  cada 5 s ou quando desconectado; `syncFromMouse()` usa `read_active()` (3
  leituras HID) e só chama `apply_stage_color()`/`read_state()` quando o
  perfil/estágio/LED ativo diverge do estado conhecido. Se o LED divergir da
  cor esperada do estágio, reaplica a cor. Se o draft tem edições não aplicadas,
  o draft é preservado e só os indicadores do dispositivo atualizam. Se o
  usuário estava vendo o perfil ativo e o mouse trocou de perfil, o editor
  segue o novo perfil ativo (quando não há draft sujo).
- Configuração/env: `~/.config/m721pro/profiles/*.json` (presets),
  `stage_colors.json` (cor do estágio 1; só 5 cores, estágios 2–5 ignorados na
  leitura), `led_modes.json` (modos de LED personalizados). Na primeira
  execução sem `stage_colors.json`, a UI usa a cor LED atual do perfil ativo
  como cor do estágio 1 e salva.
- Tema preto/vermelho; assets `ui/` embutidos no binário pelo Tauri (rebuild
  necessário após editar `ui/index.html` ou `tauri.conf.json`).
- Ícone/janela Linux: `bundle.icon: ["icons/icon.png"]` no `tauri.conf.json`;
  no Wayland o `app_id` é `m721pro` (não o identifier Tauri), então o desktop
  entry `~/.local/share/applications/m721pro.desktop` (`Icon=m721pro`) e o
  ícone `~/.local/share/icons/hicolor/128x128/apps/m721pro.png` fazem a dock
  do KDE casar o ícone do dragão.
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
4. Cores de estágio de DPI: só o estágio 1 é personalizável; firmware do
   M721-Pro não tem registro de cor por estágio (pisca padrão e restaura a cor
   do perfil; app reaplica a cor esperada). Indicador de DPI no botão físico é
   fixo no firmware.
5. `open_url` depende de `xdg-open` no PATH (Linux desktop); URLs só
   `http`/`https`.
