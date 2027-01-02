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
  Cargo.toml                 default-run = "m721pro"; license = "MIT"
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
  index.html                 GUI completa (HTML + CSS + JS inline, tema escuro)
  logo.png, mousetop.png     imagens da interface
scripts/
  70-redragon-m721pro.rules  udev: so hidraw do 04d9:fc5c via TAG uaccess
   release.sh                 bump SemVer, commit e tag anotada
docs/
  index.md                   home do site (MkDocs)
  usuario/                   guia do usuario (visao geral, instalacao e downloads,
                             atualizacao do app, compatibilidade, troubleshooting, FAQ, roadmap)
  tecnico/                   hardware, HID, input, protocolo, arquitetura, probing
  interface/ds.md            design system e componentes reais da UI
  projeto/                   contribuindo, changelog, analise, site de docs
  stylesheets/, javascripts/ tema e interacoes do site
  screenshots/               capturas da UI e do modal (tela-*.png, modal-*.png)
  mkp/                       referencias visuais (fora do build do site)
mkdocs.yml                   configuracao do site de documentacao
requirements-docs.txt        versao fixada do MkDocs
hooks/llms.py                gera llms.txt e llms-full.txt no build
.github/workflows/pages.yml  build strict e deploy no GitHub Pages
LICENSE                      MIT License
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
| `apply_profile(profile, settings)` | Valida (5 estágios, ao menos um ativo, estágio ativo ligado), grava DPI + polling + LED do perfil, envia sequência de commit e devolve estado relido. Valores desconhecidos reusam o código original (`DpiStage.raw`, `ProfileSettings.polling_raw`, `Led.raw`). Força a cor padrão do estágio no LED quando `active_stage >= 1`. |
| `activate_profile(profile)` | Troca o perfil ativo no mouse (registro `0x2C`) + commit. |
| `apply_stage_color()` | Regrava no LED do perfil ativo a cor do estágio de DPI ativo (personalizada no 1, padrão nos demais) + commit; devolve estado relido. |
| `set_stage_color(stage, color)` | Salva a cor de estágio em `~/.config/m721pro/stage_colors.json` (atômico); aceita só `stage == 0`, senão erro. |
| `list_profiles()` / `save_profile(name, s)` / `load_profile(name)` | Presets locais em `~/.config/m721pro/profiles/<nome>.json` (nome `[A-Za-z0-9_-]`). Gravação atômica: arquivo `.{nome}.json.tmp` + `rename`, para não corromper o JSON em queda no meio da escrita. |
| `list_led_modes()` / `save_led_mode(name, led)` | Modos de LED personalizados em `~/.config/m721pro/led_modes.json` (nome vazio ou modo inválido gera erro; mesmo nome sobrescreve; gravação atômica). |
| `open_url(url)` | Valida `http://`/`https://` e abre no navegador padrão via `xdg-open` (usado pelos links do modal de informações). |

### Segurança local e da atualização

- `install_binary_update` baixa o tarball em pasta temporária própria criada
  com nome aleatório (`/dev/urandom`) e modo `0700`.
- CSP restritiva no `tauri.conf.json`: `default-src 'self'`, `connect-src 'self'
  ipc: http://ipc.localhost https://api.github.com`, `img-src 'self' data:`,
  `style-src`/`script-src` com `'unsafe-inline'` (UI em arquivo único).
- O `sha256` do tarball vem da API do GitHub, a mesma origem do download; os
  artefatos não são assinados (ver Limitações).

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

Tema escuro com tokens de `docs/mkp/` e `docs/interface/ds.md` (fundo `#0D0E11`,
superfícies `#16181D`/`#1C1F26`, acento `#E4293E`, fonte Instrument Sans),
layout em duas colunas (max-width 1200px, altura flexível). Capturas em
`docs/screenshots/`.

- Header: ícone do mouse, "M721-PRO / GAMING MOUSE" + "Redragon Hardware
  Utility", pill "Conectado" com bolinha de status e botão `i` (modal de
  informações).
- Abas em container: **DPI · LEDs · Polling · Presets · Botões**, com ícones
  SVG inline.
- Card esquerdo "Mapeamento de Botões": badge `USB · NHz`, `mousetop.png` com
  marcadores numerados e nomes (1 Left click, 2 Right click, 3 Middle,
  4 Forward, 5 Backward, 6 Fire, 7 DPI +, 8 DPI -, 9 LED mode) e telemetria
  por aba: DPI atual / Modo LED atual / Taxa atual / Presets locais /
  Controles.
- **DPI**: presets FPS (800) / Geral (1600) preenchem o rascunho (grava só
  no "Aplicar"); desmarcar o estágio ativo pula para outro ativo (o backend
  recusa estágio ativo desligado); estágios com DPI desconhecido mostram o
  código lido e mantêm `raw` até o usuário escolher um valor; 5 estágios em
  linhas com switch, dot de cor (estágio 1 = color picker "Personalizado";
  2–5 fixos azul/verde/roxo/amarelo), slider + campo numérico sincronizados
  (valor fora da grade ajusta para o DPI suportado mais próximo), botão
  "Atual" e caixa de nota. Trocar o estágio ativo (aqui ou no botão físico)
  regrava a cor do estágio no LED do perfil.
