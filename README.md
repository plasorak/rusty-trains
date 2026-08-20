# Train sim (base)

This is a fork of [a-b-street/abstreet](https://github.com/a-b-street/abstreet), kept only
down to the reusable, road/traffic-agnostic layer, as a base for a train-network simulator:

- [`widgetry`](widgetry/) — GPU-backed UI toolkit (panels, widgets, canvas, event loop),
  runs natively and on wasm.
- [`abstio`](abstio/) — cross-platform async file/asset I/O.
- [`abstutil`](abstutil/) — general utilities (timing, logging, collections).
- [`widgetry_demo`](widgetry_demo/) — a minimal example app built on the three crates
  above; a good starting point.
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

Licensed under Apache-2.0, same as upstream (see [LICENSE](LICENSE)). All credit for
`widgetry`/`abstio`/`abstutil`/`geom` goes to the original A/B Street authors.
