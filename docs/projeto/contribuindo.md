# Contribuindo

Contribuições são bem-vindas: documentação, testes, correções de protocolo,
empacotamento e melhorias de UI.

## Antes de abrir uma issue

- Verifique a [Solução de problemas](../usuario/troubleshooting.md) e o [FAQ](../usuario/faq.md).
- Rode `probe` para anexar o estado do mouse (`probe /dev/hidraw2 state`).
- Informe distro, kernel, versão do app (modal **i**) e modelo exato do mouse.

## Fluxo de código

1. Abra uma issue descrevendo o bug ou proposta antes de mudanças grandes.
2. Implemente na branch **`develop`** (não commite implementação direto na
   `master`).
3. Rode os testes:

   ```bash
   cargo test --manifest-path src-tauri/Cargo.toml
   cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
   ```

   O workflow `ci.yml` roda os dois em todo push e pull request.

4. Para mudanças de UI, teste o app (`cargo tauri dev`) e, se possível, em
   tema escuro/claro e com teclado (foco visível).

## Padrões

- Rust: código enxuto, stdlib primeiro; `cargo fmt`/sem warnings novos.
- UI: um arquivo `ui/index.html` (HTML/CSS/JS vanilla, sem dependências
  externas); manter acessibilidade (roles/aria/labels/foco por teclado) e o
  design system de [ds.md](../interface/ds.md).
- Protocolo: mudanças de endereços/frames devem citar evidência (captura
  `usbmon`/probe) na PR/issue. Não habilitar escrita em registros não
  validados (botões/macros).
- Documentação: páginas em `docs/` entram no `nav` do `mkdocs.yml`; o build CI
  roda `mkdocs build --strict`.

## Enviar mudanças

- Faça commits pequenos e descriptivos (padrão `tipo(escopo): resumo`).
- Abra a pull request para `develop` explicando o que mudou e como testou.
- Release é feita pela mantenedora via `/release` (CHANGELOG, tag, merge de
  `develop` em `master` e assets).

## Licença

Ao contribuir, você concorda em licenciar sua contribuição sob a licença MIT
do projeto (veja `LICENSE`).
