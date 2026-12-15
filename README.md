# ARA 607 — Backup Automático

![Demonstração do Backup Automático](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 607">

**Despensa de conservas: potes datados, selo de verificação.**

O Backup Automático copia uma pasta sua para um **pote datado** (outra pasta
local que você indicar), grava junto um **manifesto SHA-256** de cada
arquivo e depois **verifica** o pote arquivo a arquivo: íntegro, alterado,
faltando ou extra. Ele também calcula a **retenção** (quantos potes guardar,
quais saem) e a **próxima execução** do horário programado. Backup bom é
backup verificado.

> **Local, só local.** Nada sai da máquina: origem e destino são pastas que
> você indica na CLI — sem nuvem, sem conta, sem credencial. Se um destino
> exibido contiver segredo (`token=…`), ele aparece mascarado (`••••1234`).
> Demo e testes são 100% offline sobre `exemplo/origem/` (simulação local
> rotulada como tal).

![Interface do Backup Automático](assets/print.png)

## O que cada pote guarda

- Cópia fiel da pasta de origem, em `destino/rótulo/` (ex.: `2026-12-15/`).
- `MANIFESTO-ara607.txt` com caminho, bytes e **SHA-256** de cada arquivo
  (implementação própria, sem crates — só a biblioteca padrão do Rust).
- **Verificação** posterior contra o manifesto, com selo ✓ quando íntegro.
- **Duplicados detectados** pelo hash (mesmo conteúdo, nomes diferentes).

## Exemplos reais (demo offline, valores conferidos)

A demo examina `exemplo/origem/`:

| Arquivo | Tamanho | SHA-256 (início) |
|---|---|---|
| `documentos/contrato.txt` | 146 B | `832b9e53154f…` |
| `documentos/receitas.txt` | 113 B | `e781a304f384…` |
| `notas/ideias.txt` | 102 B | `561f263f409d…` |
| `notas/receitas-copia.txt` | 113 B | `e781a304f384…` |
| `planilha.csv` | 92 B | `9a592416d7a8…` |

- **5 arquivos, 566 B** no total, **1 duplicado** pelo SHA-256 (as receitas).
- Verificação do pote: **selo ✓ íntegro (5 íntegros)**.
- Retenção mantendo 3 de 2026-12-08…14: ficam **12, 13 e 14**; saem 08–11.
- Próxima execução diária às 02:30 a partir de 2026-12-15 03:45:
  **2026-12-16 02:30**.

![Gráfico dos potes da demo](assets/grafico.svg)

## Como rodar

Só Rust (cargo) da biblioteca padrão — nenhuma crate externa.

```bash
./bin/ara607 demo                                        # demonstração offline
./bin/ara607 manifesto ~/documentos                      # manifesto SHA-256
./bin/ara607 copiar ~/documentos /mnt/backup 2026-12-15  # lacra um pote datado
./bin/ara607 verificar /mnt/backup/2026-12-15 /mnt/backup/2026-12-15/MANIFESTO-ara607.txt
./bin/ara607 retencao 3 2026-12-08 2026-12-09 2026-12-10 2026-12-11 2026-12-12 2026-12-13 2026-12-14
./bin/ara607 proxima "2026-12-15 03:45" 02:30            # próxima execução
./bin/ara607 grafico assets/grafico.svg                  # regenera o gráfico
./bin/ara607 serve                                       # http://127.0.0.1:6070
```

Para programar de verdade, chame o `copiar` pelo agendador do seu sistema
(cron/systemd/launchd) no horário que o `proxima` indicar — a ferramenta em
si não fica residente nem acessa a rede.

## Interface web

Em `http://127.0.0.1:6070` (só localhost) fica a despensa: armário de
madeira, prateleira com os potes de vidro de tampa rosqueada, rótulo datado
e o selo ✓ de verificação em cada pote. No caderno da despensa, o resumo da
demo e a calculadora da próxima conserva.

## API JSON

| Rota | O que faz |
|---|---|
| `GET /api/health` | saúde do agente |
| `GET /api/demo` | manifesto e resumo da demo offline (JSON) |
| `POST /api/proxima` | `{agora, hora}` → próxima execução diária |

## Testes

```bash
make test    # cargo test: SHA-256, manifesto, cópia/verificação, retenção, servidor
make check   # testes + gráfico byte a byte
```

## Privacidade

Local e privado por desenho: sem nuvem, sem CDN, sem telemetria, sem
credenciais. Segredos em destinos exibidos são mascarados.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
