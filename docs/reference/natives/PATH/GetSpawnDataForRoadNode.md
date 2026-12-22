---
name: GetSpawnDataForRoadNode
kind: native
category: PATH
status: stable
confidence: verified
---

# GetSpawnDataForRoadNode

Writes a spawn position and heading associated with a road node.

```lua
GetSpawnDataForRoadNode(nodeId: integer, referencePoint: vector3): (vector3, number)
```

## Parameters

- `nodeId` (integer): Vehicle navigation node identifier returned by a node lookup.
- `referencePoint` (vector3): World-space location as x, y and z in world distance units.

## Returns

- `positionOut` (vector3): Resulting world position.
- `headingOut` (number): Heading at the selected point.

## Notes

Client only. Checked in game on 19/12/2026: a starting place in the lane, four metres from the node, and its heading. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A heading goes from 0 to 360: 0 is north, 90 west.

## Example

```lua
local positionOut, headingOut = GetSpawnDataForRoadNode(0, GetEntityCoords(PlayerPedId()))
print(positionOut, headingOut)
```
