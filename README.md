# Rusty Trains

A train network simulator, built on a fork of
[a-b-street/abstreet](https://github.com/a-b-street/abstreet) kept only down to its
reusable, road/traffic-agnostic layer:

- [`widgetry`](widgetry/) — GPU-backed UI toolkit (panels, widgets, canvas, event loop),
  runs natively and on wasm.
- [`abstio`](abstio/) — cross-platform async file/asset I/O.
- [`abstutil`](abstutil/) — general utilities (timing, logging, collections).
- [`widgetry_demo`](widgetry_demo/) — a minimal example app built on the three crates
  above; a good starting point.
- [`examples`](examples/) — standalone, runnable examples (`cargo run -p examples --bin
  <name>`), one per topic, each documented in more depth under [`docs/`](docs/).
- [`sim`](sim/) — physics building blocks for train dynamics (running resistance,
  rotating mass, grade resistance, tractive/braking effort), all in SI units (kg, m, s).
  See [`docs/sim/train-dynamics.md`](docs/sim/train-dynamics.md).
- [`geom`](https://github.com/a-b-street/geom) — geometry primitives, pulled in as an
  external dependency.

A/B Street's road network, traffic simulation, scenario/import pipeline, and all of its
apps have been removed — none of that models rail (its "transit" is buses/light-rail
riding on ordinary road lanes via car-following logic, not real track topology), so it
wasn't a fit to build on.

Run the example app:

```
cargo run -p widgetry_demo
```

## Docs

The [`docs/`](docs/) folder is a [MkDocs](https://www.mkdocs.org/) site (config in
[`mkdocs.yaml`](mkdocs.yaml)), covering topics in more depth than fits in this README —
starting with the [examples](examples/). Python tooling (currently just MkDocs) is
pinned via [`pyproject.toml`](pyproject.toml)/`uv.lock` and managed with
[`uv`](https://docs.astral.sh/uv/):

```
uv run mkdocs serve   # live-reloading local preview at http://127.0.0.1:8000
```

It's published automatically to GitHub Pages on every push to `main` (see
[`.github/workflows/docs.yml`](.github/workflows/docs.yml)).

Licensed under Apache-2.0, same as upstream (see [LICENSE](LICENSE)). All credit for
`widgetry`/`abstio`/`abstutil`/`geom` goes to the original A/B Street authors.
