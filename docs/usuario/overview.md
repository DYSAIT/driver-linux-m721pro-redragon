# Visão geral do aplicativo

Aplicativo desktop Linux para controlar o mouse **Redragon M721-Pro "Lonewolf2"**
(`04d9:fc5c`, chip Holtek) diretamente pelo HID vendor, sem software proprietário.
A interface em português reúne em um só lugar os 5 perfis onboard do mouse,
ajustes de DPI, polling rate, iluminação RGB e presets salvos no computador.

## O que o aplicativo entrega

| Área | Recursos |
|---|---|
| **DPI** | 5 estágios por perfil, com slider e campo numérico sincronizados, faixa de 100 a 32.000 DPI e presets rápidos FPS (800) e Geral (1600) — preenchem os campos e só gravam no **Aplicar**. |
| **LEDs** | 8 efeitos de iluminação, cor personalizável, velocidade 0–8, brilho 0–3 e modos personalizados salvos no PC. |
| **Polling Rate** | 125, 250, 500 e 1000 Hz, com indicação da latência correspondente (`Hz · ms`). |
| **Presets** | Salva, atualiza e carrega combinações completas de DPI, polling e LEDs em `~/.config/m721pro/profiles/*.json`. |
| **Perfis do mouse** | Lê e grava os 5 perfis onboard, ativa um perfil no mouse e mostra qual está em uso. |
| **Botões** | Exibe o mapeamento físico dos 9 botões e a função atual de cada um (somente leitura). |
| **Sincronização** | Reflete na tela alterações feitas pelo próprio mouse, como troca de perfil, DPI e efeito de LED. |
| **Informações** | Modal com identificação USB, interfaces HID, protocolo, especificações, links de referência e aviso de nova versão. |
| **Atualização** | O binário manual (`~/.local/bin`) baixa, confere o sha256 e instala a nova release pelo modal **i**; veja [Atualização](atualizacao-do-app.md). |

### Cor por estágio de DPI

Cada estágio de DPI tem uma cor indicadora: o estágio 1 é personalizável e os
estágios 2–5 usam azul, verde, roxo e amarelo. O aplicativo restaura a cor do
estágio ativo no LED do perfil, inclusive depois de trocas feitas pelo botão
físico do mouse.

Na aba **LEDs**, o seletor de cor fica desabilitado com um aviso quando o
estágio ativo é 2–5, porque esses estágios usam a cor fixa do firmware. A
opção **Sincronização** da aba permite desligar a regravação automática da cor
do estágio quando o DPI muda pelo botão físico do mouse.

### Iluminação e presets

Os modos de LED personalizados ficam em `~/.config/m721pro/led_modes.json` e
podem ser reaplicados quando quiser. Os presets ficam separados dos 5 slots do
firmware: são arquivos locais que podem ser carregados para a tela e gravados
em qualquer perfil do mouse com **Aplicar**.

## Telas do aplicativo

As capturas abaixo mostram o estado simulado com o perfil 1 ativo, polling em
1000 Hz e LED `Full lighted` (`#F200F2`).

<div class="shot-grid" markdown="1">

<figure class="shot" markdown="1">

![Tela DPI do aplicativo com 5 estágios de sensibilidade](../screenshots/tela-dpi.png)
  <figcaption><strong>DPI — Estágios de sensibilidade</strong>Cinco estágios por perfil com ativação individual, cor indicadora, slider, valor exato e botão Atual.</figcaption>
</figure>

<figure class="shot" markdown="1">

![Tela de LEDs com 8 efeitos RGB e controles de cor, velocidade e brilho](../screenshots/tela-leds.png)
  <figcaption><strong>LEDs — Iluminação RGB</strong>Grade com os 8 efeitos, modos personalizados salvos, cor hexadecimal, velocidade e brilho.</figcaption>
</figure>

<figure class="shot" markdown="1">

![Tela de Polling Rate com cartões de 125, 250, 500 e 1000 Hz](../screenshots/tela-polling.png)
  <figcaption><strong>Polling Rate — Taxa de atualização</strong>Quatro taxas com a latência em milissegundos e destaque para a taxa selecionada.</figcaption>
</figure>

<figure class="shot" markdown="1">

![Tela de Presets com nome, caminho do arquivo e ações Atualizar e Carregar](../screenshots/tela-presets.png)
  <figcaption><strong>Presets — Combinações completas</strong>Lista de presets locais com o caminho do arquivo e ações para atualizar ou carregar.</figcaption>
</figure>

<figure class="shot" markdown="1">

![Tela de Botões com os 9 controles físicos numerados e suas funções](../screenshots/tela-botoes.png)
  <figcaption><strong>Botões — Mapeamento físico</strong>Os 9 botões numerados com a função atual e indicação de somente leitura.</figcaption>
</figure>

<figure class="shot" markdown="1">

![Modal de informações do dispositivo com especificações e referências de hardware](../screenshots/modal-informacoes.png)
  <figcaption><strong>Informações do dispositivo</strong>Modal compacto com especificações, achados de hardware, protocolo e referências externas.</figcaption>
</figure>

</div>

## Como usar

1. Instale o aplicativo seguindo [Instalação](instalacao.md) — o pacote ou o
   `install.sh` já configura a permissão do mouse.
2. Conecte o mouse M721-Pro por USB e abra o aplicativo.
3. Aguarde a leitura do estado atual do mouse.
4. Escolha um dos perfis 1–5 no rodapé e ajuste DPI, LEDs ou polling.
5. Clique em **Aplicar** para gravar as alterações no perfil do mouse.
6. Use **Ler do mouse** para recarregar o estado do hardware e **Usar perfil no mouse** para ativar o perfil selecionado.

## Requisitos e compatibilidade

- Linux com suporte a `hidraw` e HID vendor.
- Mouse Redragon M721-Pro `04d9:fc5c`.
- Nenhum driver de kernel adicional é necessário; a permissão de acesso é
  instalada junto com o aplicativo.
- O remapeamento de botões e macros ainda não é editável nesta versão.

## Arquivos locais

| Caminho | Conteúdo |
|---|---|
| `~/.config/m721pro/profiles/*.json` | Presets salvos pelo usuário |
| `~/.config/m721pro/led_modes.json` | Modos de LED personalizados |
| `~/.config/m721pro/stage_colors.json` | Cor personalizada do estágio 1 de DPI |

## Licença

Projeto open source sob **MIT License** — texto em
[LICENSE](https://github.com/DYSAIT/driver-linux-m721pro-redragon/blob/master/LICENSE).

## Documentação técnica

| Documento | Conteúdo |
|---|---|
| [Hardware USB](../tecnico/01-hardware-usb.md) | Descritor USB, interfaces, endpoints e strings |
| [Descritores HID](../tecnico/02-hid-report-descriptors.md) | Report descriptors decodificados das 3 interfaces |
| [Linux input / hidraw](../tecnico/03-linux-input-hidraw.md) | Nós `/dev/hidraw*`, `/dev/input/event*` e capabilities |
| [Protocolo vendor](../tecnico/04-protocolo-vendor.md) | Frames, mapa de registros de DPI, polling e LED |
| [Arquitetura Rust / GUI](../tecnico/05-arquitetura-rust-gui.md) | Comandos, interface, design e limitações |
| [Probing ao vivo](../tecnico/06-probing-ao-vivo.md) | Regra udev, execução e binário `probe` |
| [Design system](../interface/ds.md) | Tokens visuais, cores, tipografia e componentes |
