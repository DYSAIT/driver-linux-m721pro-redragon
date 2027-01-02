# Solução de problemas

## "Mouse não encontrado"

- Confirme que o mouse está conectado por USB e que é o `04d9:fc5c`:
  `lsusb | grep 04d9:fc5c`
- Confira os nós: `ls /dev/hidraw*` e `ls -l /sys/class/hidraw/`
- Alguns mouses clones compartilham o VID:PID; o app procura a interface
  vendor (`hidraw2` no mapeamento) com feature reports ID 2/3/4.
- Se o mouse acabou de ser conectado, clique em **Rer**/"Ler do mouse".

## "Sem acesso ao mouse" / permissão no hidraw

A permissão de acesso ao mouse não foi instalada. Pacotes Arch/DEB/RPM e o
`install.sh` do tarball já instalam essa regra automaticamente: reinstale com o
pacote da sua distro ou rode `./install.sh` de novo. No AppImage, rode o
`install.sh` do tarball uma vez. Depois desconecte e reconecte o mouse (ou faça
logout/login).

Se precisar do procedimento técnico manual, veja
[Probing ao vivo](../tecnico/06-probing-ao-vivo.md).

## O aplicativo abre sem os ícones ou com fonte feia

Faltam `gtk3`/`webkit2gtk-4.1`/`libsoup3` ou `xdg-utils` (para abrir links).
Instale as dependências do pacote da sua distro (veja
[Instalação](instalacao.md)).

## Aplicar DPI/LED não tem efeito

- A gravação exige a sequência vendor completa (`F5` sessão, `F3` escrita,
  commit `F1`); veja [Protocolo vendor](../tecnico/04-protocolo-vendor.md).
- Confira se há outro programa abrindo o hidraw (lock exclusivo).
- Se o perfil foi alterado pelo botão físico do mouse, o app restaura a cor do
  estágio ativo no LED ao reler o estado.

## "Lido desconhecido" em DPI, polling ou modo de LED

O mouse guarda códigos que não correspondem a um valor da tabela do
aplicativo (DPI fora da grade, taxa/código de LED desconhecido). O app avisa
na tela e mantém o código original ao aplicar outros ajustes; escolher um
valor válido na interface substitui o código desconhecido.

## Cor do estágio / LED muda sozinha

O firmware pisca a cor padrão ao trocar de estágio e depois restaura a cor
antiga do perfil; o app reaplica a cor do estágio ativo (estágio 1 é
personalizável em `~/.config/m721pro/stage_colors.json`).

## Conta-gotas do seletor de cor não funciona (Plasma 6/Wayland)

O app ativa `GTK_USE_PORTAL=1` na inicialização para usar
`org.freedesktop.portal.Screenshot.PickColor`. Verifique se o
`xdg-desktop-portal-kde` está instalado e em execução.

## "Atualizar e reiniciar" falhou

O auto-update só funciona para instalação em binário único (`~/.local/bin`),
em builds de dev ele é bloqueado. Requisitos e passo a passo em
[Atualização](atualizacao-do-app.md). Causas comuns:

- `curl`, `tar` ou `sha256sum` ausentes no PATH: instale `curl`/`tar`/`coreutils`.
- O binário atual não tem permissão de escrita (instalado em `/usr/bin` por
  pacote): use o gerenciador de pacotes (`pacman -Syu`, `apt upgrade`,
  `dnf upgrade`).
- Sem internet ou GitHub fora do ar: tente de novo depois; o botão **Baixar**
  abre a página da release.

## O app não avisa de nova versão

- Precisa haver uma release mais recente que a versão instalada (veja o modal
  **i**).
- A consulta usa `api.github.com` (limite de 60 requisições/h por IP); sem rede
  ou com rate limit o aviso é ignorado silenciosamente.
- Releases `-alpha` e versões menores/iguais não disparam aviso.

## O AppImage não roda

- Garanta `chmod +x arquivo.AppImage`.
- Se faltar FUSE, rode com `APPIMAGE_EXTRACT_AND_RUN=1 ./m721pro_*.AppImage`.
- Instale a regra udev manualmente (o AppImage não instala sozinho; veja
  [Instalação](instalacao.md#appimage-qualquer-distro-x86_64)).

## Diagnóstico avançado

O binário `probe` mostra o estado bruto do protocolo:

```bash
cargo build --manifest-path src-tauri/Cargo.toml --bin probe
./src-tauri/target/debug/probe /dev/hidraw2 state
```

Mais detalhes em [Probing ao vivo](../tecnico/06-probing-ao-vivo.md).
