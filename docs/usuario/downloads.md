# Downloads

Os downloads ficam na página de
[releases do GitHub](https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/latest).
Releases marcadas com sufixo `-alpha` são prévias; use sempre a última estável.

## Formatos disponíveis

| Arquivo | Formato | Instalação | Regra udev | Atualização automática |
|---|---|---|---|---|
| `m721pro-<versao>-1-x86_64.pkg.tar.zst` | Pacote Arch | `sudo pacman -U ...` | inclusa | via `pacman` |
| `m721pro_<versao>_amd64.deb` | DEB | `sudo apt install ./...` | inclusa | via `apt` |
| `m721pro-<versao>-1.x86_64.rpm` | RPM | `sudo dnf install ./...` | inclusa | via `dnf` |
| `m721pro_<versao>_amd64.AppImage` | AppImage | `chmod +x` e executar | manual | trocar o arquivo |
| `m721pro-v<versao>-linux-x86_64.tar.gz` | Binário + `install.sh` | extrair e rodar `./install.sh` | instalada pelo script | pelo próprio app |

Os arquivos `.deb`, `.rpm` e `.AppImage` são gerados pelo workflow
`Linux bundles` quando a release é publicada; o tarball e o pacote Arch são
anexados junto com a release.

## Integridade

Cada release publica o `sha256` do tarball no
[`PKGBUILD`](https://github.com/DYSAIT/driver-linux-m721pro-redragon/blob/develop/packaging/arch/PKGBUILD)
e o auto-atualizador confere o sha256 informado pela API do GitHub antes de
substituir o binário. Para os demais arquivos, confira com:

```bash
sha256sum <arquivo>
```

## Prévias

Tags como `v0.2.0-alpha.1` são versões de teste; elas podem conter mudanças
incompatíveis e não recebem indicador de atualização.

## Código-fonte

Para compilar ou empacotar localmente, veja
[Instalação](instalacao.md#avancado-compilar-do-codigo-fonte) e o
[PKGBUILD](https://github.com/DYSAIT/driver-linux-m721pro-redragon/tree/develop/packaging/arch).
