---
name: GetPedWetnessAmount
kind: native
category: PED
status: stable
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

Client only. Seen in game on 22/12/2026: it reads what SetPedWetnessAmount gave, drying by itself. The water where the ped swims does not count here (0 in the sea): read DoesPedHaveWetZones for that.

## Example

```lua
print(GetPedWetnessAmount(PlayerPedId()))
```

See also: GetPedTotalArmour
