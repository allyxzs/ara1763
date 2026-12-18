# ARA 1763 — Fencing Bout Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1763 logo" width="96">

**Leia o combate toque a toque: distância, ações de lâmina e o próximo passo.**

## O que faz

Caderno de toques, distância e ações de lâmina da esgrima. Leia o combate toque a toque: distância, ações de lâmina e o próximo passo.
Interface: piste strip duel — dark premium dashboard, accent `#f472b6`, fully trilingual (English by default, Português, Español).

## Demo offline (saída real)

```console
$ ./bin/ara1763 demo
ARA 1763 — Fencing Bout Notebook (demo, 2026-12-18)
score 11–9 to 15 | touches needed: you 4, opponent 6
attack 6/16 (38%) | parry-riposte 3/10 (30%) | riposte 2/8 (25%)
efficiency 32% | tempo balanced | win chance 76% (heuristic)
best action act_attack | next tactic rec_press
Check mask, glove and weapon before every bout.
```

Example input: [`exemplo/bout.json`](exemplo/bout.json)

```console
$ ./bin/ara1763 analyze exemplo/bout.json
$ ./bin/ara1763 grafico assets/grafico.svg
$ ./bin/ara1763 serve   # http://127.0.0.1:17630/
```

## Interface

![Interface](assets/print.png)

## Gráfico

![Chart](assets/grafico.svg)

## Como rodar

Requer toolchain Rust (cargo). Sem crates externas.

```console
$ make check
$ make serve
```

## API local

| Rota | Descrição |
|---|---|
| `GET /` | Interface web trilíngue |
| `GET /api/health` | Verificação de saúde |
| `GET /api/demo` | Demo offline determinística em JSON |
| `POST /api/analyze` | Cálculo principal a partir de JSON |

`GET /api/health` returns `{"ok":true,"agente":"ara1763","porta":17630}`.

## Testes

Interface trilíngue (EN padrão, PT, ES; escolha salva em localStorage), núcleo, API local e gráfico determinístico são cobertos pelos testes.

```console
$ make test
$ make check
```

## Privacidade

Roda apenas em `127.0.0.1:17630`. Sem conta, sem telemetria, sem rede externa, zero dependências — seus dados nunca saem desta máquina.

## Limites honestos e segurança

Apenas caderno e ajuda de planejamento. Esgrima com equipamento de proteção certificado, armas verificadas e supervisão pelas regras da sua federação; pare com dor ou falha de equipamento. A chance de vitória é heurística simples, não previsão.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
