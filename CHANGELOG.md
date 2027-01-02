# Changelog

Todas as mudanças notáveis deste projeto são documentadas neste arquivo.

O formato segue [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e o versionamento segue [Semantic Versioning](https://semver.org/lang/pt-BR/).

## [0.3.5] - 2027-01-02

### Corrigido

- `packaging/arch/` usa a cópia sincronizada de `70-redragon-m721pro.rules`
  (antes ficava a `99-` antiga, quebrando o `makepkg` pelo código da tag).

## [0.3.4] - 2027-01-02

### Corrigido

- Regra udev renomeada de `99-` para `70-redragon-m721pro.rules` (a tag
  `uaccess` é processada por `70-uaccess.rules`/`73-seat-late.rules`); o
  `install.sh` remove a regra antiga `99-`.
- Regra udev libera apenas o hidraw; removida a linha `SUBSYSTEM=="input"`.
- Opção de sincronização de cor desligada também é respeitada ao ler o estado
  (`loadState`) e ao ativar perfil (`activateProfile`).
- Aplicar perfil com estágio 1 ativo grava a cor em `stage_colors.json`, para
  preset não perder a cor na próxima leitura.

## [0.3.3] - 2027-01-02

### Corrigido

- Atualização automática também substitui o ícone instalado
  (`~/.local/share/icons/hicolor/128x128/apps/m721pro.png`) pelo do tarball.

## [0.3.2] - 2027-01-02

### Corrigido

- Ícone do app (`icon.png`/`m721pro.png`) com cantos e laterais transparentes,
  sem o fundo escuro quadrado no menu/dock.

## [0.3.1] - 2027-01-02

### Corrigido

- CSP libera `style-src-attr 'unsafe-inline'` para as cores inline (swatches
  dos estágios de DPI 2–5 e marcadores), bloqueadas pela política anterior.

## [0.3.0] - 2027-01-02

### Adicionado

- `install.sh` no tarball (binário em `~/.local/bin`, ícone, `.desktop` e
  regra udev), como a documentação já prometia.
- CI (`ci.yml`) rodando `cargo test` e `cargo clippy` em push e pull request.
- Opção no LED para desligar a regravação automática da cor do estágio quando
  o DPI muda no mouse.

### Corrigido

- Valores lidos desconhecidos (DPI, polling, modo de LED) preservam o código
  original em vez de virarem 0/vazio e bloquearem o "Aplicar".
- Estágio de DPI ativo não pode ficar desligado: desmarcar pula para outro
  estágio ativo e o backend valida.
- Seletor de cor desabilitado com explicação quando o estágio ativo é 2–5
  (usam cor fixa do firmware).
- Pasta temporária da atualização criada com nome aleatório e modo `0700`.
- CSP restritiva no lugar de `csp: null`.
- Presets FPS/Geral viram rascunho até clicar em "Aplicar".

## [0.2.11] - 2027-01-02

### Corrigido

- Aviso de nova versão só aparece quando a release tem o tarball com
  `sha256` — botão único **Atualizar e reiniciar**; removido o fallback
  **Baixar** que abria a página da release.
- Checagem de atualização refeita ao abrir o modal de informações.

### Alterado

- Guia de atualização do app atualizado para o novo comportamento.

## [0.2.10] - 2027-01-02

### Alterado

- `.gitignore` ignora artefatos de build do `makepkg` (pacote Arch).

## [0.2.9] - 2027-01-02

### Adicionado

- Guia de atualização do app em `docs/usuario/atualizacao-do-app.md`, com
  captura do modal de atualização.

### Alterado

- Instalação e downloads unificados em `docs/usuario/instalacao.md` (página
  `downloads.md` removida).
- Home do site, `mkdocs.yml` e páginas relacionadas ajustados para os novos
  caminhos.

## [0.2.8] - 2027-01-02

### Adicionado

- Guia do usuário em `docs/usuario/`: visão geral, instalação, downloads,
  compatibilidade, solução de problemas, FAQ e roadmap.
- Páginas `docs/projeto/contribuindo.md` e `docs/projeto/changelog.md`.
- Home do site orientada ao usuário (download, screenshot, recursos e
  compatibilidade).
- Novas capturas de tela da interface `v0.2.7` (5 abas e modal).

### Alterado

- Documentação organizada em pastas: `usuario/`, `tecnico/`, `interface/` e
  `projeto/`.
- Guia do usuário sem instruções manuais de udev (pacote/`install.sh` já
  configuram a permissão).
- `scripts/release.sh` sincroniza `CHANGELOG.md` em `docs/projeto/changelog.md`.

## [0.2.7] - 2027-01-02

### Alterado

- Aviso de nova versão saiu do topo da janela: agora aparece como indicador
  no botão de informações e como faixa discreta dentro do modal.

## [0.2.6] - 2027-01-02

### Adicionado

- Verificação de nova versão no GitHub Releases ao abrir o app, com banner
  "Nova versão disponível" e botão de download.
- Auto-atualização do binário instalado manualmente (`~/.local/bin/m721pro`):
  baixa o tarball da release, confere o sha256, substitui o binário
  atomicamente e reinicia o app.

## [0.2.5] - 2027-01-02

### Adicionado

- Pacote `.deb` no workflow `linux-bundles.yml`.
- Regra udev embutida nos pacotes DEB, RPM e AppImage, com script
  pós-instalação/remoção que recarrega o udev.
- Aviso de projeto independente (sem vínculo com Redragon/Holtek) e de uso
  "como está" na home e no `README.md`.

### Alterado

- Regra udev usa `TAG+="uaccess"` em vez de usuário fixo.
- Removidos caminhos/usuário locais da documentação e scripts.
- Sidebar do site sem o link redundante "Site de documentação".

## [0.2.4] - 2027-01-02

### Corrigido

- `packaging/arch/PKGBUILD` acompanha a versão da release (`pkgver` e sha256
  atualizados); `scripts/release.sh` passa a bumpar `pkgver` no commit de
  release.
- Workflow `linux-bundles.yml` também gera e anexa o tarball
  `m721pro-v<versao>-linux-x86_64.tar.gz` ao release.

## [0.2.3] - 2027-01-02

### Adicionado

- Workflow `linux-bundles.yml`: gera pacotes RPM e AppImage com o Tauri
  bundler no release e anexa ao GitHub Release.
- `packaging/arch/PKGBUILD` e regra udev genérica (`TAG+="uaccess"`) para o
  pacote Arch `m721pro`.

## [0.2.2] - 2027-01-02

### Alterado

- Modal de informações agora exibe a versão do app (comando Tauri
  `app_version` lendo `CARGO_PKG_VERSION`).
- Header: pill de status e botão de informações com 32 px de altura.
- Outline de foco só aparece na navegação por teclado (cliques de mouse não
  deixam mais a borda vermelha presa).
- Botão de fechar do modal com hover vermelho.
- `CLAUDE.md`: regra de atualizar a versão do app a cada release.

## [0.2.1] - 2027-01-02

### Adicionado

- `README.md` na raiz com recursos, capturas de tela, como rodar, arquivos
  locais e links para a documentação e licença.

### Corrigido

- Workflow de deploy do GitHub Pages (`actions/deploy-pages` com SHA completo
  de 40 caracteres).

## [0.2.0] - 2027-01-02

### Adicionado

- Nova interface seguindo os mocks de `docs/mkp/`: tema escuro com tokens do
  design system, 5 abas com ícones SVG inline, card de telemetria por aba,
  galeria de efeitos LED, cartões de polling com latência, presets com caminho
  do arquivo e lista de botões com função (somente leitura).
- Modal de informações compacto com especificações, achados de hardware do
  mapeamento, protocolo, referências externas, código-fonte e licença.
- `LICENSE` (MIT) e metadado `license = "MIT"` no `Cargo.toml`.
- Site de documentação em MkDocs com tema claro/escuro, home, busca, TOC,
  copiar código, `llms.txt`, lightbox das capturas e deploy em GitHub Pages.
- Capturas de tela renomeadas e documentadas em `docs/screenshots/`.

### Alterado

- Mensagens de status/aplicação agora aparecem em `<dialog>` centralizado e
  fecham automaticamente após 3 s.
- `docs/overview.md` reescrita focada no produto: recursos, telas, uso,
  requisitos, arquivos locais e licença.
- `docs/ds.md` atualizado com os componentes reais implementados em
  `ui/index.html`.
- `docs/05-arquitetura-rust-gui.md` atualizado com a nova UI, responsividade e
  estrutura de documentação.
- Links de protocolo em `docs/04-protocolo-vendor.md` apontando para o GitHub.

## [0.2.0-alpha.3] - 2027-01-01

### Alterado

- Fluxo de release: push só depois de autorização explícita do usuário;
  `/release` pergunta antes e, autorizado, faz o push e publica a release no
  GitHub na mesma execução.

## [0.2.0-alpha.2] - 2027-01-01

### Corrigido

- Conta-gotas do seletor de cor no Plasma 6/Wayland: GTK passa a usar o
  portal (`GTK_USE_PORTAL=1` e `Screenshot.PickColor`) em vez do serviço
  `org.kde.kwin.ColorPicker`, inexistente no Plasma 6.

## [0.2.0-alpha.1] - 2027-01-01

### Adicionado

- Cor indicadora por estágio de DPI: estágio 1 personalizável (color picker,
  salvo em `~/.config/m721pro/stage_colors.json`), estágios 2–5 fixos (azul,
  verde, roxo, amarelo); app regrava a cor do estágio ativo no LED do perfil,
  inclusive após troca física no mouse.
- Modos de LED personalizados salvos em `~/.config/m721pro/led_modes.json`
  (salvar, selecionar e editar o modo selecionado).
- Leitura leve `read_active` (3 leituras HID) para polling de 1 s, com pausa
  durante edição não aplicada, janela oculta ou operação em andamento.
- Modal de informações do hardware no cabeçalho (ícone `i`) com specs USB/HID,
  protocolo/firmware, referências clicáveis via `open_url` (`xdg-open`) e docs
  locais.
- Ícone do dragão no título e na dock (Linux/Wayland): `bundle.icon` em
  `tauri.conf.json`, desktop entry `m721pro.desktop` e ícone `m721pro.png`.

### Alterado

- Cabeçalho da UI: removido logo à esquerda; título "M721-PRO / GAMING MOUSE"
  centralizado de verdade e status à direita em posição absoluta.
- Sessões F5 no hidraw serializadas por mutex (`DEV_LOCK`).
- Documentação atualizada: arquitetura, protocolo, execução/ícone/dock e
  referências.

### Corrigido

- Links externos do modal de informações não abriam no navegador.

## [0.1.2] - 2027-01-01

### Corrigido

- URLs do repositório nos links de comparação das versões 0.1.0 e 0.1.1.

## [0.1.1] - 2027-01-01

### Alterado

- Comando `/release` decide a versão SemVer e executa o fluxo completo de
  release (CHANGELOG, commit, tag e sincronização das branches).
- Fluxo de branches documentado em `CLAUDE.md`: implementação sempre em
  `develop`; `master` só recebe merge de `develop` na release e as duas
  ficam sincronizadas.

## [0.1.0] - 2027-01-01

### Adicionado

- Driver Linux em Rust para o mouse Redragon M721-Pro (`04d9:fc5c`, chip
  Holtek): descoberta do dispositivo, leitura e escrita de perfis (5 perfis).
- Protocolo vendor documentado: DPI (5 estágios, tabela de 238 códigos),
  polling rate (125/250/500/1000 Hz) e LEDs (8 efeitos, cor, velocidade,
  brilho) com sequência de commit.
- GUI Tauri 2 em `ui/index.html`: abas DPI, LEDs, Polling, Perfis e Botões,
  visualização do mouse com 9 marcadores de botões, presets FPS/Geral,
  barra de perfis 1–5 e rodapé com Ler do mouse / Usar perfil / Aplicar.
- Perfis salvos localmente em `~/.config/m721pro/profiles/*.json` com
  salvar, carregar e sobrescrever (Atualizar).
- Binário de diagnóstico `probe`: estado decodificado, stream de input e
  `led R G B` para alterar a cor do perfil ativo.
- Documentação técnica em `docs/`: hardware USB, descritores HID, mapeamento
  Linux (hidraw/input), protocolo vendor, arquitetura Rust/GUI e probing ao
  vivo.
- Regra udev para acesso sem root ao hidraw do mouse.
- Script `scripts/release.sh` para releases SemVer (bump, commit e tag `vX.Y.Z`).

[0.3.5]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.3.5
[0.3.4]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.3.4
[0.3.3]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.3.3
[0.3.2]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.3.2
[0.3.1]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.3.1
[0.3.0]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.3.0
[0.2.11]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.11
[0.2.10]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.10
[0.2.9]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.9
[0.2.8]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.8
[0.2.7]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.7
[0.2.6]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.6
[0.2.5]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.5
[0.2.4]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.4
[0.2.3]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.3
[0.2.2]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.2
[0.2.1]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.1
[0.2.0]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.0
[0.2.0-alpha.3]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.0-alpha.3
[0.2.0-alpha.2]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.0-alpha.2
[0.2.0-alpha.1]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.0-alpha.1
[0.1.2]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.1.2
[0.1.1]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.1.1
[0.1.0]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.1.0