- **LEDs**: grid 4×2 de efeitos com ícones; card "Personalizado" com chips de
  modos salvos (swatch + nome; selecionar aplica ao draft e edições no LED
  atualizam o modo selecionado) e salvar modo atual por nome; card de
  controles com cor (desabilitada em efeitos sem cor e quando o estágio ativo
  é 2–5, com nota explicando a cor fixa do firmware), velocidade 0–8
  (desabilitada sem velocidade), brilho 0–3 segmentado e caixa **Sincronização**
  (liga/desliga a regravação automática da cor do estágio; preferência em
  `localStorage["m721SyncColor"]`). Modo de LED desconhecido mostra o código
  lido e preserva `raw` ao aplicar. Escolher cor com o
  estágio 1 ativo no perfil ativo também salva a cor personalizada do estágio 1.
- **Polling**: 4 cartões (125/250/500/1000 Hz) com latência (`Hz · N ms`) e
  nota de rodapé; taxa lida desconhecida mostra o código e preserva
  `polling_raw` até escolher uma taxa.
- **Presets**: salvar o perfil editado como preset com nome; lista com ícone,
  nome e caminho `~/.config/m721pro/profiles/<nome>.json`, ações **Atualizar**
  (sobrescreve com o perfil atual) e **Carregar**; nota de rodapé.
- **Botões**: grid 2 colunas com os 9 botões físicos numerados e descrição
  (Padrão, Scroll, Lateral, Disparo rápido, Avançar DPI, Voltar DPI, Alternar
  efeito), badge "Somente leitura"; remapeamento pendente.
- Dock inferior: perfis do mouse 1–5 (bolinha verde = ativo no mouse; tooltip
  indica o slot no hardware) e ações **Ler do mouse · Usar perfil no mouse ·
  Aplicar**.
- Modal de informações (`<dialog id="infoModal">`, aberto pelo botão `i`):
  quando há release mais nova, o botão `i` ganha um ponto vermelho e o modal
  exibe a faixa `#updateBanner` com **Atualizar e reiniciar** (instala o
  tarball via `install_binary_update`); sem tarball+sha256 na release o aviso
  não aparece. A checagem roda ao abrir e ao abrir o modal.
  resumo compacto com specs, achados de hardware do mapeamento (ID USB,
  interfaces HID, protocolo, mapeamento), controle via `hidraw`/regra udev,
  limitação de remapeamento, referências externas clicáveis (abrem via
  `open_url`/`xdg-open`), link do código-fonte e `MIT License`. Fecha por
  `✕`, Esc ou clique no backdrop. Inclui link do repositório e da `MIT License`.
- Mensagens de status/aplicação aparecem como `<dialog>` centralizado e
  fecham automaticamente após 3 s.
- Auto-refresh de 1 s (`setInterval`), pausado quando `busy`, `polling`,
  `document.hidden` ou draft sujo (`isDirty`). A cada ciclo: `discover()` a
  cada 5 s ou quando desconectado; `syncFromMouse()` usa `read_active()` (3
  leituras HID) e só chama `apply_stage_color()`/`read_state()` quando o
  perfil/estágio/LED ativo diverge do estado conhecido. Se o LED divergir da
  cor esperada do estágio e a sincronização estiver ligada
  (`localStorage["m721SyncColor"]`), reaplica a cor. `loadState` e
  `activateProfile` só chamam `apply_stage_color` com a sincronização ligada;
  aplicar perfil com estágio 1 ativo e cor diferente grava `stage_colors.json`
  (`rememberStage1`), para o preset não perder a cor na próxima leitura. Se o draft tem edições não aplicadas,
  o draft é preservado e só os indicadores do dispositivo atualizam. Se o
  usuário estava vendo o perfil ativo e o mouse trocou de perfil, o editor
  segue o novo perfil ativo (quando não há draft sujo).
- Configuração/env: `~/.config/m721pro/profiles/*.json` (presets),
  `stage_colors.json` (cor do estágio 1; só 5 cores, estágios 2–5 ignorados na
  leitura), `led_modes.json` (modos de LED personalizados). Na primeira
  execução sem `stage_colors.json`, a UI usa a cor LED atual do perfil ativo
  como cor do estágio 1 e salva.
- Fontes de UI: `Wix Madefor Display` (títulos e valores), `Instrument Sans`
  (corpo/controles) e `Spline Sans Mono` (números tabulares), com fallbacks
  do sistema; ícones são SVG inline no mapa `ICONS`.
- Assets `ui/` embutidos no binário pelo Tauri (rebuild necessário após editar
  `ui/index.html` ou `tauri.conf.json`).
- Ícone/janela Linux: `bundle.icon: ["icons/icon.png"]` no `tauri.conf.json`;
  no Wayland o `app_id` é `m721pro` (não o identifier Tauri), então o desktop
  entry `~/.local/share/applications/m721pro.desktop` (`Icon=m721pro`) e o
  ícone `~/.local/share/icons/hicolor/128x128/apps/m721pro.png` fazem a dock
  do KDE casar o ícone do dragão.
- Botões herdam estilo base único (`button`: altura 34px, padding 14px, raio
  6px, fonte 12px) e variantes ajustam apenas o específico: `.primary`
  (vermelho), `.info-btn`, `.tabs button`, `.current-btn`, `.presets button`,
  `.effect`, `.seg button`, `.rate`, `.profile-row button`,
  `.footer-actions button`.
- Responsividade: `max-width: 900px` empilha o layout e oculta o card do mouse;
  `max-height: 760px` compacta paddings/gaps; `max-width: 600px` reduz abas,
  taxas e lista de botões; `max-width: 380px` deixa as abas em 2 colunas.
- Site de documentação em MkDocs: ver
  [07-site-documentacao.md](../projeto/07-site-documentacao.md).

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
6. Artefatos das releases não são assinados (GPG); a integridade depende do
   `sha256` informado pela API do GitHub.
