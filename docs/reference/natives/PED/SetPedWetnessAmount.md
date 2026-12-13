---
name: SetPedWetnessAmount
kind: native
category: PED
status: experimental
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

Client only.

See also: ClearPedEnvDirt, ClearPedWetness, SetPedWetnessHeight
