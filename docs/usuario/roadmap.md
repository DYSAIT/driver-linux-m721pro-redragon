# Roadmap

Plano de evolução do Redragon M721-Pro Linux Configurator (pode mudar conforme
feedback e validação no hardware).

## 0.2.x — consolidação (atual)

- Configuração de DPI, polling, LEDs e presets estáveis.
- Sincronização com botões físicos do mouse e cor por estágio de DPI.
- Empacotamento: pacote Arch, `.deb`, `.rpm`, AppImage e tarball com
  `install.sh`.
- Aviso de nova versão e auto-atualização do binário manual.
- Documentação de usuário (instalação, downloads, troubleshooting, FAQ).

## 0.3.x — distribuição

- Publicar PKGBUILD no AUR (`m721pro`).
- Instalação da regra udev no AppImage / assistente de primeiro uso.
- Repositório de pacotes (ou instruções Copr/PPA) para atualização via
  gerenciador de pacotes.
- Atualização in-app assinada para AppImage (`tauri-plugin-updater`).

## 0.4.x — testes e estabilidade

- Mais testes unitários: parsing F2/F3/F5, tabela de DPI, presets e
  recuperação de erro de I/O.
- Testes de desconexão USB durante operação.
- Modularização opcional da UI (`index.html` → CSS/JS separados, sem bundler).

## 0.5.x — botões e macros

- Remapeamento dos 9 botões e gravação de macros.
- **Bloqueado** até validar os registros no firmware do M721-Pro.

## 0.6.x — configurações avançadas

- Velocidade/aceleração do ponteiro, scroll e double-click.
- Importar/exportar presets entre máquinas.

## 1.0.0 — estável

- API de protocolo congelada, pacotes em todos os formatos suportados e
  cobertura de testes considerada suficiente.

Itens fora do escopo: driver de kernel substituto, suporte Windows/macOS e
outros modelos Redragon sem validação de protocolo.
