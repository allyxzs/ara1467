# ARA 1467 — Young Astronomers

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Primeras noches seguras bajo las estrellas, planificadas como un lanzamiento de cohete de papel.

Un planificador seguro de actividades de astronomía para niños y familias: indica la edad menor, los minutos disponibles, el estado del cielo y lo que hay en la mesa (papel, linterna, prismáticos…), y construye una secuencia cronometrada de un catálogo revisado: historias de constelaciones, dibujo de la Luna, cohetes de papel, relojes de sombra, siempre con reglas explícitas de seguridad (nunca mirar al Sol, supervisión adulta, ropa de abrigo, luz roja).

![captura](assets/print.png)

![gráfico](assets/grafico.svg)

## Cómo ejecutar

```sh
make demo
make serve   # http://127.0.0.1:14670
./bin/ara1467 plan exemplo/family.json
./bin/ara1467 grafico assets/grafico.svg
./bin/ara1467 --version
```

La interfaz web está completa en inglés (predeterminado), portugués y español, con selector EN/PT/ES visible y preferencia guardada en `localStorage`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1467","porta":14670}`
- `GET /api/demo` → JSON de la demostración determinista sin conexión
- `POST /api/plan` → mismo análisis que la CLI, JSON de entrada/salida

## Ejemplo

Entrada: `exemplo/family.json`. Resultado principal de la demostración: `4 activities · 75 min`.

## Pruebas

```sh
make check
```

Las pruebas cubren el núcleo, los tres idiomas de la interfaz (mismas claves i18n en EN/PT/ES), los tres README y el gráfico determinista.

## Privacidad y límites honestos

Local y privado: escucha solo en `127.0.0.1:14670`, solo biblioteca estándar, cero dependencias, sin nube, sin telemetría, sin red externa. Es una ayuda de planificación, no asesoramiento profesional; verifica los detalles del mundo real (carreras, seguridad infantil, condiciones de observación, lugares) con personas cualificadas y fuentes oficiales.

## Licencia

MIT © 2026 allyxzs
