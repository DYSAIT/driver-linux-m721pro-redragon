<div class="doc-hero" markdown="1">

<span class="doc-eyebrow">Documentação</span>

# Redragon M721-Pro Linux Configurator

Aplicativo Linux em Rust (Tauri 2) para configurar o mouse Redragon M721-Pro
"Lonewolf2" (`04d9:fc5c`, chip Holtek): DPI, polling rate, LEDs, presets e
perfis onboard — direto pelo HID vendor (`hidraw`), sem software proprietário.

<div class="doc-actions" markdown="1">

[Baixar (Releases)](https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/latest){ .doc-btn .doc-btn-primary }
[Instalação](usuario/instalacao.md){ .doc-btn }
[Visão geral](usuario/overview.md){ .doc-btn }

</div>

<div class="doc-badges" markdown="1">

![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-hidraw-333333?logo=linux&logoColor=white)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](https://github.com/DYSAIT/driver-linux-m721pro-redragon/blob/master/LICENSE)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue)](https://dysait.github.io/driver-linux-m721pro-redragon/)

</div>

<p class="doc-links">Projeto no GitHub: <a href="https://github.com/DYSAIT/driver-linux-m721pro-redragon">DYSAIT/driver-linux-m721pro-redragon</a> · <a href="https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases">Releases</a> · <a href="https://github.com/DYSAIT/driver-linux-m721pro-redragon/issues">Issues</a></p>

</div>

![Tela DPI do aplicativo com 5 estágios de sensibilidade](screenshots/tela-dpi.png)

## Recursos

- **DPI**: 5 estágios por perfil (100–32.000 DPI), presets rápidos FPS (800) e Geral (1600), cor indicadora por estágio.
- **LEDs**: 8 efeitos RGB, cor, velocidade 0–8, brilho 0–3 e modos personalizados salvos no PC.
- **Polling rate**: 125, 250, 500 e 1000 Hz.
- **Perfis onboard**: lê e grava os 5 perfis do mouse e sincroniza mudanças feitas no hardware.
- **Presets**: combinações completas salvas em `~/.config/m721pro/profiles/*.json`.
- **Botões**: mapeamento físico dos 9 controles (somente leitura nesta versão).
- **Atualização**: aviso de nova versão no botão de informações e auto-atualização do binário manual.

## Compatibilidade

- Mouse **Redragon M721-Pro** (`04d9:fc5c`, chip Holtek).
- Linux com `hidraw` (testado em Arch/EndeavourOS, kernel 6.18, Wayland/KDE).
- Não é driver de kernel: configura o mouse via HID vendor e não substitui o
  `hid-generic` para movimento/cliques.
- Veja [Compatibilidade](usuario/compatibilidade.md) para requisitos e limites.

## Instalação rápida

Arch Linux / derivados (pacote nativo):

```bash
sudo pacman -U m721pro-<versao>-1-x86_64.pkg.tar.zst
```

Binário manual (`~/.local/bin`, com auto-atualização):

```bash
tar -xzf m721pro-v<versao>-linux-x86_64.tar.gz
cd m721pro-v<versao>-linux-x86_64 && ./install.sh
```

Outros formatos (`.deb`, `.rpm`, `.AppImage`), downloads e detalhes em
[Instalação e downloads](usuario/instalacao.md).

## Documentação

<div class="home-grid" markdown="1">

<div class="home-section" markdown="1">

## Usuário

- [Instalação e downloads](usuario/instalacao.md) releases, pacotes, binário, AppImage e compilação
- [Atualização](usuario/atualizacao-do-app.md) como o app avisa e instala novas releases
- [Compatibilidade](usuario/compatibilidade.md) modelos, requisitos e limites
- [Solução de problemas](usuario/troubleshooting.md) erros comuns e correções
- [FAQ](usuario/faq.md) perguntas frequentes
- [Roadmap](usuario/roadmap.md) próximos passos
- [Changelog](projeto/changelog.md) histórico de versões
- [Contribuindo](projeto/contribuindo.md) como colaborar

</div>

<div class="home-section" markdown="1">

## Produto e interface

- [Visão geral](usuario/overview.md) recursos, uso e capturas de tela
- [Arquitetura Rust / GUI](tecnico/05-arquitetura-rust-gui.md) comandos Tauri, UI e limitações
- [Design system](interface/ds.md) tokens, cores, tipografia e componentes
- [Probing ao vivo](tecnico/06-probing-ao-vivo.md) regra udev, execução e binário `probe`
- [Análise do projeto](projeto/analise.md) avaliação estática de backend e UI

</div>

<div class="home-section" markdown="1">

## Hardware e protocolo

- [Hardware USB](tecnico/01-hardware-usb.md) descritor USB, interfaces, endpoints e strings
- [Descritores HID](tecnico/02-hid-report-descriptors.md) report descriptors das 3 interfaces
- [Linux input / hidraw](tecnico/03-linux-input-hidraw.md) nós `/dev/hidraw*`, `/dev/input/event*` e capabilities
- [Protocolo vendor](tecnico/04-protocolo-vendor.md) frames, sessão `F5`, leitura `F2`, escrita `F3`, commit `F1`

</div>

</div>

## Aviso

Projeto independente da comunidade, **sem vínculo oficial ou endosso da
Redragon ou da Holtek**. "Redragon", "M721-Pro" e "Lonewolf2" são marcas de
seus respectivos donos, citadas apenas para indicar compatibilidade.

O software é fornecido **como está** (licença MIT), sem garantias. Ele grava
configurações (DPI, LEDs, polling) na memória do mouse via comandos vendor;
o uso é por conta e risco do usuário — uma gravação interrompida pode, em
casos raros, deixar o dispositivo em estado inesperado.

> Mapeamento realizado em 2026-12-31 no Linux 6.18.70-1-lts. Comunicação direta via HID vendor (`hidraw`).
