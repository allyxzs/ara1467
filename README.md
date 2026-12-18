# ARA 1467 — Young Astronomers

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Safe first nights under the stars, planned like a paper-rocket launch.

A safe astronomy activity planner for kids and families: give the youngest age, the minutes you have, sky condition and what is on the table (paper, flashlight, binoculars…), and it builds a timed sequence from a vetted catalog — constellation stories, Moon sketching, paper-rocket launches, shadow clocks — always with explicit safety rules (never look at the Sun, adult supervision, warm layers, red-light etiquette). The hero is a paper-rocket launch table.

![print](assets/print.png)

![chart](assets/grafico.svg)

## Run

```sh
make demo
make serve   # http://127.0.0.1:14670
./bin/ara1467 plan exemplo/family.json
./bin/ara1467 grafico assets/grafico.svg
./bin/ara1467 --version
```

The web interface is complete in English (default), Portuguese and Spanish, with a visible EN/PT/ES selector and the preference saved in `localStorage`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1467","porta":14670}`
- `GET /api/demo` → deterministic offline demo JSON
- `POST /api/plan` → same analysis as the CLI, JSON in/out

## Example

Input: `exemplo/family.json`. Demo headline: `4 activities · 75 min`.

## Tests

```sh
make check
```

Tests cover the core logic, the three interface languages (same i18n keys in EN/PT/ES), the three READMEs and the deterministic chart.

## Privacy & honest limits

Local-first and private: binds only `127.0.0.1:14670`, standard library only, zero dependencies, no cloud, no telemetry, no external network. This is a planning aid, not professional advice; verify real-world details (careers, child safety, observing conditions, venues) with qualified people and official sources.

## License

MIT © 2026 allyxzs
