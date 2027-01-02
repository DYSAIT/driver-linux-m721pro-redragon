# Redragon M721-Pro

Aplicativo Linux em Rust (Tauri 2) para configurar o mouse
**Redragon M721-Pro "Lonewolf2"** (`04d9:fc5c`, chip Holtek) direto pelo HID
vendor (`hidraw`), sem software proprietário: DPI, polling rate, LEDs e presets
locais.

![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-hidraw-333333?logo=linux&logoColor=white)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue)](https://dysait.github.io/driver-linux-m721pro-redragon/)

## Recursos

- **DPI**: 5 estágios por perfil (100–32.000 DPI), presets FPS (800) e Geral (1600), cor indicadora por estágio.
- **LEDs**: 8 efeitos, cor RGB, velocidade 0–8, brilho 0–3 e modos personalizados salvos no PC.
- **Polling rate**: 125, 250, 500 e 1000 Hz.
- **Perfis**: lê e grava os 5 perfis onboard, ativa um perfil no mouse e reflete mudanças feitas no hardware.
- **Presets**: salva, atualiza e carrega combinações completas em `~/.config/m721pro/profiles/*.json`.
- **Botões**: mapeamento físico dos 9 botões (somente leitura nesta versão).
- **Informações**: modal com identificação USB/HID, protocolo, referências e licença.

| DPI | LEDs |
|---|---|
| ![Tela DPI](docs/screenshots/tela-dpi.png) | ![Tela LEDs](docs/screenshots/tela-leds.png) |

## Como rodar

```bash
# acesso ao hidraw sem root
sudo cp scripts/70-redragon-m721pro.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger

# app
cargo tauri dev
```

Requisitos: Linux com `hidraw` e mouse M721-Pro (`04d9:fc5c`). O remapeamento de
botões e macros ainda não é editável.

## Arquivos locais

| Caminho | Conteúdo |
|---|---|
| `~/.config/m721pro/profiles/*.json` | Presets salvos |
| `~/.config/m721pro/led_modes.json` | Modos de LED personalizados |
| `~/.config/m721pro/stage_colors.json` | Cor personalizada do estágio 1 de DPI |

## Documentação

Documentação completa (hardware USB, descritores HID, `hidraw`, protocolo
vendor, arquitetura Rust/GUI, design system e capturas):  
https://dysait.github.io/driver-linux-m721pro-redragon/

Fontes em [`docs/`](docs/). Histórico de versões em [CHANGELOG.md](CHANGELOG.md).

## Aviso

Projeto independente da comunidade, **sem vínculo oficial ou endosso da
Redragon ou da Holtek**. "Redragon", "M721-Pro" e "Lonewolf2" são marcas de
seus respectivos donos, citadas apenas para indicar compatibilidade.

O software é fornecido **como está** (licença MIT), sem garantias. Ele grava
configurações (DPI, LEDs, polling) na memória do mouse via comandos vendor;
o uso é por conta e risco do usuário — uma gravação interrompida pode, em
casos raros, deixar o dispositivo em estado inesperado.

## Licença

MIT — veja [LICENSE](LICENSE).
