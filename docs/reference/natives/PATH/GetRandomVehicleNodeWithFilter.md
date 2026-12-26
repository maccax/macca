---
name: GetRandomVehicleNodeWithFilter
kind: native
category: PATH
status: stable
confidence: verified
---

# GetRandomVehicleNodeWithFilter

Looks for a random road node in the given radius, with a filter.

```lua
GetRandomVehicleNodeWithFilter(origin: vector3, radius: number, filter: boolean): (boolean, vector3, integer)
```

## Parameters

- `origin` (vector3): Origin supplied to the spatial operation. Three single-precision components. Units and coordinate frame are not known yet.
- `radius` (number): Spatial search radius. Single-precision input. Units and limits are not known yet.
- `filter` (boolean): Filter passed to the node search.

## Returns

- `found` (boolean): True when the game found it.
- `position` (vector3): Where the node is.
- `nodeId` (integer): Its number.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, position, nodeId = GetRandomVehicleNodeWithFilter(GetEntityCoords(PlayerPedId()), 1.0, true)
print(found, position, nodeId)
```
