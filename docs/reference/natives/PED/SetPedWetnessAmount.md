---
name: SetPedWetnessAmount
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedWetnessAmount

Sets the amount of visible wetness on the ped.

```lua
SetPedWetnessAmount(ped: Ped, wetness: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `wetness` (number): Strength of the wetness effect. Observed values include 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedWetnessAmount(PlayerPedId(), 1.0)
```

See also: ClearPedEnvDirt, ClearPedWetness, SetPedWetnessHeight
