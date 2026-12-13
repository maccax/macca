---
name: SetArmourZoneHealth
kind: native
category: PED
status: stable
confidence: verified
---

# SetArmourZoneHealth

Sets the armour points remaining in a single body zone.

```lua
SetArmourZoneHealth(ped: Ped, armour: number, zoneIndex: uint32): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `armour` (number): Armour points assigned to this zone. Read ArmourZoneMax for its capacity.
- `zoneIndex` (uint32): Body armour zone index, 0 through 5.

## Returns

No return value.

## Notes

Client only. A model or outfit without usable armour zones can keep zero armour.

## Example

```lua
local function fillZone(ped, zoneIndex)
    SetArmourZoneHealth(ped, ArmourZoneMax(ped, zoneIndex), zoneIndex)
end
```

See also: ArmourZoneMax, SetArmourProfile
