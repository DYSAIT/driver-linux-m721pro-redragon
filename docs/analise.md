# Análise do projeto — Redragon M721-Pro (Linux / Rust + Tauri 2)

Escopo: leitura de `docs/README.md`, `docs/01..06*.md`, `CHANGELOG.md` e `ui/index.html` (734 linhas). Este recorte do projeto contém apenas `docs/`, `ui/` e `CHANGELOG.md`; `src-tauri/` e `scripts/` citados na documentação não estão presentes, então o backend foi avaliado só pelo que a documentação afirma. A UI foi analisada estaticamente (sem executar nem renderizar).

## 1. Resumo do que o app faz

- **Alvo**: mouse Redragon M721-Pro "Lonewolf2" (`04d9:fc5c`, chip Holtek), 3 interfaces HID (mouse, teclado/macro, vendor), todas em `hid-generic`.
- **Backend**: Rust com Tauri 2, acesso direto a `/dev/hidraw*` via `libc::ioctl` (sem hidapi/libusb); protocolo vendor Holtek (sessão `F5 00/F5 01`, leitura `F2`, escrita `F3`, commit `F1`) serializado por mutex global; comandos expostos: `discover`, `control_info`, `read_state`, `read_active`, `apply_profile`, `activate_profile`, `apply_stage_color`, `set_stage_color`, `list/save/load_profile`, `list/save_led_mode`, `open_url`. CLI de diagnóstico `probe`.
- **Recursos**: leitura e escrita dos 5 perfis do firmware (DPI em 5 estágios via tabela de 238 códigos do sensor 0xD07, polling 125–1000 Hz, LEDs com 8 efeitos/cor/velocidade/brilho 0–3), ativação de perfil, presets locais em `~/.config/m721pro/profiles/*.json`, modos de LED personalizados em `led_modes.json`, cor indicadora por estágio de DPI (estágio 1 personalizável; 2–5 fixos; reaplicada no LED quando o firmware restaura a cor antiga).
- **Frontend**: HTML/CSS/JS estático em `ui/index.html`, sem bundler, usando `window.__TAURI__.core.invoke`; polling de 1 s (`read_active`, 3 leituras HID) pausado durante edição suja, janela oculta ou operação em andamento.
- **Limitações conhecidas**: remapeamento de botões/macros não validado no firmware; só estágio 1 de DPI tem cor personalizável; DPI restrito à tabela do fabricante; aceleração/scroll não implementados; `open_url` depende de `xdg-open`.

## 2. Análise de UI/UX — `ui/index.html`

### Estrutura
- Documento único com CSS inline e JS vanilla; `lang="pt-BR"`, `color-scheme: dark`, viewport configurado.
- Layout: header (título centralizado + grupo status com botão `i`, dot e texto) → `nav.tabs` (5 abas) → grade `.layout` (aside `.visual` com `mousetop.png` + 9 marcadores numerados | `.panel` rolável com o conteúdo da aba) → `.profile-row` (Perfis 1–5) → `.footer` fixo (`Ler do mouse`, `Usar perfil no mouse`, `Aplicar`) → `<dialog id="infoModal">`.
- Renderização imperativa: `render()` reconstrói o `#view` inteiro via `innerHTML` a cada interação; listeners são reanexados em `bind()`/`bindDpi()`/etc.
- **Abas**:
  - *DPI*: presets FPS (800) / Geral (1600) que aplicam direto no mouse; 5 estágios com switch, slider + campo numérico sincronizados (ajusta para o DPI mais próximo), botão "Atual", color picker no estágio 1 e swatches fixos nos demais.
  - *LEDs*: grade de efeitos, modos personalizados, salvar modo, cor (desabilitada em efeitos sem cor), velocidade 0–8 (desabilitada sem velocidade), brilho 0–3 segmentado.
  - *Polling*: 4 cartões (125/250/500/1000 Hz).
  - *Presets*: salvar, listar, "Atualizar" (sobrescreve) e "Carregar".
  - *Botões*: lista somente-leitura dos 9 botões físicos; remapeamento pendente.
