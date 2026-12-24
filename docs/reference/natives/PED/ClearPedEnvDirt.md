---
name: ClearPedEnvDirt
kind: native
category: PED
status: stable
confidence: strong
---

# ClearPedEnvDirt

Clears accumulated environmental dirt from the ped.

```lua
ClearPedEnvDirt(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Seen in game on 22/12/2026: takes off the environment part of GetPedCombinedDirtLevel (1.085 to 1.0); the other part stays. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
ClearPedEnvDirt(PlayerPedId())
```

See also: ClearPedWetness, SetPedWetnessAmount, SetPedWetnessHeight
