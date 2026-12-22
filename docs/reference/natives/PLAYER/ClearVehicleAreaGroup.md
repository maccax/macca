---
name: ClearVehicleAreaGroup
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# ClearVehicleAreaGroup

Clears slots in a single group of the vehicle area.

```lua
ClearVehicleAreaGroup(areaSlot: integer, areaGroup: integer): void
```

## Parameters

- `areaSlot` (integer): Zero-based zone index below the loaded zone count.
- `areaGroup` (integer): Zero-based group index in the zone.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearVehicleAreaGroup(areaSlot, areaGroup)
```
