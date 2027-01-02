# Compatibilidade

## Hardware

| Item | Suporte |
|---|---|
| Redragon M721-Pro "Lonewolf2" (`04d9:fc5c`, chip Holtek) | Testado — mapeamento completo de DPI, polling, LEDs e perfis onboard |
| Outros mouses Redragon / Holtek | Não testados; protocolo pode diferir (mesmo VID/PID aparece em clones) |
| Botões e macros | Leitura apenas; remapeamento ainda em validação no firmware |

O app identifica o mouse por `04d9:fc5c` + string `USB Gaming Mouse`; clones
podem responder ao mesmo identificador USB.

## Sistema

- **Linux** com `hidraw` e acesso à API `HIDIOCGFEATURE`. Testado em
  Arch/EndeavourOS (kernel 6.18, Wayland/KDE Plasma 6).
- Bibliotecas de sistema: `gtk3`, `webkit2gtk-4.1`, `libsoup3`,
  `javascriptcoregtk-4.1` e `xdg-utils`.
- **Arch/derivados**: pacote nativo `pkg.tar.zst`.
- **Ubuntu/Debian**: pacote `.deb` (gerado para amd64, glibc recente).
- **Fedora/openSUSE**: pacote `.rpm`.
- Outras distros glibc: tarball do binário ou AppImage, mantendo as bibliotecas
  acima instaladas.
- **aarch64/ARM, musl/Alpine**: sem build publicado.
- **Windows / macOS**: não suportado — o projeto depende de `hidraw`/udev.

## Kernel e driver

O aplicativo **não é um módulo de kernel** e não substitui o `hid-generic`:
movimento, cliques e scroll continuam pelo driver padrão do Linux. O app usa
o canal HID vendor (interface 2, feature reports ID 2/3/4) para ler e gravar
configuração.

## Versões testadas do app

O [CHANGELOG](../projeto/changelog.md) lista o histórico. Releases `-alpha` são prévias;
as versões `0.2.x` estão em estabilização de empacotamento e correções.

## Problemas conhecidos

- Botões/macros: registros ainda não decodificados no firmware; não escreva
  nesses endereços.
- O conta-gotas do seletor de cor exige o portal XDG
  (`GTK_USE_PORTAL=1`, já ativado pelo app em Plasma 6/Wayland).
- A cor indicadora de estágio 1 e os modos de LED ficam em `~/.config/m721pro/`.
