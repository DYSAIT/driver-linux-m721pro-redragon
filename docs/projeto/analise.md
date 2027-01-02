# Análise do projeto

Avaliação do estado atual do aplicativo e da documentação em 2027-01-02,
cobrindo `src-tauri/`, `ui/`, `scripts/`, `docs/`, `mkdocs.yml` e o workflow de
publicação.

## Resumo do produto

- **Alvo**: mouse Redragon M721-Pro "Lonewolf2" (`04d9:fc5c`, chip Holtek), 3
  interfaces HID (mouse, teclado/macro, vendor) em `hid-generic`.
- **Backend**: Rust + Tauri 2 com acesso direto a `/dev/hidraw*` via
  `libc::ioctl` (sem hidapi/libusb). Protocolo Holtek (`F5` sessão, `F2`
  leitura, `F3` escrita, `F1` commit) serializado por mutex global.
- **Comandos Tauri**: `discover`, `control_info`, `read_state`, `read_active`,
  `apply_profile`, `activate_profile`, `apply_stage_color`, `set_stage_color`,
  listagem/salvamento/carga de presets e modos LED, `open_url`.
- **Diagnóstico**: binário `probe` com modos raw, state e stream.
- **Frontend**: `ui/index.html` único, HTML/CSS/JS inline, sem bundler, usando
  `window.__TAURI__.core.invoke`.
- **Documentação**: site MkDocs com home, visão geral do produto, docs
  técnicos, design system, capturas e `llms.txt`.

## Recursos entregues

- 5 perfis onboard com leitura, gravação e ativação no mouse.
- DPI com 5 estágios por perfil, slider + campo numérico sincronizados, faixa
  100–32.000 DPI e presets rápidos FPS/Geral.
- Polling rate 125/250/500/1000 Hz com latência exibida.
- LEDs com 8 efeitos, cor, velocidade 0–8, brilho 0–3 e modos personalizados.
- Cores indicadoras por estágio de DPI, com estágio 1 personalizável e
  restauração da cor do estágio ativo no LED do perfil.
- Presets locais em `~/.config/m721pro/profiles/*.json`.
- Sincronização com o hardware via polling leve de 1 s (`read_active`),
  pausado durante edição não aplicada, janela oculta ou operação em andamento.
- Modal de informações com especificações, achados de hardware, protocolo,
  referências externas e licença MIT.
- Mensagens em diálogo centralizado com fechamento automático em 3 s.

## Pontos fortes

- Protocolo encapsulado com sessão F5 sempre fechada e mutex para evitar
  disputa entre polling e gravação.
- Gravação atômica de arquivos de configuração (`.tmp` + `rename`) e validação
  de nomes de presets/modos.
- Separação clara entre perfis do firmware e presets locais.
- Interface sem dependências externas, tokens CSS centralizados e ícones SVG
  inline.
- Documentação rastreável do hardware ao protocolo, com prints atualizados e
  site publicável em Markdown/MkDocs.
- Acessibilidade básica presente: `aria-label` em controles, `aria-live` no
  status, foco visível, diálogos nativos e suporte a teclado nos controles.

## Limitações e riscos

| Item | Situação | Próximo passo |
|---|---|---|
| Remapeamento de botões/macros | Somente leitura; registros do firmware não validados | Validar leitura/escrita no hardware antes de expor edição |
| Cores de estágio DPI | Só o estágio 1 é personalizável; firmware não guarda cor por estágio | Manter reaplicação da cor esperada após trocas físicas |
| Faixa de DPI | Limitada à tabela de 238 códigos do sensor 0xD07 | Validar códigos fora da grade com medição real |
| Aceleração/scroll/doubleclick | Não implementados | Investigar registros no protocolo oficial |
| Renderização por `innerHTML` | Pode perder foco/scroll em rerender; há mitigação com `pendingFocus` | Atualizar apenas os nós afetados se surgirem problemas |
| Layout estreito | Card do mouse é ocultado abaixo de 900 px | Avaliar miniatura compacta do mouse em telas pequenas |
| `open_url` | Depende de `xdg-open` no PATH | Manter validação `http`/`https` |
| Site de documentação | Deploy ocorre em push na `master` | Conferir Pages configurado para GitHub Actions |

## Validação atual

- Build do backend e do `probe` em Rust com `cargo build`.
- Interface validada em Chromium headless com mock de `__TAURI__`: 5 abas,
  troca de perfil/estágio, LED, polling, presets, modal de informações,
  mensagens com auto-fechamento e ausência de erros JavaScript.
- Documentação validada com `mkdocs build --strict` sem warnings.
- Leitura/escrita real no hardware não é executada em testes automáticos;
  mudanças de protocolo exigem `probe state` antes/depois no mouse físico.
