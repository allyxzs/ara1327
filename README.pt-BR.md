# ARA 1327 · Arquivo de Música Tradicional

**English** · [Português](README.pt-BR.md) · [Español](README.es.md) — [README.md](README.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Um gravador de fita que preserva registros e metadados de música tradicional.

Família ARA 13xx · Cultura, Memória & Futuro. Local e privado, só biblioteca padrão, zero dependências.

## O que faz

ARA 1327 preserva registros e metadados de música tradicional. The web interface is complete in English, Portuguese and Spanish (EN/PT/ES selector, preference saved in localStorage, English by default). The same core powers the CLI, the JSON API and the page, always on `127.0.0.1:13270`.

Formato de entrada: registros com id, title, format (reel/cassette/vinyl/digital), year, checksum (true/false), metadataFields (0-8) e copies. See [`exemplo/records.json`](exemplo/records.json).

## Demo offline (saída real)

```console
$ ./bin/ara1327 demo
{
  "agente": "ara1327",
  "referenceDate": "2026-12-17",
  "summary": {
    "records": 8,
    "urgent": 3,
    "avgCompletenessPct": 73.4,
    "avgRisk": 52.6,
    "withoutChecksum": 5,
    "singleCopy": 3
  },
  "items": [
    {
      "name": "Coco de Roda — rolo",
      "detail": "reel · 1959 · urgent",
      "score": 91.8
    },
    {
      "name": "Congada do Rosário — fita de rolo",
      "detail": "reel · 1968 · urgent",
      "score": 83.5
    },
  ... (full JSON in the demo command)
```

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```sh
./bin/ara1327 demo
./bin/ara1327 audit exemplo/records.json
./bin/ara1327 grafico assets/grafico.svg
./bin/ara1327 serve        # http://127.0.0.1:13270/
./bin/ara1327 --version
make check
```

Language: Rust (standard library only). CLI accepts `--lang en|pt|es`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1327","porta":13270}`
- `GET /api/demo` → deterministic offline demo as JSON
- `POST /api/audit` → same JSON as the `audit` command

## Testes

`make check` runs the test suite (including trilingual UI/README checks), regenerates the chart and diffs it byte for byte, and runs the demo and the example command.

## Privacidade

Local and private: binds only to `127.0.0.1:13270`, no external network, no CDN, no telemetry, no accounts. Your collection data never leaves this machine.

## Limites honestos

Ele raciocina apenas sobre o JSON que você fornece. Não busca catálogos, áudios, bases de direitos nem fontes oficiais, e não verifica titularidade, autenticidade ou atribuição cultural. As pontuações são heurísticas transparentes para organizar seu próprio acervo — confirme direitos e contexto com as pessoas e instituições envolvidas antes de publicar ou reutilizar qualquer material.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
