# flux-energy

A bounded energy pool for a FLUX agent: operations cost energy from a
finite store, the store refills at a rate modulated by a 24-hour cosine
rhythm, and low fractions raise graded crisis signals. It is a budgeting
model with biological names, not a simulation of cellular metabolism.

```toml
[dependencies]
flux-energy = "0.1.1"
```

## Why it exists

How much work may an agent do before it must rest, and how does that
allowance vary over the day? Three small types answer it — `AtpPool`
(the store), `CircadianRhythm` (refill modulation), `EnergyCosts` (a
price list) — plus `InstinctEngine`, a threshold rule table mapping
(energy, threat, trust, idle time) to reflexes. The negative space: no
chemistry, no spatial model, no learning. Costs are constants the caller
supplies; nothing here measures real energy. For a hard conserved budget
with an audit ledger use
[conservation-core](https://github.com/SuperInstance/conservation-core);
for trust-weighted access use
[flux-trust](https://github.com/SuperInstance/flux-trust). This crate is
the soft, time-varying allowance in front of such mechanisms.

## Theory

**Pool.** `AtpPool::new(max, base, peak)` starts full at `max`.
`consume(cost)` deducts and returns `EnergyResult::Ok(cost)` if
`cost <= atp`, else `EnergyResult::Insufficient { needed, available }`
and deducts nothing — consumption is all-or-nothing, never partial, and
the pool never goes negative through this path. `fraction()` is
`atp / max`. Crisis levels are thresholds on the fraction:
`Critical` ≤ 0.05, `Starving` ≤ 0.2, `LowEnergy` ≤ 0.4, else `None`
(the `ApoptosisLevel` names are signals to the host; nothing dies here).

**Rhythm.** With default peak window 08:00–20:00, peak multiplier 1.0 and
trough multiplier 0.2, the multiplier at hour $h$ is

$$m(h) = 0.2 + 0.8\cdot\tfrac{1+\cos(\pi(h-14)/12)}{2},$$

a cosine of period 24 h centred at 14:00: $m(14)=1.0$, $m(2)=0.2$,
$m(8)=m(20)=0.6$. `generate(rhythm, hour)` adds
`base + m(hour)·(peak − base)`, capped at `max`, and returns the
*uncapped* rate — at a full pool it returns a positive number while
adding nothing. One call is one abstract time step; the crate does not
know what a step is in seconds.

**Costs.** `EnergyCosts::default()` prices perception 0.5, arithmetic
0.1, deliberation 2.0, communication 1.0, memory read 0.3, memory write
0.5, instinct 0.2, evolution 5.0 (arbitrary units, serde-serialisable).
`estimate(percepts, arith, delib, comms)` is the linear sum for those
four categories only. `can_afford(costs, op)` looks `op` up by string
name; an unknown name returns `false`.

**Instincts.** `InstinctEngine::evaluate(energy_frac, threat, trust,
idle_cycles, …)` fires reflexes when thresholds in `InstinctThresholds`
are crossed (low/critical energy, high threat, low trust, long idle,
explore interval). A fixed rule table with caller-set thresholds, not a
learned policy; `highest_priority` picks the largest `urgency`.

## Worked example

Pool max 100, base 2, peak 10. At 14:00 the rate is $2+1.0\cdot8=10$;
at 02:00 it is $2+0.2\cdot8=3.6$.

```rust
use flux_energy::{ApoptosisLevel, AtpPool, CircadianRhythm, EnergyCosts, EnergyResult};

let rhythm = CircadianRhythm::default();
assert!((rhythm.multiplier(14) - 1.0).abs() < 1e-6);
assert!((rhythm.multiplier(2) - 0.2).abs() < 1e-6);

let mut pool = AtpPool::new(100.0, 2.0, 10.0);
assert!(matches!(pool.consume(61.0), EnergyResult::Ok(_)));
assert_eq!(pool.apoptosis_level(), ApoptosisLevel::LowEnergy); // 39 left
assert!((pool.generate(&rhythm, 14) - 10.0).abs() < 1e-6);
assert!((pool.fraction() - 0.49).abs() < 1e-6);
assert!(matches!(pool.consume(1_000.0), EnergyResult::Insufficient { .. }));
assert_eq!(EnergyCosts::default().estimate(2, 10, 1, 1), 5.0);
```

## API guide

| Item | Signature | Failure mode |
|---|---|---|
| `AtpPool::new(max, base, peak)` | `-> AtpPool`, starts full | non-positive `max` makes `fraction()` NaN/infinite |
| `consume(cost: f32)` | `-> EnergyResult` | `Insufficient` variant; negative/NaN cost refused as `Insufficient` |
| `generate(&rhythm, hour: u8)` | `-> f32` rate before capping | hour > 23 not rejected; cosine extrapolates |
| `fraction()`, `is_depleted()`, `apoptosis_level()` | readings | — |
| `can_afford(&costs, op: &str)` | `-> bool` | unknown op name → `false` |
| `CircadianRhythm::multiplier/is_peak/is_dreaming(hour)` | `-> f32`/`bool` | `is_dreaming` is fixed 01:00–05:00 |
| `EnergyCosts::estimate(..)` | `-> f32` | covers 4 of 8 categories |
| `InstinctEngine::evaluate(..)`, `highest_priority(&[..])` | `-> Vec<InstinctReflex>` / `Option<..>` | empty / `None` when nothing fires |

O(1) throughout except `evaluate`, O(number of reflex rules).

## Honest limitations

- Units are arbitrary and uncalibrated; default costs are round numbers
  chosen for legibility, not measurements.
- `CircadianRhythm` fields are private with only `Default` construction:
  the 08:00–20:00 window and 0.2 trough cannot be configured in this
  release. Earlier documentation called the hours configurable; that
  claim is withdrawn.
- No time integration: refill per call, not per second. Callers call
  `generate` on their own schedule.
- `f32` arithmetic; fractions near thresholds can flip on rounding.
- No persistence; serde is derived on `EnergyCosts` only.

## Not this? Look next

- Need a budget that must balance exactly and be audited? Use
  [conservation-core](https://github.com/SuperInstance/conservation-core)
  — this pool caps and discards overflow by design.
- Need per-agent reputation rather than energy? Use
  [flux-trust](https://github.com/SuperInstance/flux-trust).
- Need heading/goal scheduling for the agent spending the energy? Use
  [flux-compass](https://github.com/SuperInstance/flux-compass).

## Goes with

Recipe: price a planned action with `EnergyCosts::estimate` → check
`can_afford` / `consume` → on `Starving` or worse, defer
deliberation-class work and let `generate` refill on the rhythm → log
fractions into [flux-census](https://github.com/SuperInstance/flux-census)
(`record_aggregate`) to watch the fleet energy trend. Handoffs are `f32`
amounts and the `ApoptosisLevel` enum.

## Help improve / expand

- Add `CircadianRhythm::new(peak_start, peak_end, peak_mult, trough_mult)`
  with validation; done when a test pins multiplier at the new centre
  and trough and default behaviour is unchanged.
- A `generate_capped` returning the amount actually added; do not change
  the existing return silently.
- A threshold crossing disagreeing with the Theory table falsifies it —
  submit the fraction.

## References

- Refinetti, R. (2016). *Circadian Physiology*, 3rd ed. CRC Press.
  (Cosine approximation of a daily rhythm; parameters here are
  illustrative, not fitted.)
- Nelson, D. L. & Cox, M. M. (2017). *Lehninger Principles of
  Biochemistry*, 7th ed., ch. 13. (ATP as energy currency — the naming
  source; no biochemistry is modelled.)

MIT. Dependencies: `serde`, `serde_json`.
