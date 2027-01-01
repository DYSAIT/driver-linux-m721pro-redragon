# Redragon M721-Pro — documentação

Mapeamento e aplicativo Linux em Rust (Tauri 2) para configurar o mouse
Redragon M721-Pro "Lonewolf2" (`04d9:fc5c`, chip Holtek).

Mapeamento realizado em 2026-12-31 no Linux 6.18.70-1-lts.

## Índice

| Doc | Conteúdo |
|---|---|
| [01-hardware-usb.md](01-hardware-usb.md) | Descritor USB, interfaces, endpoints, strings |
| [02-hid-report-descriptors.md](02-hid-report-descriptors.md) | Descritores de report HID decodificados (3 interfaces) |
| [03-linux-input-hidraw.md](03-linux-input-hidraw.md) | Nós `/dev/hidraw*`, `/dev/input/event*`, capabilities, driver atual |
| [04-protocolo-vendor.md](04-protocolo-vendor.md) | Protocolo proprietário: frames, mapa de registros (DPI, polling, LED) |
| [05-arquitetura-rust-gui.md](05-arquitetura-rust-gui.md) | Aplicativo Rust/Tauri, comandos, GUI e limitações |
| [06-probing-ao-vivo.md](06-probing-ao-vivo.md) | Regra udev, como rodar o app e o binário `probe` |

## O que o app faz hoje

- Reconhece o mouse (`04d9:fc5c`) e mostra o estado lido do firmware.
- Configura, por perfil (1–5): **DPI** (5 estágios, slider + número), **polling
  rate** (125/250/500/1000 Hz) e **LEDs** (8 efeitos, cor, velocidade, brilho).
- Cor indicadora de cada estágio de DPI: estágio 1 personalizável (color
  picker); estágios 2–5 fixos (azul, verde, roxo, amarelo). O app regrava a
  cor do estágio ativo no LED do perfil, inclusive após troca pelo botão
  físico do mouse. Não há registro de cor de estágio no firmware do M721-Pro;
  quem pisca é o firmware e o app restaura a cor do estágio.
- Modos de LED personalizados salvos no PC (`~/.config/m721pro/led_modes.json`);
  editar um modo selecionado atualiza o próprio modo.
- Ativa um perfil no mouse (`Usar perfil no mouse`).
- Salva/carrega **presets** localmente em `~/.config/m721pro/profiles/*.json`
  (os 5 perfis do mouse são slots no firmware; presets são arquivos no PC).
- Reflete na tela mudanças físicas feitas no mouse (perfil ativo, DPI, LED)
  com polling leve de 1 s (`read_active`: 3 leituras HID), leitura completa só
  quando algo muda; pausa durante edição não aplicada, janela oculta ou ocupado.
- Presets de DPI: FPS (800 DPI) e Geral (1600 DPI), estágios 400/800/1600/3200/6400,
  polling 1000 Hz.
- Modal de informações (ícone `i` no cabeçalho): specs USB/HID, interfaces,
  protocolo/firmware, referências clicáveis (abrem no navegador via `xdg-open`)
  e docs locais.
- Ícone do dragão no título e na dock (Linux/Wayland): `bundle.icon` em
  `tauri.conf.json`, desktop entry `m721pro.desktop` e ícone `m721pro.png`
  em `~/.local/share/icons/hicolor/128x128/apps/`.
- **Botões/macros**: ainda não remapeáveis (mapeamento no firmware não validado).

## Como rodar

```bash
sudo cp scripts/99-redragon-m721pro.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
cargo tauri dev
```

Os assets de `ui/` e `tauri.conf.json` são embutidos no binário; após mudar UI
ou config, recompile (`cargo build --manifest-path src-tauri/Cargo.toml` ou
`cargo tauri dev`). Ícone na dock (KDE Wayland): desktop entry e ícone
instalados em `~/.local/share/applications/m721pro.desktop` e
`~/.local/share/icons/hicolor/128x128/apps/m721pro.png` (`app_id` do Wayland é
`m721pro`). Detalhes em [06-probing-ao-vivo.md](06-probing-ao-vivo.md).

Arquivos de configuração em `~/.config/m721pro/`:
`profiles/*.json` (presets), `stage_colors.json` (cor do estágio 1),
`led_modes.json` (modos de LED personalizados).

## Resumo de hardware

- VID:PID `04d9:fc5c`, `bcdDevice` 1.22, Full Speed, 100 mA, 3 interfaces HID:
  - **IF0** mouse → `hidraw0` / `event3`
  - **IF1** teclado/macro → `hidraw1` / `event4`
  - **IF2** vendor (config) → `hidraw2` / `event5`, `event6`, `hiddev0`
- Todas em `hid-generic`; nenhum driver específico de kernel necessário.
- Protocolo vendor: feature reports ID 2 (16 B), 3 (64 B), 4 (256 B) na IF2.
  Referência primária do protocolo: [sekhnat/redragon-mouse-linux](https://github.com/sekhnat/redragon-mouse-linux).

## Versionamento e releases (SemVer)

Versão segue [Semantic Versioning 2.0.0](https://semver.org/): `MAJOR.MINOR.PATCH`,
tag git anotada no formato **`vMAJOR.MINOR.PATCH`** (ex.: `v0.1.0`).

- **MAJOR**: quebra de compatibilidade (protocolo/frames, formato de
  `~/.config/m721pro/profiles/*.json`, layout dos comandos Tauri ou CLI `probe`).
- **MINOR**: recurso novo compatível (nova aba, novo efeito/registro já validado,
  novo comando em `probe`).
- **PATCH**: correção sem mudança de comportamento externo (bug de UI, ajuste de
  docs, correção de escrita/leitura).
- **Pré-release**: sufixo `-rc.N` / `-beta.N` (`v0.2.0-rc.1`).
- Enquanto `MAJOR == 0`, a API ainda é instável; mudanças incompatíveis sobem
  `MINOR`.
- A versão em `src-tauri/Cargo.toml` e `src-tauri/tauri.conf.json` deve ser
  idêntica à tag (sem o prefixo `v`).

Fluxo de release (push é sempre manual):

```bash
# atualiza versão, commita e cria tag anotada
scripts/release.sh patch    # ou major / minor / X.Y.Z
# publicar (manual)
git push origin master develop --follow-tags
```

O script exige working tree limpo, recusa tag existente, atualiza
`Cargo.toml` e `tauri.conf.json` juntos, sincroniza `develop` com `master`
(merge) para evitar divergência e não faz push. Implementação é sempre feita
em `develop`; na release, `develop` é mergeada em `master` antes de rodar o
script.

Tag atual: `v0.1.0`. Publicar release no GitHub é opcional:
`gh release create vX.Y.Z --title "vX.Y.Z" --generate-notes`.
