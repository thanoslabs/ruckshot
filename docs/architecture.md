---
title: Technical architecture
---
# Architecture and implementation contracts

## Foundation
Rust pinned in .tool-versions; Bevy pinned in Cargo.toml. One game crate with modular plugins initially. Separate presentation, input sampling and fixed-step simulation. 60 Hz baseline. Avoid premature crate splitting. Placeholder graphics until original art. Commands are independent of device input; future co-op requires per-player ownership, not global singleton assumptions.

## Simulation contracts
Stable definition IDs and distinct item instance IDs. Item definitions specify category, size, weight, stack limit, value, tags; instances own quantity, attachments and armor integrity. Inventory transfers must preserve ownership and capacity atomically. Encumbrance derives from equipped and carried weight; minimum mobility and dodge invulnerability invariant. Shared attribute modifiers have explicit deterministic order (flat, additive percentage, multiply, override with priority). Damage events carry source, target, type, amount and penetration; shield then armor then health. Triggered effects use explicit recursion depth and budget.

## Generation and persistence
Derive independent RNG streams from expedition seed and stable region identifiers for topology, terrain, structures, encounters, loot and augments. Version generator and content IDs; test reachability including one-way edges and conditional exits. Save region deltas for backtracking. Versioned atomic profile saves; commit extraction/death once, preventing duplication; test crash recovery. Permanent fragments and banked stash separate from run state.

## Milestones
M0 foundation (#2–#6); M1 combat feel (#7–#10); M2 systemic combat (#11–#14); M3 inventory (#15–#18); M4 generation and region state (#19–#23); M5 extraction and persistence (#24–#27); M6 complete vertical slice (#28–#30); M7 permanent progression (#31–#33); M8 content (#34–#35); M9 polish (#36–#37); M10 deferred challenges/co-op (#38–#39). See [master roadmap](https://github.com/thanoslabs/ruckshot/issues/1) for authoritative acceptance criteria.

## Validation
Headless tests for state, damage, inventory and generation; integration tests for extraction/death and saves; profile projectile and AI load before optimizing. Aim for 60 FPS on representative integrated graphics; not yet benchmarked. Pixel-perfect render target and camera behavior require visual verification. Use PRs, passing CI, conventional commits and bare SemVer tags.
