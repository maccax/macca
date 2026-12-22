---
name: GetVehicleAreaSlotCoords
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetVehicleAreaSlotCoords

Returns the slot position, the group position if the slot is missing, or the area origin if the group is missing. An invalid area returns zero.

```lua
GetVehicleAreaSlotCoords(areaSlot: integer, areaGroupOrDefault: integer, areaPointOrDefault: integer): vector3
```

## Parameters

- `areaSlot` (integer): Zero-based zone index below the loaded zone count.
- `areaGroupOrDefault` (integer): Group index. -1 falls back to the zone.
- `areaPointOrDefault` (integer): Point index. -1 falls back to the group.

## Returns

Returns the slot position, the group position if the slot is missing, or the area origin if the group is missing. An invalid area returns zero.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleAreaSlotCoords(0, 0, 0))
```
