---
name: GetVehicleAreaGroupAtCoords
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetVehicleAreaGroupAtCoords

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds a group in a vehicle area at the position. Returns -1 on failure.

```lua
GetVehicleAreaGroupAtCoords(position: vector3, areaIndex: integer): integer
```

## Parameters

- `position` (vector3): Reference position in world coordinates.
- `areaIndex` (integer): Index of an existing vehicle area.

## Returns

Finds a group in a vehicle area at the position. Returns -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- areaIndex: index of an existing vehicle area
print(GetVehicleAreaGroupAtCoords(GetEntityCoords(PlayerPedId()), areaIndex))
```
