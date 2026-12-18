# ARA 1763 — Fencing Bout Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1763 logo" width="96">

**Lee el combate tocado a tocado: distancia, acciones de hoja y qué probar después.**

## Qué hace

Cuaderno de tocados, distancia y acciones de hoja de esgrima. Lee el combate tocado a tocado: distancia, acciones de hoja y qué probar después.
Interface: piste strip duel — dark premium dashboard, accent `#f472b6`, fully trilingual (English by default, Português, Español).

## Demo sin conexión (salida real)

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

## Interfaz

![Interface](assets/print.png)

## Gráfico

![Chart](assets/grafico.svg)

## Cómo ejecutar

Requiere toolchain de Rust (cargo). Sin crates externos.

```console
$ make check
$ make serve
```

## API local

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz web trilingüe |
| `GET /api/health` | Comprobación de salud |
| `GET /api/demo` | Demo determinista sin conexión en JSON |
| `POST /api/analyze` | Cálculo principal desde un cuerpo JSON |

`GET /api/health` returns `{"ok":true,"agente":"ara1763","porta":17630}`.

## Pruebas

La interfaz trilingüe (EN por defecto, PT, ES; elección guardada en localStorage), el núcleo, la API local y el gráfico determinista están cubiertos por las pruebas.

```console
$ make test
$ make check
```

## Privacidad

Corre solo en `127.0.0.1:17630`. Sin cuenta, sin telemetría, sin red externa, cero dependencias: tus datos nunca salen de esta máquina.

## Límites honestos y seguridad

Solo cuaderno y ayuda de planificación. Esgrime con protección certificada, armas revisadas y supervisión según tu federación; detente con dolor o fallo de equipo. La probabilidad es una heurística simple, no una predicción.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
