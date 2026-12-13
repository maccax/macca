---
name: ArmourZoneMax
kind: native
category: PED
status: stable
confidence: verified
---

# ArmourZoneMax

Returns the armour capacity of the selected body zone, in armour points.

```lua
ArmourZoneMax(ped: Ped, zoneIndex: uint32): number
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `zoneIndex` (uint32): Body armour zone index, 0 through 5.

## Returns

The armour capacity of the selected body zone, in armour points.

## Notes

Client only.

## Example

```lua
print(ArmourZoneMax(PlayerPedId(), 0))
```

See also: GetPedTotalArmour, SetArmourZoneHealth
