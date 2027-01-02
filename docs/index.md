<div class="doc-hero" markdown="1">

<span class="doc-eyebrow">Documentação</span>

# Redragon M721-Pro

Aplicativo Linux em Rust (Tauri 2) para configurar o mouse Redragon M721-Pro "Lonewolf2" (`04d9:fc5c`, chip Holtek): DPI, polling rate, LEDs e presets locais.

<div class="doc-actions" markdown="1">

[Visão geral](overview.md){ .doc-btn .doc-btn-primary }
[Arquitetura e GUI](05-arquitetura-rust-gui.md){ .doc-btn }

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

<div class="home-grid" markdown="1">

<div class="home-section" markdown="1">

## Aplicativo

- [Visão geral](overview.md) produto, recursos, uso e capturas de tela
- [Arquitetura Rust / GUI](05-arquitetura-rust-gui.md) comandos Tauri, protocolo, UI e limitações
- [Probing ao vivo](06-probing-ao-vivo.md) regra udev, execução do app e binário `probe`
- [Análise do projeto](analise.md) avaliação estática de backend e UI

</div>

<div class="home-section" markdown="1">

## Hardware

- [Hardware USB](01-hardware-usb.md) descritor USB, interfaces, endpoints e strings
- [Descritores HID](02-hid-report-descriptors.md) report descriptors decodificados das 3 interfaces
- [Linux input / hidraw](03-linux-input-hidraw.md) nós `/dev/hidraw*`, `/dev/input/event*` e capabilities
- [Protocolo vendor](04-protocolo-vendor.md) frames, sessão `F5`, leitura `F2`, escrita `F3`, commit `F1`

</div>

<div class="home-section" markdown="1">

## Interface

- [Design system](ds.md) tokens, cores, tipografia e componentes
- [Capturas de tela](overview.md#telas-do-aplicativo) 5 abas e modal de informações
- [LICENSE (MIT)](https://github.com/DYSAIT/driver-linux-m721pro-redragon/blob/master/LICENSE) licença do projeto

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
