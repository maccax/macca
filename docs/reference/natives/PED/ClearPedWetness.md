---
name: ClearPedWetness
kind: native
category: PED
status: stable
confidence: strong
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedWetness(PlayerPedId())
```

See also: ClearPedEnvDirt, SetPedWetnessAmount, SetPedWetnessHeight
