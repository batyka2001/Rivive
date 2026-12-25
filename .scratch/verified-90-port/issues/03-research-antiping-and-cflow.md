# 03: Research AntiPing prediction horizon, teleport/turret ambiguity, and CFlow

Type: research
Status: resolved
Blocked by: None

## Question

Investigate primary sources (DDNet 20.4 `81a2cb137` + current Rivive code in `src/physics.rs`, `src/map.rs`, `src/physics/entities.rs`, `src/desktop/draw/particles.rs`, `docs/WORLD.md`) to answer:

1. How does DDNet 20.4 size its AntiPing prediction horizon compared to Rivive's fixed 25-tick cap (`src/physics.rs`), and how does DDNet handle ambiguous multi-exit teleporters (`src/map.rs`) and new turret shots (`src/physics/entities.rs`) during prediction?
2. What does `CFlow` (`flow.cpp`) actually affect in DDNet 20.4 gameplay/rendering, and what visual differences remain in `docs/WORLD.md` (late projectile `ReconstructSmokeTrail`, particle render group ordering, bounce spread)?
3. What concrete measurable comparison seam (e.g., recorded demo frame diff or proxy-jitter correction delta log) can objectively verify AntiPing and visual parity against DDNet?

## Answer

Full cited report: [`03-antiping-and-cflow.md`](../research/03-antiping-and-cflow.md).

- **Prediction horizon**: Real gap above 500 ms — DDNet dynamically uses `50 + (PredictionMargin * 50) / 1000` (50–65 ticks), whereas Rivive hard-caps at `MAX_PREDICTION_TICKS = 25` (`src/physics.rs:5`) while its clock advances to +55 ticks.
- **Multi-exit teleporters & new turret shots**: No parity deficit — DDNet 20.4 does not predict character/weapon teleporters or turret spawns (`CGun`) client-side either.
- **`CFlow`**: 100% dead upstream code in DDNet 20.4 (`m_pCells` is always `nullptr`, `Init()` private with zero callers) — candidate for `Out of scope`.
- **Concrete visual gaps**: (1) missing `ReconstructSmokeTrail` backfill on late non-local projectiles + ~50× oversized grenade smoke backward velocity; (2) 2 particle buckets both drawn *before* `MapLayersForeground` and nameplates (vs DDNet's 5 groups + `CDamageInd` interleaved around foreground/nameplates); (3) hardcoded `-0.3` bounce elasticity instead of `random_float(0.1, 1.0)` + minor size/alpha/spin mismatches.
- **Verification seams**: Seeded UDP jitter/high-horizon proxy harness (`correction_delta_px` p50/p95/max, `render_jerk_px`, `inputs_late/100`) + unit tests for z-order/`ReconstructSmokeTrail` + offscreen Vulkan `Capture` golden-demo frame comparison vs DDNet.

