# Site de documentação (MkDocs)

Este repositório publica a documentação como site estático usando **MkDocs** com
o tema **Read the Docs**, no mesmo modelo do projeto NexSecCyber.

## Publicação

- URL: <https://dysait.github.io/driver-linux-m721pro-redragon/>
- Workflow: `.github/workflows/pages.yml`
- Gatilhos: push na branch `master` ou execução manual (`workflow_dispatch`)
- Build: `mkdocs build --strict` com Python 3.12
- Deploy: GitHub Pages via `actions/deploy-pages`

O workflow falha se houver link quebrado ou página fora da navegação.

## Estrutura

| Arquivo | Função |
|---|---|
| `mkdocs.yml` | Configuração do site: navegação, tema, `site_url`, `repo_url`, `edit_uri`, CSS/JS e extensões Markdown |
| `requirements-docs.txt` | Dependência fixada: `mkdocs==1.6.1` |
| `hooks/llms.py` | Hook `on_post_build` que gera `llms.txt` e `llms-full.txt` no build |
| `docs/index.md` | Home: hero, download, screenshot, recursos e cards de navegação |
| `docs/usuario/` | Guia do usuário: overview, instalação e downloads, atualização do app, compatibilidade, troubleshooting, FAQ e roadmap |
| `docs/tecnico/` | Documentação técnica: hardware USB, HID, Linux/hidraw, protocolo, arquitetura e probing |
| `docs/interface/ds.md` | Design system: tokens, tipografia, layout, componentes reais da UI |
| `docs/projeto/` | Contribuindo, changelog, análise técnica e esta página do site |
| `docs/screenshots/` | Capturas das 5 telas e dos modais de informações e de atualização |
| `docs/assets/logo.png` | Ícone exibido na barra lateral |
| `docs/stylesheets/extra.css` | Tema claro/escuro, acento vermelho, código, tabelas, TOC e galeria de capturas |
| `docs/javascripts/extra.js` | Alternância de tema persistida, copiar código, TOC ativa e modal de ampliação das capturas |
| `docs/mkp/` | Referências visuais de design excluídas do site (`exclude_docs`) |

## Rodar localmente

```bash
python3 -m venv .venv-docs
.venv-docs/bin/pip install -r requirements-docs.txt
.venv-docs/bin/mkdocs serve -a 127.0.0.1:8000
```

Abrir `http://127.0.0.1:8000/`. Alterações em `docs/` recarregam sozinhas.

Gerar o site em `site/`:

```bash
.venv-docs/bin/mkdocs build --strict
```

## Recursos do site

- Tema claro e escuro com botão no topo; escolha salva em `localStorage` (`docs-theme`).
- Índice lateral da página gerado automaticamente a partir de `h2`/`h3`.
- Blocos de código com botão **Copiar**.
- Galeria de capturas em `docs/usuario/overview.md`: clique na imagem abre um `<dialog>` ampliado com legenda; fecha por `✕`, `Esc` ou clique no fundo.
- `llms.txt` lista as páginas da navegação com resumos; `llms-full.txt` reúne o conteúdo das páginas em um arquivo para consumo por agentes.
- Links externos do menu **Projeto** apontam para o repositório GitHub e para `LICENSE`.

## Manutenção

1. Ao adicionar uma página em `docs/`, incluir no `nav` de `mkdocs.yml` para evitar aviso no modo `--strict`.
2. Capturas ficam em `docs/screenshots/` com nomes `tela-*.png` e `modal-*.png`.
3. Não usar caminhos locais de desenvolvimento na documentação do produto.
4. Rodar `mkdocs build --strict` antes de encerrar alterações na documentação.