- Tema preto/vermelho: tokens em `:root` (`--bg #070708`, `--panel #101012`, `--red #e1262d` etc.), `color-scheme: dark`, tipografia `system-ui`, botões padronizados por `--btn-h/--btn-px/--btn-fs`. Coerente com a estética gamer da marca; padrão de gradiente vermelho em aba ativa e botão primário é aceitável no contexto.
- Responsividade: breakpoints em 860px (oculta `.visual`, empilha layout), 820px (abas 3 colunas), 600px (abas/rodapé/campos), 380px (abas 2 colunas) e `max-height: 740px` (compacta alturas).
- **Inconsistências visuais/estruturais**:
  - CSS morto: `.logo` no header não existe no HTML (removido no changelog); `.marker.left .nm` nunca é usada (só `up` e `right`).
  - `uiButtons()` gera `<li>` dentro de `<div class="btn-list">` sem `<ul>` — HTML inválido.
  - Docs desatualizadas: `docs/05` fala em `max-width 1500px` (CSS usa 1700px) e lista `ui/logo.png`, que não existe (`ui/` só tem `index.html` e `mousetop.png`); o modal de informações omite `docs/05-arquitetura-rust-gui.md` na lista de docs locais.
  - `h2` da aba DPI usa `style="margin:0"` inline, enquanto as outras abas usam a regra padrão.
  - Em `max-width: 600px`, as regras de header repetem as de 860px; `.tabs` com 5 itens em grade de 3 colunas deixa buracos na segunda linha (e 5 itens em 2 colunas deixa o último sozinho).
  - `.visual` some inteiro abaixo de 860px, perdendo o mapa visual dos botões justamente em janelas estreitas.

### Acessibilidade
- Sem estilos de `:focus-visible`; o outline padrão funciona em `<button>`, mas o `<input type="checkbox">` do switch tem `opacity:0; width:0; height:0` — foco de teclado invisível, e o switch não tem nome acessível (só `title` no `<label>`).
- Sliders e campos numéricos de DPI, cor/velocidade de LED e campo de nome de preset/modo sem `<label>` associado ou `aria-label`; leitores de tela anunciam apenas o tipo do controle.
- Abas sem `role="tab"`/`aria-selected`/`aria-controls`; mensagens (`#status`, `.msg`) sem `aria-live`, então "conectado/desconectado" e confirmações de salvar/aplicar não são anunciadas.
- Contraste: texto `--muted #9a9aa2` sobre `--panel #101012` ≈ 6,8:1 (OK); `--red #e1262d` sobre painel ≈ 4,1:1 — abaixo de 4,5:1 para texto normal, usado em `h2` (13px), nomes de estágio e título do modal (16px); branco sobre o gradiente vermelho está OK; `button:disabled` com `opacity:.4` derruba o contraste de texto.
- Tamanhos: corpo 14px; muitos rótulos em 11–12,5px e labels dos marcadores do mouse em 9,5px — abaixo dos 16px recomendados para texto de corpo/acessível, relevante em telas 4K ou escala pequena.
- Fechar modal por Esc/backdrop funciona nativamente; links do modal têm `target="_blank" rel="noopener"` e passam por `open_url` com validação de protocolo.
- Imagem do mouse tem `alt`; ícone `i` tem `aria-label`; dot de status é decorativo mas não tem `aria-hidden` (inofensivo pois há texto ao lado).
- Sem suporte a `prefers-reduced-motion` (transições são curtas, impacto baixo).

### Interação e estado
- Política de preservação de rascunho: edições locais viram `draft`; polling pausa em `isDirty()`; trocas físicas atualizam indicadores sem sobrescrever edição não aplicada; cor do estágio é reaplicada quando diverge. Boa separação visual entre estado do mouse e rascunho.
- `render()` via `innerHTML` re-extrai a árvore em praticamente todo clique (brilho, modo, velocidade, abas, perfil): perde foco de teclado, posição de scroll do `.panel` e estado de controles abertos; é a causa mais provável de "pulos" na interface.
- `activateProfile()`: se `activate_profile` grava o perfil mas `apply_stage_color` falha, a UI mostra erro e não relê o estado — fica dessincronizada até o próximo ciclo de polling.
- `setInterval` de 1 s não pausa quando `msg` está visível e há `render()` concorrente; `msg = null` dentro de `syncFromMouse` pode apagar uma mensagem de sucesso do usuário logo após aparecer.
- Seletor de cor do LED grava `station1` via `rememberStage1` apenas em `change`/seleção de modo; `persistLedMode` chama `render()` a cada mudança de LED, reforçando o problema de scroll/foco.

