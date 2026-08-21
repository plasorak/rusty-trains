# Deterministic RNG

Source: [`examples/src/bin/deterministic_rng.rs`](https://github.com/plasorak/rusty-trains/blob/main/examples/src/bin/deterministic_rng.rs)

```
cargo run -p examples --bin deterministic_rng
cargo test -p examples --bin deterministic_rng
```

## Why this matters

A simulation needs the same seed to produce the same run, every time -- for replay,
debugging, and tests. Rust doesn't give you that for free: `rand::rng()` (the crate's
per-thread default) is seeded from OS entropy independently on every thread. It's
convenient, but explicitly non-reproducible. There's no built-in "global seeded RNG";
determinism is something you build into your own simulation state.

## The pattern: own it, don't share it globally

The obvious shortcut is a global singleton -- a `static` RNG, maybe behind a `Mutex` so
multiple threads can use it safely. That's the wrong tool here. A mutex only fixes
memory-safety: it stops two threads from corrupting the RNG's internal state at the same
time. It does **not** fix determinism, because the *order* in which threads acquire the
lock depends on OS scheduling. Run the same seed twice with several threads racing for
the same global RNG, and you can get two different sequences of draws, even though
nothing crashed and nothing is "wrong" from a memory-safety point of view. A shared lock
also serializes every random call across every thread, which defeats the point of having
multiple threads in the first place.

The pattern used here instead -- and the one upstream A/B Street's `sim` crate used,
before this repo was stripped down to its widgetry/abstio/abstutil base (see
`SimFlags::rng_seed` / `SimFlags::make_rng()` in that crate's git history) -- is:

- Own a single seeded RNG as a field on your simulation state (`Sim::rng` below).
- Seed it once, from a `u64` seed you keep around so the whole run can be reset and
  replayed.
- Thread `&mut rng` (or `&mut self`, if the RNG is a field) through whatever functions
  need randomness. No global, no lock, no singleton.

```rust
struct Sim {
    /// Kept around so the whole simulation can be reset and replayed deterministically.
    rng_seed: u64,
    rng: Mt64,
    trains_spawned: u32,
}

impl Sim {
    fn new(rng_seed: u64) -> Sim {
        Sim {
            rng_seed,
            rng: Mt64::seed_from_u64(rng_seed),
            trains_spawned: 0,
        }
    }
}
```

## Parallelism without losing determinism: per-entity child RNGs

If you eventually want per-entity work to run in parallel -- e.g. each train computing
its own physics on a worker thread -- don't have those workers share `Sim::rng`. Instead,
give each entity its own RNG, deterministically derived from the master seed plus a
stable, order-independent identifier (the entity's ID, not "the order it happened to be
spawned in" if that order itself isn't fixed):

```rust
fn spawn_train(&mut self) -> Train {
    self.trains_spawned += 1;
    let id = self.trains_spawned;
    Train {
        id,
        speed_kmh: self.rng.random_range(80.0..160.0),
        // Derived from the master seed and this train's stable ID, not from `self.rng`,
        // so that spawning trains in parallel later wouldn't affect this draw.
        rng: Mt64::seed_from_u64(self.rng_seed ^ (id as u64).wrapping_mul(0x9E3779B97F4A7C15)),
    }
}
```

Each worker then only ever touches its own RNG stream. Results stop depending on
scheduling order entirely, because there's no shared mutable state left to race over.

## Generator choice: Mersenne Twister over xorshift

The example uses `Mt64` (64-bit Mersenne Twister, from the [`rand_mt`](https://docs.rs/rand_mt)
crate) rather than `rand_xorshift`. Both implement `SeedableRng`, so swapping between them
is a one-line change. The choice came down to period and speed:

| Generator | Period | ns/`u64` draw (this machine, release+LTO) |
|---|---|---|
| xorshift128 (`rand_xorshift`) | 2^128 - 1 | ~3.05 ns |
| Mt64 (`rand_mt`) | 2^19937 - 1 | ~3.20 ns |
| StdRng (ChaCha12, `rand`) | n/a (cryptographic) | ~4.56 ns |

Mersenne Twister's period is vastly larger than xorshift's, and it has better
statistical quality (xorshift is a linear generator over GF(2), which fails some of the
stricter statistical test batteries), for a ~5% throughput cost that's noise next to
everything else a simulation does per tick. `StdRng` is meaningfully slower because it's
doing real cryptographic mixing, which a simulation doesn't need. Neither generator is
cryptographically secure -- don't use either for anything security-sensitive.

## Tests

The example's two `#[test]`s are the actual proof of the determinism claim, not just
narrative:

```rust
#[test]
fn same_seed_same_results() {
    assert_eq!(run(42), run(42));
}

#[test]
fn different_seed_different_results() {
    assert_ne!(run(42), run(43));
}
```
