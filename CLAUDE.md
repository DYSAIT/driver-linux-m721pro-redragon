# Regras do projeto (Redragon M721-Pro)

- **Implementação sempre em `develop`**: todo código, correção ou doc novo é
  commitado na branch `develop`.
- **`master` só recebe merge de `develop`** (fast-forward quando possível) na
  hora da release; não commitar implementação direto na `master`.
- Após a release/tag, `develop` deve ficar igual a `master` para evitar
  conflitos.
- Push (`git push origin master develop --follow-tags`) só depois de autorização
  explícita do usuário na release.
- Commit somente com autorização explícita do usuário, mostrando preview.
- Release: comando `/release` (`.claude/commands/release.md`) + `scripts/release.sh`.
