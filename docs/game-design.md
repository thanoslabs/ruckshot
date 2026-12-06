---
title: Game design v0.1
---
# Ruckshot

Fast manual-aim top-down 2–2.5D combat, chunky original pixel art inspired by Enter the Gungeon and Nuclear Throne. Combat first, meaningful loot, systemic interactions, replayable expeditions.

## Confirmed decisions

- Classless equipment-driven builds; single-player first, co-op later.
- Random seed by default, explicit seed optional. Multiple large mixed indoor/outdoor maps, optional reversible and irreversible transitions; preserve region state on return during a run.
- Capacity-based slots with variable item sizes and stacking. Backpacks determine capacity; equipped and carried weight slows movement and dodge distance, not aim or invulnerability. No dedicated backpack dropping; discard individual items.
- Moderate ammo scarcity; armor alone degrades. Shield energy recharges. Weapons never jam or degrade.
- Mixed extraction requirements. Guarantee a reachable viable exit; warn before irreversible transitions.
- Death loses carried equipment, supplies, unbanked credits and physical discoveries. Retain previously banked stash, research and special progression currency. No secure container. Free starter kit.
- XP level-up choices plus encounter-based transformative augments. All temporary XP and augments reset on extraction/death. Permanent unlocks mostly horizontal, with modest capped stats.

## Expedition
Prepare at hub, deploy, fight and explore, collect loot, choose whether to extract or transition deeper. Threat grows with depth/activity, not a mandatory raid timer. Reversible regions retain defeated enemies, opened containers, destruction and dropped items. Standard, contested and conditional extraction initially; boss/emergency exits later.

## System proposals (tunable)
Primary/secondary, armor, shield, gadget, backpack and passive slots. Five ammo families: light, heavy, shells, energy, explosive. Shared damage pipeline shield -> armor -> health, penetration and damage types. Vision, hearing, readable projectiles, elemental hazards and destructible cover. Physical attachments persist on extraction. Credits fund supplies; fragments survive death; components, blueprints and relics require extraction. Research unlocks equipment, augments, recipes and regions. Rare relics may have effects while carried.

## Content targets
Two regions, eight weapons, six enemy archetypes, two bosses, approximately 25 augments, three backpacks, four armors, three extraction types and 15 structure templates for the vertical slice. Proposed biome concepts: Borderlands, Foundry, Overgrowth, Reservoir, Expanse, Fracture. All counts, names, stat curves, run duration and economy values subject to playtesting.

## Non-goals
Inventory Tetris, hunger/thirst, realistic magazine handling, weapon maintenance, dedicated backpack drop, production networking in the initial release.