## 3. Problemas, riscos e sugestões priorizadas

| Prioridade | Tipo | Item | Sugestão |
|---|---|---|---|
| **P1** | A11y | Switch de DPI sem nome acessível e sem foco visível | Adicionar `aria-label="Estágio N ativo"` no checkbox e `:focus-visible` real (ex.: `outline` no `span` via `input:focus-visible + span`) |
| **P1** | A11y | Controles sem rótulo (sliders/numéricos/cor) e abas sem semântica de tab | Associar `<label for>`/`aria-label`; usar `role="tablist"/"tab"/"tabpanel"` + `aria-selected`; `aria-live="polite"` em `#status` e `.msg` |
| **P1** | Correção | `activateProfile` deixa UI dessincronizada se `apply_stage_color` falhar | Em `catch`, chamar `read_state`/`loadState` e renderizar; avisar que o perfil foi ativado mas a cor do estágio não |
| **P1** | Layout | `.mouse-wrap` pode ficar mais largo que a imagem quando a altura limita o `img` → marcadores desalinhados | Dimensionar `.mouse-wrap` pela proporção real da imagem (ou `width:fit-content`/`aspect-ratio`) |
| **P2** | UX | `render()` por `innerHTML` reseta scroll/foco a cada clique | Atualizar só os nós afetados (ou preservar `panel.scrollTop` e foco antes/depois do render) |
| **P2** | A11y | `--red` em texto pequeno ≈ 4,1:1 e `opacity:.4` em disabled | Clarear o vermelho de texto (ex.: `#f04a50`) ou usar `--red` só em elementos grandes/ícones; manter contraste em `:disabled` |
| **P2** | Layout | `.footer` fixo com wrap em telas estreitas pode cobrir `.profile-row` (padding inferior fixo 56/64px) | Calcular padding inferior conforme altura real do footer (`ResizeObserver`) ou torná-lo sticky no fluxo |
| **P2** | Responsivo | `.visual` some abaixo de 860px; 5 abas em grade de 3/2 colunas gera buracos | Manter miniatura/mapa compacto acima do painel; usar `flex-wrap` ou `auto-fit` nas abas |
| **P2** | HTML | `<li>` sem `<ul>` na aba Botões | Trocar container por `<ul class="btn-list">` |
| **P3** | Doc | `docs/05` desatualizada (`max-width 1500px`, `ui/logo.png`); modal omite `docs/05` | Atualizar doc e lista do modal; remover CSS morto `.logo` e `.marker.left .nm` |
| **P3** | UX | Mensagem de sucesso apagada pelo polling (`msg = null` em `syncFromMouse`) | Não zerar `msg` no polling; limpar só em ação do usuário ou timeout |
| **P3** | A11y | Texto pequeno (9,5–12,5px) | Elevar mínimo para 12–13px em rótulos e 14–16px em corpo; revisar labels dos marcadores |
| **P3** | Segurança/robustez | `open_url` aceita qualquer `http(s)` vindo de `<a href>` do modal (hoje fixos no HTML) | Manter validação; se links virarem dinâmicos, restringir a host allowlist |
| **P3** | Build | Este recorte não contém `src-tauri/`/`scripts/`, impossível validar backend, udev e escrita no firmware | Conferir no repositório completo antes de publicar; testes de regressão de protocolo (`probe state` antes/depois) |

### Pontos positivos
- Separação clara entre perfil do mouse (firmware) e preset (arquivo local), com gravação atômica e validação de nomes no backend (documentado).
- Protocolo encapsulado com sessão F5 sempre fechada e mutex para evitar disputa entre polling e "Aplicar".
- UI sem dependências externas, tokens CSS centralizados, tema coerente e polling econômico (3 leituras HID por ciclo).
- Documentação técnica de hardware/HID/protocolo rica e rastreável.

### Omite-se desta análise
- Execução real do app, testes de escrita no mouse e verificação visual em WebKitGTK (não solicitados/não disponíveis neste recorte).
- Revisão linha a linha do Rust (`src-tauri/`) e da regra udev (`scripts/`), ausentes neste diretório.
