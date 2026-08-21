# Train Dynamics

Source: [`sim/`](https://github.com/plasorak/rusty-trains/tree/main/sim)

```
cargo test -p sim
```

The `sim` crate is a set of small, individually testable physics functions for train
dynamics -- not a simulation loop. They're meant to be called from wherever the actual
simulation core ends up living, to compute the net force on a train and turn that into an
acceleration each tick.

## Units: SI, always

Every function in this crate uses SI units throughout: **kilograms** for mass, **meters**
and **meters per second** for distance and speed, **newtons** for force, **watts** for
power, **seconds** for time. There is no unit conversion inside the crate, and no
function takes or returns anything in km/h, mph, tons, or lb -- if track data or a UI
gives you a speed in km/h, convert it to m/s at that boundary, before it reaches `sim`.

This matters more here than it would in most crates, because train physics literature is
a minefield of unit systems -- the original 1926 Davis paper is in lb/ton and mph,
British practice uses gradients as "1 in *n*", American practice uses percent, some
tractive effort tables are in kgf. Picking one system (SI) and enforcing it at every
function boundary means a coefficient or a mass either is or isn't in the right units --
there's no silent "which convention was this constant in again?" bug waiting to happen
inside the crate itself.

## Running resistance: the Davis equation

[`davis_resistance_n(a, b, c, speed_mps)`](https://github.com/plasorak/rusty-trains/blob/main/sim/src/resistance.rs)
computes the resistance (N) a train experiences from rolling and air resistance, via the
Davis equation (W.J. Davis Jr., 1926):

```
R(v) = a + b*v + c*v^2
```

- `a` (N) -- speed-independent terms: journal/rolling friction.
- `b` (N per m/s) -- linear term: mechanical and flange friction.
- `c` (N per (m/s)^2) -- quadratic term: aerodynamic drag.

All three coefficients are train-specific (weight, axle count, frontal area, ...) and are
supplied by the caller; the function itself is just the polynomial.

## Rotating mass

A train accelerating translationally also has to spin up its wheels, axles, gearing, and
motor armatures -- that extra rotational inertia behaves, for the purposes of `F = ma`,
like additional mass.
[`effective_mass_kg(mass_kg, rotating_mass_factor)`](https://github.com/plasorak/rusty-trains/blob/main/sim/src/mass.rs)
returns `mass_kg * (1 + rotating_mass_factor)`, where `rotating_mass_factor` is
dimensionless and typically ~0.05-0.15 for rail vehicles (locomotives run higher than
trailing cars, due to traction motors). Use this in place of bare mass whenever computing
acceleration from force.

## Grade (gravity) resistance

On an inclined section of track, gravity contributes a force along the direction of
travel.
[`grade_resistance_n(mass_kg, grade)`](https://github.com/plasorak/rusty-trains/blob/main/sim/src/gravity.rs)
returns `mass_kg * g * grade`, where `grade` is dimensionless rise-over-run (e.g. `0.01`
for a 1% grade -- how track profile data is normally specified), not an angle. For
railway grades, almost always well under 10%, treating `grade` as `sin(theta)` directly
(rather than requiring the caller to convert to/from an angle via `atan`) is accurate to
well under 0.1%.

The result is positive (opposing motion) on an uphill grade and negative (assisting
motion) on a downhill grade. `STANDARD_GRAVITY_MPS2` (9.80665) is exported alongside it.

## Tractive effort and braking effort

Real locomotives can't deliver arbitrary force. Two independent limits cap it, and the
smaller one wins at any given speed:

- **Adhesion limit** --
  [`adhesion_limit_n(mass_on_axles_kg, adhesion_coefficient)`](https://github.com/plasorak/rusty-trains/blob/main/sim/src/traction.rs)
  returns `mass_on_axles_kg * g * adhesion_coefficient`: the wheel-rail friction ceiling
  before wheels slip (traction) or lock (friction braking). `adhesion_coefficient` is
  typically ~0.25-0.35 on dry rail, considerably lower wet or contaminated.
- **Power limit** -- `power_limited_force_n(power_w, speed_mps)` returns `power_w /
  |speed_mps|`: the force a fixed-power source (traction motor, or a dynamic/regenerative
  braking generator) can sustain at a given speed. At standstill this correctly evaluates
  to `+infinity` via ordinary float division -- power isn't the binding constraint at zero
  speed, adhesion is.

`available_tractive_effort_n(mass_on_driven_axles_kg, adhesion_coefficient, rated_power_w,
speed_mps)` takes the smaller of the two, which reproduces the classic tractive-effort
curve real locomotives have: roughly flat (adhesion-limited) at low speed, then falling
off as `1/v` (power-limited) above the speed where the two curves cross.

`available_dynamic_braking_effort_n(...)` computes the identical curve, exposed under a
separate name for clarity at sim-core call sites (throttle vs. brake handle) -- a
locomotive's generator/inverter is limited by the same kind of power rating in either
direction. Friction braking has no power taper (brake pads dissipate heat rather than
drawing on the traction system), so it's modeled by calling `adhesion_limit_n` directly
rather than needing its own function.

## Putting it together

The equation of motion a simulation tick needs is:

```rust
let net_force = tractive_or_braking_force_n
    - davis_resistance_n(a, b, c, speed_mps)
    - grade_resistance_n(mass_kg, grade);

let a = acceleration_mps2(net_force, effective_mass_kg(mass_kg, rotating_mass_factor));
```

where `tractive_or_braking_force_n` is whatever the controller commands, clamped to
`available_tractive_effort_n(...)` (accelerating) or the appropriate braking limit
(decelerating) at the train's current speed.
