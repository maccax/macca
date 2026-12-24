---
name: ClearPedWetness
kind: native
category: PED
status: stable
confidence: verified
---

# ClearPedWetness

Clears the ped's wetness effect.

```lua
ClearPedWetness(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Seen in game on 22/12/2026: dry at once, the amount at 0 and no wet zone left. Since Macca 0.4.6 the others see it on a player. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
ClearPedWetness(PlayerPedId())
```

See also: ClearPedEnvDirt, SetPedWetnessAmount, SetPedWetnessHeight
