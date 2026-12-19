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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedWetnessAmount(PlayerPedId()))
```

See also: GetPedTotalArmour
