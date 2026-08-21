# Rusty Trains

A train network simulator, built on a stripped-down base of
[A/B Street](https://github.com/a-b-street/abstreet)'s reusable, road/traffic-agnostic
layer: [`widgetry`](https://github.com/a-b-street/abstreet/tree/main/widgetry) (UI
toolkit), [`abstio`](https://github.com/a-b-street/abstreet/tree/main/abstio)
(cross-platform file/asset I/O), and
[`abstutil`](https://github.com/a-b-street/abstreet/tree/main/abstutil) (general
utilities). See the [repo README](https://github.com/plasorak/rusty-trains) for the
full crate layout and how to run things locally.

## Examples

Standalone, runnable examples live in [`examples/`](https://github.com/plasorak/rusty-trains/tree/main/examples)
at the repo root, each as its own `src/bin/*.rs`. See the [Examples](examples/deterministic-rng.md)
section for write-ups of what they demonstrate.

## Sim

[`sim/`](https://github.com/plasorak/rusty-trains/tree/main/sim) holds the physics
building blocks for train dynamics -- running resistance, rotating mass, grade
resistance, tractive/braking effort -- as individually testable SI-unit functions. See
[Train Dynamics](sim/train-dynamics.md) for the physics behind each one.
