---
name: GetRandomVehicleNodeWithFilter
kind: native
category: PATH
status: stable
confidence: verified
---

# GetRandomVehicleNodeWithFilter

Looks for a random road node in the given radius using a filter. Writes its position and identifier to separate outputs.

```lua
GetRandomVehicleNodeWithFilter(origin: vector3, radius: number, filter: boolean): (boolean, vector3, integer)
```

## Parameters

- `origin` (vector3): Origin supplied to the spatial operation. Three single-precision components. Units and coordinate frame are unresolved.
- `radius` (number): Spatial search radius. Single-precision input. Units and limits are unresolved.
- `filter` (boolean): Filter passed to the node search.

## Returns

- `result` (boolean): result
- `position` (vector3): position
- `nodeId` (integer): nodeId

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, position, nodeId = GetRandomVehicleNodeWithFilter(GetEntityCoords(PlayerPedId()), 1.0, true)
print(result, position, nodeId)
```
