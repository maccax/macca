---
name: GetVehicleAreaSlotDirection
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetVehicleAreaSlotDirection

Returns a slot direction or a group direction when the slot is missing. An invalid area or group returns zero.

```lua
GetVehicleAreaSlotDirection(areaSlot: integer, areaGroup: integer, areaPointOrDefault: integer): vector3
```

## Parameters

- `areaSlot` (integer): Zero-based zone index below the loaded zone count.
- `areaGroup` (integer): Zero-based group index in the zone.
- `areaPointOrDefault` (integer): Point index. -1 falls back to the group.

## Returns

Returns a slot direction or a group direction when the slot is missing. An invalid area or group returns zero.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleAreaSlotDirection(0, 0, 0))
```
