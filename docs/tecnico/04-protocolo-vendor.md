# Protocolo proprietario (Holtek 04d9:fc5c / M721-Pro "Lonewolf2")

Referencia primaria: [sekhnat/redragon-mouse-linux](https://github.com/sekhnat/redragon-mouse-linux)
(`models/holtek-04d9-fc5c.toml`, `docs/hardware-checkpoint.md`), verificado no
mesmo modelo. Implementado em [src-tauri/src/protocol.rs](https://github.com/DYSAIT/driver-linux-m721pro-redragon/blob/master/src-tauri/src/protocol.rs).

## Transporte / frames

Feature reports na interface vendor (usage page `0xFFA0`): ID 2 = 16 B,
ID 3 = 64 B, ID 4 = 256 B. Layout do frame (report ID no byte 0):

```text
byte: 0    1    2        3        4    5 6 7   8..N
      ID   cmd  addr_lo  addr_hi  len  0 0 0   payload
```

- `F5 00` abre sessao; `F5 01` fecha (SEMPRE enviar, mesmo em erro; senao o
  ponteiro para de reportar).
- Leitura: enviar frame `F2` com endereco/tamanho (`SET_FEATURE`), esperar
  ~10 ms, ler resposta com `GET_FEATURE` (payload em offset 8).
- Escrita: frame `F3` com payload no offset 8.
- Commit/refresh apos escritas: `{02 F1 02 flag}` para flags `04 01 02 08 10`.

A leitura direta `GET_FEATURE` sem `SET_FEATURE` retorna apenas um frame curto
de status (contador/uptime), nao os registros.

## Mapa de registros (perfil `p` = 0..4)

| Funcao | Endereco | Layout |
|---|---|---|
| Perfil ativo | `0x002C` len 2 | `{perfil, 0}` |
| Polling | `0x32 + 2p` (p 0..2), `0x38 + 2(p-3)` (p 3..4) len 1 | ms: 1=1000 Hz, 2=500, 4=250, 8=125 |
| LED | `0x0449 + 8p` len 7 | `R G B mode speed mode2 brightness` |
| Pagina de perfil | `0x0042, 0x0102, 0x01B2, 0x0262, 0x0312` len 32 | byte 0 = estagio DPI ativo |
| Estagio DPI | `pagina + 2 + 6s` len 5 | `enabled code_lo code_hi 0 0` |

LED: efeito = `(mode, mode2)`; brilho 0..3; velocidade invertida (vendor grava
`9 - nivel`, 0 quando o efeito nao usa velocidade). Efeitos:
breathing (1,4), rainbow (1,8), steady/full (1,2), wave (2,0), trace (6,0),
reactive (7,0), flash (1,0x10), off (0,0).

DPI: tabela de 238 codigos do sensor 0xD07 em
[src-tauri/src/dpi_table.rs](https://github.com/DYSAIT/driver-linux-m721pro-redragon/blob/master/src-tauri/src/dpi_table.rs). Defaults de
fabrica: 1000, 2000, 4000, 8000, 16000 DPI.

## Cores de estágio de DPI

O firmware não expõe registro de cor por estágio de DPI: ao trocar de estágio
o LED pisca na cor padrão do estágio e depois volta para a cor gravada no
perfil (`0x0449 + 8p`, R G B). O app adota cores indicadoras para cada estágio
(`STAGE_COLORS`): estágio 1 personalizado (salvo em
`~/.config/m721pro/stage_colors.json`, só estágio 1 é aceito por
`save_stage_color`), estágio 2 `[0,0,255]` azul, 3 `[0,255,0]` verde, 4
`[255,0,255]` roxo, 5 `[255,255,0]` amarelo.

- `apply_stage_color`: relê perfil/estágio ativos, regrava a cor do estágio
  ativo no LED do perfil e faz commit.
- `apply_profile`: se `active_stage >= 1`, força a cor padrão do estágio no
  LED gravado; estágio 0 usa a cor escolhida na aba LEDs.
- O app reaplica a cor do estágio sempre que detecta divergência entre o LED
  do perfil ativo e a cor esperada (troca física de DPI/perfil/LED).

## Modos de LED personalizados

`~/.config/m721pro/led_modes.json` guarda pares `{name, led}` (modo, cor,
velocidade, brilho) como atalhos da UI; não é registro do firmware. Salvar com
o mesmo nome (case-insensitive) sobrescreve o modo. A gravação no mouse só
acontece em "Aplicar".

## Botoes / macros

Ainda nao decodificados/validados neste firmware (mapeamento 0x82 + 4*slot por
perfil e registros de macro em 0x478 + 200*slot). Nao escrever nesses registros
sem validar.

## Observacao do probe (GET_FEATURE puro)

Leitura direta dos IDs 2..6 retornou 8 bytes, ex.: `02 08 f6 61 00 00 fa fa`;
os bytes 2-3 sobem +8 a cada chamada (contador). Isso e esperado: os registros
precisam do frame `F2` dentro da sessao `F5`.
