---
title: Combat prototype
---
Enter starts. WASD moves, mouse aims, left mouse fires, Space dodges, 1–3 select pistol/SMG/shotgun, R reloads, Q melees, T resets the arena, Escape pauses. Red enemies chase, orange enemies shoot, purple enemies emit radial patterns. Cyan drops replenish selected reserve ammunition.

Movement, aim and dodge are sampled into `PlayerCommand` before the fixed 60 Hz simulation. Input adapters write normalized movement, a world-space aim point and a queued dodge request; the simulation does not depend on keyboard or mouse types. Dodge has a fixed 0.18 second invulnerability window, independent of carried weight. Incoming hits push the player away from contact, briefly stop gameplay simulation and trigger a player flash and camera shake. These timings and all visuals remain tuning targets. Validate responsiveness, readability, ammo pressure and performance before M2.
