# ARA 1763 — Fencing Bout Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1763 logo" width="96">

**Read the bout touch by touch: distance, blade actions and what to try next.**

## What it does

Fencing touches, distance and blade actions notebook. Read the bout touch by touch: distance, blade actions and what to try next.
Interface: piste strip duel — dark premium dashboard, accent `#f472b6`, fully trilingual (English by default, Português, Español).

## Offline demo (real output)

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

## Chart

![Chart](assets/grafico.svg)

## How to run

Requires a Rust toolchain (cargo). No external crates.

```console
$ make check
$ make serve
```

## Local API

| Route | Description |
|---|---|
| `GET /` | Trilingual web interface |
| `GET /api/health` | Health check |
| `GET /api/demo` | Deterministic offline demo as JSON |
| `POST /api/analyze` | Main calculation from a JSON body |

`GET /api/health` returns `{"ok":true,"agente":"ara1763","porta":17630}`.

## Tests

Trilingual UI (EN default, PT, ES; choice saved in localStorage), core logic, local API and deterministic chart are covered by the test suite.

```console
$ make test
$ make check
```

## Privacy

Runs only on `127.0.0.1:17630`. No account, no telemetry, no external network, zero dependencies — your data never leaves this machine.

## Honest limits & safety

Notebook and planning aid only. Fence with certified protective equipment, checked weapons and supervision under your federation's rules; stop with pain or equipment failure. Win-chance figures are a simple heuristic, not a prediction.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
