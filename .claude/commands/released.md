---
description: Atualiza CHANGELOG, cria tag SemVer e publica release vX.Y.Z no GitHub
argument-hint: "<patch|minor|major|X.Y.Z>"
---

# /released — release SemVer do Redragon M721-Pro

Argumento: `$ARGUMENTS` (bump `patch|minor|major` ou versão `X.Y.Z`; se vazio,
pergunte).

Siga exatamente as regras globais do projeto:
- **Nunca** execute `git push` — push é sempre manual do usuário.
- **Sempre** mostre o preview (arquivos, `git diff --staged`, mensagem proposta)
  e peça permissão antes de qualquer commit.

## Passos

1. Leia a versão atual em `src-tauri/Cargo.toml` e calcule a próxima
   (SemVer). Confira que `src-tauri/tauri.conf.json` tem a mesma versão.
2. Atualize `CHANGELOG.md` (formato Keep a Changelog):
   - mova o conteúdo de `## [Não lançado]` para `## [X.Y.Z] - <YYYY-MM-DD>`;
   - se estiver vazio, gere os itens a partir de
     `git log v<anterior>..HEAD --oneline` agrupados em Adicionado/Corrigido/Alterado;
   - adicione o link `[X.Y.Z]: https://github.com/DYSAIT/driver-linux-m721pro-reddrago/releases/tag/vX.Y.Z`.
3. Verifique que o working tree contém só o que é da release. Mostre preview
   do diff e da mensagem, e peça permissão.
4. Após permissão:
   - commite o changelog: `docs(changelog): vX.Y.Z`;
   - rode `./scripts/release.sh X.Y.Z` (bumpa Cargo.toml/tauri.conf.json,
     commita `chore(release): vX.Y.Z`, cria a tag anotada `vX.Y.Z` e
     sincroniza `develop` com `master`; recusa working tree sujo e tag
     existente);
   - confirme que `develop` ficou sincronizada com `master`
     (`git log master..develop` vazio); se houver conflito, pare e informe.
5. Confira se a tag já existe no remoto:
   `git ls-remote --tags origin refs/tags/vX.Y.Z`
   - Se **não** existir: NÃO faça push. Informe que falta o usuário rodar
     `git push origin master develop --follow-tags` e que depois rode `/released` de
     novo (ou `gh release create vX.Y.Z --title "vX.Y.Z" --notes-file <arquivo>`)
     para publicar a release. Pare aqui.
   - Se já existir: extraia a seção `## [X.Y.Z]` do `CHANGELOG.md` (sem o
     título) para um arquivo temporário e crie a release:
     `gh release create vX.Y.Z --title "vX.Y.Z" --notes-file <arquivo> --verify-tag`.
6. Mostre o link da release e um resumo do que foi feito.
