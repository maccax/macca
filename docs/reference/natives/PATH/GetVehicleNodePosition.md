---
name: GetVehicleNodePosition
kind: native
category: PATH
status: stable
confidence: verified
---

# GetVehicleNodePosition

Writes the vehicle navigation node's world position to the destination vector.

```lua
GetVehicleNodePosition(nodeId: integer): vector3
```

## Parameters

- `nodeId` (integer): Vehicle navigation node identifier returned by a node lookup.

## Returns

- `positionOut` (vector3): Resulting world position.

## Notes

Client only. Checked in game on 19/12/2026: the position of the node, on the closest road.

## Example

```lua
local positionOut = GetVehicleNodePosition(0)
print(positionOut)
```
