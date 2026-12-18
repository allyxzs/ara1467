# ARA 1467 — Young Astronomers

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Primeiras noites seguras sob as estrelas, planejadas como um lançamento de foguete de papel.

Um planejador seguro de atividades de astronomia para crianças e famílias: informe a menor idade, os minutos disponíveis, a condição do céu e o que há na mesa (papel, lanterna, binóculos…), e ele monta uma sequência cronometrada de um catálogo revisado — histórias de constelações, desenho da Lua, foguetes de papel, relógios de sombra — sempre com regras explícitas de segurança (nunca olhar para o Sol, supervisão de adulto, roupas quentes, luz vermelha).

![print](assets/print.png)

![gráfico](assets/grafico.svg)

## Como rodar

```sh
make demo
make serve   # http://127.0.0.1:14670
./bin/ara1467 plan exemplo/family.json
./bin/ara1467 grafico assets/grafico.svg
./bin/ara1467 --version
```

A interface web é completa em inglês (padrão), português e espanhol, com seletor EN/PT/ES visível e preferência salva em `localStorage`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1467","porta":14670}`
- `GET /api/demo` → JSON da demonstração offline determinística
- `POST /api/plan` → mesma análise da CLI, JSON de entrada/saída

## Exemplo

Entrada: `exemplo/family.json`. Resultado principal da demonstração: `4 activities · 75 min`.

## Testes

```sh
make check
```

Os testes cobrem o núcleo, os três idiomas da interface (mesmas chaves i18n em EN/PT/ES), os três READMEs e o gráfico determinístico.

## Privacidade e limites honestos

Local e privado: escuta só em `127.0.0.1:14670`, só biblioteca padrão, zero dependências, sem nuvem, sem telemetria, sem rede externa. É uma ajuda de planejamento, não aconselhamento profissional; confira detalhes do mundo real (carreiras, segurança de crianças, condições de observação, locais) com pessoas qualificadas e fontes oficiais.

## Licença

MIT © 2026 allyxzs
