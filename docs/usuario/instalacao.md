# Instalação e downloads

Todos os arquivos estão na página de
[releases](https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/latest).
Releases marcadas com sufixo `-alpha` são prévias; use sempre a última estável.
Escolha o método conforme a distribuição — não precisa compilar Rust em nenhum
deles.

## Formatos disponíveis

| Arquivo | Formato | Instalação | Regra udev | Atualização |
|---|---|---|---|---|
| `m721pro-<versao>-1-x86_64.pkg.tar.zst` | Pacote Arch | `sudo pacman -U ...` | inclusa | via `pacman` |
| `m721pro_<versao>_amd64.deb` | DEB | `sudo apt install ./...` | inclusa | via `apt` |
| `m721pro-<versao>-1.x86_64.rpm` | RPM | `sudo dnf install ./...` | inclusa | via `dnf` |
| `m721pro_<versao>_amd64.AppImage` | AppImage | `chmod +x` e executar | manual | trocar o arquivo |
| `m721pro-v<versao>-linux-x86_64.tar.gz` | Binário + `install.sh` | extrair e rodar `./install.sh` | instalada pelo script | pelo próprio app |

O tarball tem atualização pelo próprio app; pacotes Arch/DEB/RPM atualizam
pelo gerenciador de pacotes e o AppImage é substituído manualmente. Detalhes
em [Atualização](atualizacao-do-app.md).

Os arquivos `.deb`, `.rpm` e `.AppImage` são gerados pelo workflow
`Linux bundles` quando a release é publicada; o tarball e o pacote Arch são
anexados junto com a release.

## Arch Linux e derivados (pacote nativo)

Arquivo: `m721pro-<versao>-1-x86_64.pkg.tar.zst`

```bash
sudo pacman -U m721pro-<versao>-1-x86_64.pkg.tar.zst
```

Inclui binário em `/usr/bin/m721pro`, ícone, entrada no menu e regra udev em
`/usr/lib/udev/rules.d/99-redragon-m721pro.rules` (`TAG+="uaccess"`).
Dependências: `gtk3`, `webkit2gtk-4.1`, `libsoup3`, `xdg-utils`,
`hicolor-icon-theme`.

Remover: `sudo pacman -R m721pro`.

## DEB (Ubuntu/Debian)

Arquivo: `m721pro_<versao>_amd64.deb` (gerado pelo workflow `Linux bundles`)

```bash
sudo apt install ./m721pro_<versao>_amd64.deb
```

Requer `libgtk-3-0`, `libwebkit2gtk-4.1-0`, `libsoup-3.0-0` e `xdg-utils`;
a regra udev é instalada junto e o udev é recarregado no pós-instalação.
Remover: `sudo apt remove m721pro`.

## RPM (Fedora/openSUSE)

Arquivo: `m721pro-<versao>-1.x86_64.rpm`

```bash
sudo dnf install ./m721pro-<versao>-1.x86_64.rpm
```

Requer `gtk3`, `webkit2gtk4.1`, `libsoup3` e `xdg-utils`; regra udev inclusa
com recarga do udev no pós-instalação. Remover: `sudo dnf remove m721pro`.

## AppImage (qualquer distro x86_64)

Arquivo: `m721pro_<versao>_amd64.AppImage`

```bash
chmod +x m721pro_<versao>_amd64.AppImage
./m721pro_<versao>_amd64.AppImage
```

Requer `gtk3`, `webkit2gtk-4.1`, `libsoup3` e `xdg-utils` no sistema. O
AppImage **não instala a permissão de acesso ao mouse sozinho**: se ao abrir
aparecer "Sem acesso ao mouse", baixe também o tarball e rode `./install.sh`
uma vez, ou use o pacote da sua distro.

## Binário manual / tarball (com atualização pelo app)

Arquivo: `m721pro-v<versao>-linux-x86_64.tar.gz`

```bash
tar -xzf m721pro-v<versao>-linux-x86_64.tar.gz
cd m721pro-v<versao>-linux-x86_64
./install.sh
```

O `install.sh` instala:

- `~/.local/bin/m721pro`
- ícone em `~/.local/share/icons/hicolor/128x128/apps/m721pro.png`
- entrada de menu em `~/.local/share/applications/m721pro.desktop`
- regra udev em `/etc/udev/rules.d/` (pede `sudo` só para essa etapa)

Essa instalação verifica atualizações sozinha: o app consulta a última release,
mostra um indicador no botão **i** e, dentro do modal, o botão **Atualizar e
reiniciar** baixa o tarball novo, confere o sha256, substitui o binário e
reinicia. Passo a passo, requisitos e limites em
[Atualização](atualizacao-do-app.md).

## Integridade

Cada release publica o `sha256` do tarball no
[`PKGBUILD`](https://github.com/DYSAIT/driver-linux-m721pro-redragon/blob/develop/packaging/arch/PKGBUILD)
e a atualização do app confere o sha256 informado pela API do GitHub antes de
substituir o binário. Para os demais arquivos, confira com:

```bash
sha256sum <arquivo>
```

## Avançado: compilar do código-fonte

Requisitos: Rust (2024), `cargo-tauri` 2, `webkit2gtk-4.1`, `gtk+-3.0`,
`libsoup-3.0`, `javascriptcoregtk-4.1`.

```bash
git clone https://github.com/DYSAIT/driver-linux-m721pro-redragon.git
cd driver-linux-m721pro-redragon
cargo tauri dev
```

Build release:

```bash
cargo build --release --manifest-path src-tauri/Cargo.toml
install -Dm755 src-tauri/target/release/m721pro ~/.local/bin/m721pro
```

Para empacotar localmente, veja o
[PKGBUILD](https://github.com/DYSAIT/driver-linux-m721pro-redragon/tree/develop/packaging/arch).

## Regra de permissão do mouse

Ela é instalada automaticamente pelos pacotes Arch/DEB/RPM e pelo `install.sh`
do tarball — não é preciso configurar nada à mão. Detalhes técnicos (udev,
`hidraw`, binário `probe`) em [Probing ao vivo](../tecnico/06-probing-ao-vivo.md).
