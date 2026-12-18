<p align="center"><img src="assets/demo.gif" alt="ARA 1431 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1431 logo" width="120"></p>

# ARA 1431 — Terraforming Sandbox

**Diales climáticos para un planeta frío — siglos incluidos, exageración excluida.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1431/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1431 es una caja de arena de terraformación: define temperatura inicial/objetivo, presión inicial, calentamiento por gases y oscurecimiento del albedo por siglo, ganancia de presión y horizonte de simulación. Un modelo de una caja con rendimientos decrecientes integra siglo a siglo e informa cuándo (si acaso) se alcanza el objetivo, temperatura/presión finales e hitos.

- Diales climáticos del planeta: temperatura, presión y tiempo
- Integración siglo a siglo con rendimientos decrecientes de calentamiento
- Hitos cada 10 siglos y un veredicto que dice «milenios» en voz alta
- Curva de temperatura generada por el propio código
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + local JSON API, deterministic offline demo

## Interfaz

![ARA 1431](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust, standard library only, no external crates)

```bash
./bin/ara1431 demo
./bin/ara1431 simulate exemplo/cenario.json
./bin/ara1431 grafico assets/grafico.svg
./bin/ara1431 serve   # http://127.0.0.1:14310
make check
```

## Demo determinista

```text
ARA 1431 — Terraforming Sandbox (demo, 2026-12-18)
240 K -> 282 K target · 6 kPa start · warming 4.2 K/century
- century 0    240.0 K
- century 10   268.9 K
target reached in 17 centuries (1700 years) · final 282.0 K · 48.5 kPa
verdict: reached
```

## Entrada de ejemplo

Consulta [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1431","porta":14310}` |
| GET | `/api/demo` | resultado de la demo determinista |
| POST | `/api/simulate` | cálculo principal desde JSON |

## Pruebas

```bash
make check
```

Matemática de la simulación (alcanzado/lento/estancado), validación, determinismo de la demo y del gráfico, lectura de JSON, diccionarios trilingües con claves idénticas y los tres README enlazándose.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:14310`, sin red externa, sin CDN, sin telemetría, sin cuenta. Tus datos nunca salen de esta máquina.

## Límites honestos

Un clima de juguete de una sola caja, no un modelo climático planetario. La terraformación real enfrenta retroalimentaciones desconocidas, límites de recursos, normas de protección planetaria y ética; cualquier propuesta real exige ciencia planetaria revisada por pares. Esta caja de arena solo enseña escalas de tiempo — no vuelve habitable un planeta frío ni en el papel ni en ninguna parte.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Consulta [LICENSE](LICENSE).
