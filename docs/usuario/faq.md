# FAQ

## O projeto é um driver de kernel?

Não. É um **configurador** em Rust/Tauri que fala com o mouse pelo HID vendor
(`hidraw`/feature reports). Movimento, cliques e scroll continuam no
`hid-generic` do kernel — não é preciso compilar módulo nem substituir driver.

## Funciona no Windows ou macOS?

Não. O app depende de `hidraw`/udev do Linux e da interface vendor do M721-Pro.

## Quais mouses são suportados?

Redragon M721-Pro "Lonewolf2" (`04d9:fc5c`, chip Holtek). Outros modelos
Redragon/Holtek têm protocolo diferente e não foram testados; clones com o
mesmo VID:PID podem responder parcialmente.

## Por que não consigo remapear botões/macros?

Os registros de remapeamento ainda não foram validados no firmware deste
modelo. Gravar nesses endereços sem validação poderia deixar o perfil em
estado inconsistente; por isso a aba **Botões** é somente leitura.

## Preciso de root para usar o app?

Não. O pacote da sua distro (ou o `install.sh` do tarball) configura a
permissão de acesso ao mouse automaticamente; `sudo` só é necessário na hora
de instalar o aplicativo.

## O que acontece ao clicar em "Aplicar"?

O app grava o perfil selecionado na memória do mouse (DPI, estágios, polling,
LED) usando a sessão `F5` + escrita `F3` + commit `F1`. Há risco pequeno de o
mouse ficar em estado inesperado se a gravação for interrompida — o software é
fornecido "como está", sob MIT.

## Os presets ficam no mouse ou no PC?

Os **5 perfis onboard** ficam no firmware do mouse. Os **presets** são arquivos
JSON no PC (`~/.config/m721pro/profiles/*.json`) e podem ser carregados para a
tela e gravados em qualquer perfil do mouse clicando em **Aplicar**.

## O app atualiza sozinho?

A instalação manual em `~/.local/bin` verifica a última release no GitHub e
oferece **Atualizar e reiniciar** no modal de informações. Pacotes Arch/DEB/RPM
atualizam pelo gerenciador de pacotes; o AppImage precisa ser substituído
manualmente. Veja [Atualização](atualizacao-do-app.md).

## Funciona em Wayland e X11?

Sim. Em KDE Plasma 6/Wayland o app usa o portal XDG para o conta-gotas de cor e
define o `app_id` `m721pro` para a dock casar o ícone.

## Onde ficam minhas configurações e dados?

- `~/.config/m721pro/profiles/*.json` — presets
- `~/.config/m721pro/led_modes.json` — modos de LED personalizados
- `~/.config/m721pro/stage_colors.json` — cor do estágio 1 de DPI

## Como contribuir ou reportar bug?

Veja [Contribuindo](../projeto/contribuindo.md) e abra uma
[issue](https://github.com/DYSAIT/driver-linux-m721pro-redragon/issues).

## Qual a licença?

MIT — veja [LICENSE](https://github.com/DYSAIT/driver-linux-m721pro-redragon/blob/master/LICENSE).
Projeto independente da comunidade, sem vínculo com Redragon ou Holtek.
