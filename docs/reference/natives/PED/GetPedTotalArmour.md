---
name: GetPedTotalArmour
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedTotalArmour

Returns the ped's total armour across six body zones, in points.

```lua
GetPedTotalArmour(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped's total armour across six body zones, in points.

## Notes

Client only.

## Example

```lua
print(GetPedTotalArmour(PlayerPedId()))
```

See also: SetArmourProfile, ArmourZoneMax
