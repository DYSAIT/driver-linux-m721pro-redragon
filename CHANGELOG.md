# Changelog

Todas as mudanças notáveis deste projeto são documentadas neste arquivo.

O formato segue [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e o versionamento segue [Semantic Versioning](https://semver.org/lang/pt-BR/).

## [Não lançado]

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

[0.2.0-alpha.3]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.0-alpha.3
[0.2.0-alpha.2]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.0-alpha.2
[0.2.0-alpha.1]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.2.0-alpha.1
[0.1.2]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.1.2
[0.1.1]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.1.1
[0.1.0]: https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/tag/v0.1.0
