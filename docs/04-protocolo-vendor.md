# Protocolo proprietário (superfície conhecida)

## O que os descritores provam

Interface 2 (usuário/vendor) declara:

- **Feature reports** (leitura e escrita via control EP0 / `HIDIOCGFEATURE` /
  `HIDIOCSFEATURE`):
  - ID 2: 15 bytes de payload
  - ID 3: 63 bytes
  - ID 4: 255 bytes
  - ID 5: 1023 bytes
  - ID 6: 2047 bytes
- **Input reports** (via EP3 IN interrupt, 8 bytes, intervalo 4 ms):
  - ID 7: 7 bytes de payload
  - ID 8: 7 bytes de payload
- **Input report** ID 1: 2 usages consumer (uint16 LE) + 3 bytes padding.

Nada de Output report. Não há HID report de configuração curta de 8 bytes —
logo DPI/polling/RGB/remap devem morar nos feature reports 2–4 (e os grandes
5–6 provavelmente guardam perfis/macros ou firmware).

## Hipótese de trabalho

Chip Holtek gaming mouse (família usada por vários clones Redragon).
Padrões já vistos em periféricos Holtek/Redragon:

- Configuração curta trafega em feature report de ~15–64 bytes com
  `[report_id, cmd/opcode, payload...]`, checksum/soma no final em alguns modelos.
- Existem comandos de leitura/escrita de perfil, DPI, polling rate, cor/modo
  de LED e mapeamento de botões.
- Reports grandes (1024/2048 bytes) são típicos de upload de tabela de
  macros/perfil ou atualização de firmware.
- Interface 1 (teclado 6KRO) é usada quando um botão do mouse é remapeado para
  tecla/atalho ou macro.

**Nada disso está confirmado ainda.** É preciso ler os feature reports ao vivo
(sem escrever) e observar os bytes que mudam quando a configuração muda
(software oficial, botões DPI, etc.). Ver [06-probing-ao-vivo.md](06-probing-ao-vivo.md).

## Perguntas a responder no probing

1. Feature ID 2..6 retornam dados válidos ou stall?
2. Quais bytes mudam entre leituras consecutivas (campos voláteis vs.
   configuração persistente)?
3. Qual report carrega DPI atual / estágios de DPI?
4. Qual carrega polling rate?
5. Qual carrega cor/efeito de LED?
6. Qual carrega mapeamento de botões?
7. Reports de input 7 e 8: quando disparam? Conteúdo?
8. Existe comando de troca de perfil / reset para defaults?
9. Checksum: existe? Onde?
