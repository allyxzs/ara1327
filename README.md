# ARA 1327 · Traditional Music Archive

**English** · [Português](README.pt-BR.md) · [Español](README.es.md) — [README.md](README.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> A tape recorder that preserves traditional music records and metadata.

Family ARA 13xx · Culture, Memory & Future. Local and private, standard library only, zero dependencies.

## What it does

ARA 1327 preserves traditional music records and metadata. The web interface is complete in English, Portuguese and Spanish (EN/PT/ES selector, preference saved in localStorage, English by default). The same core powers the CLI, the JSON API and the page, always on `127.0.0.1:13270`.

Input format: records with id, title, format (reel/cassette/vinyl/digital), year, checksum (true/false), metadataFields (0-8) and copies. See [`exemplo/records.json`](exemplo/records.json).

## Offline demo (real output)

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

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## How to run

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

## Tests

`make check` runs the test suite (including trilingual UI/README checks), regenerates the chart and diffs it byte for byte, and runs the demo and the example command.

## Privacy

Local and private: binds only to `127.0.0.1:13270`, no external network, no CDN, no telemetry, no accounts. Your collection data never leaves this machine.

## Honest limits

It reasons only over the JSON you provide. It does not fetch catalogs, audio, rights databases or official sources, and it does not verify ownership, authenticity or cultural attribution. Scores are transparent heuristics for organizing your own collection — confirm rights and context with the people and institutions involved before publishing or reusing any material.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
