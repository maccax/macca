---
name: GetPedWetnessAmount
kind: native
category: PED
status: experimental
confidence: verified
---

# GetPedWetnessAmount

Returns the ped's wetness amount using the higher of two stored levels.

```lua
GetPedWetnessAmount(ped: Ped): number
```

## Parameters

- `ped` (Ped): Handle of the target ped.

## Returns

Single-precision number. Returns the larger of two floating-point values on the ped's component.

## Notes

Experimental client call.

See also: GetPedTotalArmour
