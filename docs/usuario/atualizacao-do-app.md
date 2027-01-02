# Atualização

Na instalação em binário manual (`~/.local/bin/m721pro`), o aplicativo
verifica se há uma versão nova no GitHub Releases ao abrir e oferece a
atualização dentro do próprio app, sem precisar baixar e instalar à mão.

<figure class="shot" markdown="1">

![Modal de informações com o aviso Nova versão v0.2.8 disponível e o botão Atualizar e reiniciar](../screenshots/modal-atualizacao.png)
  <figcaption><strong>Nova versão disponível</strong>Ponto vermelho no botão <strong>i</strong> e faixa de aviso dentro do modal, com o botão <strong>Atualizar e reiniciar</strong> para o binário manual.</figcaption>
</figure>

## Quem recebe a atualização do app

| Instalação | Como atualizar |
|---|---|
| Tarball / binário manual (`./install.sh` → `~/.local/bin/m721pro`) | **Automática pelo app** — botão **Atualizar e reiniciar** |
| Pacote Arch (`pacman`) | Pelo gerenciador de pacotes |
| Pacote DEB (`apt`) | Pelo gerenciador de pacotes |
| Pacote RPM (`dnf`) | Pelo gerenciador de pacotes |
| AppImage | Substituir o arquivo manualmente |
| Build de desenvolvimento (`cargo tauri dev`) | Desativada (bloqueada no build de dev) |

A atualização do app substitui apenas o executável
`~/.local/bin/m721pro`; a entrada de menu, o ícone e a regra udev continuam
como foram instalados pelo `install.sh`. Se o binário foi instalado em
`/usr/bin` por um pacote, use o gerenciador de pacotes da sua distribuição.

## Como funciona

1. Ao abrir, o app consulta a última release estável no GitHub
   (`api.github.com`). Releases `-alpha` e versões iguais ou anteriores à
   instalada não geram aviso.
2. Quando existe versão mais nova, aparece um **ponto vermelho** no botão
   **i** do cabeçalho.
3. Ao clicar em **i**, o modal de informações mostra a faixa
   **"Nova versão vX.Y.Z disponível"**.
4. O aviso só aparece quando a release tem o tarball
   `m721pro-v*-linux-x86_64.tar.gz` com `sha256` informado pela API do
   GitHub. Sem isso, o app não mostra aviso nem botão — o único botão é
   **Atualizar e reiniciar** (não existe mais o "Baixar" que abria a página
   da release).
5. Em **Atualizar e reiniciar**, o app:
   - baixa o tarball da release;
   - confere o **sha256** antes de usar o arquivo;
   - extrai o novo binário e substitui `~/.local/bin/m721pro` de forma
     atômica;
   - reinicia o aplicativo já na versão nova.

Se o download, o sha256 ou a substituição falharem, o modal mostra
`Falha ao atualizar: ...` e o botão volta a ficar disponível. O app não é
fechado nem alterado nesse caso.

## Requisitos

- Instalação feita pelo tarball com `./install.sh` (binário em
  `~/.local/bin/m721pro`).
- `curl`, `tar` e `sha256sum` disponíveis no `PATH`.
- Permissão de escrita na pasta do binário (normalmente `~/.local/bin`).
- Acesso à internet para `api.github.com` e `github.com`.

## Segurança e rede

- A consulta de versão é pública, sem login e sem enviar dados do usuário;
  é feita ao abrir o app e novamente ao abrir o modal **i**.
- O download só é aceito de URLs
  `https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/download/`.
- O `sha256` do tarball é validado antes de extrair e substituir o binário.
- Sem internet, com limite de requisições da API do GitHub (60/h por IP) ou
  erro na consulta, o aviso é ignorado silenciosamente e o app abre
  normalmente.

## O aviso não apareceu?

- Confirme no modal **i** se a versão instalada já é a mais recente.
- Verifique se a instalação é a do tarball em `~/.local/bin`, não um pacote
  do sistema ou AppImage.
- Teste a rede e tente abrir o app novamente mais tarde (pode ser rate limit
  ou GitHub fora do ar).
- Se a release mais nova ainda não tem o tarball anexado, o aviso não aparece
  até que o asset esteja disponível; abra o modal **i** para reconsultar sem
  precisar reiniciar o app.
- Veja também [Solução de problemas](troubleshooting.md#atualizar-e-reiniciar-falhou).
