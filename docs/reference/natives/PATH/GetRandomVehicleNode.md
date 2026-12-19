---
name: GetRandomVehicleNode
kind: native
category: PATH
status: stable
confidence: strong
---

# GetRandomVehicleNode

Searches for a random vehicle node within the radius and writes its position and ID.

```lua
GetRandomVehicleNode(position: vector3, radius: number, optionA: boolean = true, filter: boolean = false, optionC: boolean = false): (boolean, vector3, integer)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `optionA` (boolean): Unused slot. Keep the suggested value.
- `filter` (boolean): Selection filter. Exact effect unknown.
- `optionC` (boolean): Unused slot. Keep the suggested value.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `positionOut` (vector3): Resulting world position.
- `nodeOut` (integer): Node ID, zero on failure.

## Notes

Client only. Checked in game on 19/12/2026: a different road place at each call, within the given radius.

## Example

```lua
local found, positionOut, nodeOut = GetRandomVehicleNode(GetEntityCoords(PlayerPedId()), 1.0)
print(found, positionOut, nodeOut)
```
