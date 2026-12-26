---
name: GetVehicleAreaGroupAtCoords
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetVehicleAreaGroupAtCoords

Finds a group in a vehicle area at the position. Returns -1 on failure.

```lua
GetVehicleAreaGroupAtCoords(position: vector3, areaIndex: integer): integer
```

## Parameters

- `position` (vector3): Reference position in world coordinates.
- `areaIndex` (integer): Index of an existing vehicle area.

## Returns

The vehicle area group at that position, or -1 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleAreaGroupAtCoords(GetEntityCoords(PlayerPedId()), 0))
```
