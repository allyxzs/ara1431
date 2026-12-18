<p align="center"><img src="assets/demo.gif" alt="ARA 1431 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1431 logo" width="120"></p>

# ARA 1431 — Terraforming Sandbox

**Mostradores climáticos para um planeta frio — séculos incluídos, hype excluído.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1431/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1431 é uma caixa de areia de terraformação: defina temperatura inicial/alvo, pressão inicial, aquecimento por gases e escurecimento do albedo por século, ganho de pressão e horizonte de simulação. Um modelo de uma caixa com retornos decrescentes integra século a século e relata quando (se é que) o alvo é atingido, temperatura/pressão finais e marcos.

- Mostradores climáticos do planeta: temperatura, pressão e tempo
- Integração século a século com retornos decrescentes de aquecimento
- Marcos a cada 10 séculos e veredito que diz 'milênios' em voz alta
- Curva de temperatura gerada pelo próprio código
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + local JSON API, deterministic offline demo

## Interface

![ARA 1431](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, standard library only, no external crates)

```bash
./bin/ara1431 demo
./bin/ara1431 simulate exemplo/cenario.json
./bin/ara1431 grafico assets/grafico.svg
./bin/ara1431 serve   # http://127.0.0.1:14310
make check
```

## Demo determinística

```text
ARA 1431 — Terraforming Sandbox (demo, 2026-12-18)
240 K -> 282 K target · 6 kPa start · warming 4.2 K/century
- century 0    240.0 K
- century 10   268.9 K
target reached in 17 centuries (1700 years) · final 282.0 K · 48.5 kPa
verdict: reached
```

## Entrada de exemplo

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1431","porta":14310}` |
| GET | `/api/demo` | resultado da demo determinística |
| POST | `/api/simulate` | cálculo principal a partir de JSON |

## Testes

```bash
make check
```

Matemática da simulação (atingido/lento/travado), validação, determinismo da demo e do gráfico, leitura de JSON, dicionários trilíngues com chaves idênticas e os três READMEs se linkando.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:14310`, sem rede externa, sem CDN, sem telemetria, sem conta. Suas entradas nunca saem desta máquina.

## Limites honestos

Clima de brinquedo de uma caixa só, não um modelo climático planetário. Terraformação real enfrenta retroalimentações desconhecidas, limites de recursos, regras de proteção planetária e ética; qualquer proposta real exige ciência planetária revisada por pares. Esta caixa de areia só ensina escalas de tempo — não torna um planeta frio habitável no papel nem em lugar nenhum.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
