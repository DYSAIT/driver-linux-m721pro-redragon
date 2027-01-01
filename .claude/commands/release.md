---
description: Release SemVer completa do Redragon M721-Pro (decide versão, CHANGELOG, commit, tag, sync)
argument-hint: "[opcional: patch|minor|major|X.Y.Z]"
---

# /release — release SemVer do Redragon M721-Pro

Você decide a versão e executa a release inteira sozinho; o usuário só manda
o comando. Argumento em `$ARGUMENTS` é opcional — se informado
(`patch|minor|major|X.Y.Z`), use-o; se vazio, analise e escolha.

Regra que NÃO pode ser quebrada: **nunca execute `git push`**. O push é sempre
manual do usuário (CLAUDE.md). O resto é seu.

## Passos

1. Analise o estado atual:
   - `git status`, `git log $(git describe --tags --abbrev=0)..HEAD --oneline`,
     os commits desde a última tag (`v0.1.0` em `fccdafa`);
   - versão atual em `src-tauri/Cargo.toml` e `src-tauri/tauri.conf.json`;
   - `CHANGELOG.md`.
2. Decida a próxima versão SemVer (enquanto MAJOR == 0: breaking sobe MINOR,
   feature nova compatível sobe MINOR, correção sobe PATCH; veja
   `docs/README.md`). Se `$ARGUMENTS` foi dado, ele manda. Explique a decisão
   em uma linha.
3. Atualize `CHANGELOG.md` (Keep a Changelog):
   - mova `## [Não lançado]` para `## [X.Y.Z] - <YYYY-MM-DD>`;
   - se vazio, gere os itens de `git log v<anterior>..HEAD` agrupados em
     Adicionado/Corrigido/Alterado;
   - adicione o link da tag no rodapé.
4. Coordene as branches (implementação vive em `develop`; `master` só recebe
   merge de `develop` na release):
   - `git checkout develop`; garanta que todo o trabalho está commitado nela;
   - `git checkout master && git merge --no-edit develop` (fast-forward quando
     possível); se houver conflito, pare e informe;
   - a partir daqui rode a release na `master`, que ao final sincroniza
     `develop` com `master`.
5. Commite o changelog (`docs(changelog): vX.Y.Z`) e rode
   `./scripts/release.sh X.Y.Z` — ele bumpa `Cargo.toml`/`tauri.conf.json`,
   commita `chore(release): vX.Y.Z`, cria a tag anotada `vX.Y.Z` e sincroniza
   `develop` com `master`. Se a tag já existir localmente no commit de release
   correto, pule o script e retague/atualize o que faltar.
6. Confirme: `git status` limpo, `develop` == `master`, tag `vX.Y.Z` anotada
   apontando para o commit de release, versões coerentes nos dois arquivos.
7. Se a tag ainda não existir no remoto
   (`git ls-remote --tags origin refs/tags/vX.Y.Z` vazio):
   - NÃO faça push;
   - informe a release pronta e passe o comando único de push:
     `git push origin master develop --follow-tags`
   - diga que, depois do push, é só rodar `/release` novamente (sem
     argumento) ou o `gh release create` abaixo para publicar no GitHub.
8. Se a tag já existir no remoto, publique a release no GitHub:
   - extraia a seção `## [X.Y.Z]` do `CHANGELOG.md` (sem o título) para
     `/tmp/release-vX.Y.Z.md`;
   - `gh release create vX.Y.Z --title "vX.Y.Z" --notes-file /tmp/release-vX.Y.Z.md --verify-tag`
     (se a release já existir, `gh release edit vX.Y.Z --notes-file ...`).
9. Responda curto: versão escolhida e por quê, tag/commits, branches
   sincronizadas, link da release ou o comando de push pendente.
