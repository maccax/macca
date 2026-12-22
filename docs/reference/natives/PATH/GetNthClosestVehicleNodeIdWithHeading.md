---
name: GetNthClosestVehicleNodeIdWithHeading
kind: native
category: PATH
status: stable
confidence: strong
---

# GetNthClosestVehicleNodeIdWithHeading

Gets a nearby node by rank and returns its ID, heading and lane count.

```lua
GetNthClosestVehicleNodeIdWithHeading(position: vector3, rank: integer, nodeFlags: integer = 1): (integer, number, integer)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `rank` (integer): Rank of the candidate node in the proximity search.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed.

## Returns

- `nodeId` (integer): A vehicle node ID, or -1 when the search fails.
- `heading` (number): Heading at the selected point.
- `laneCount` (integer): Lane count for the selected direction.

## Notes

Client only. Checked in game on 19/12/2026: the number of the closest road node, to pass to GetVehicleNodePosition. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A heading goes from 0 to 360: 0 is north, 90 west.

## Example

```lua
local nodeId, heading, laneCount = GetNthClosestVehicleNodeIdWithHeading(GetEntityCoords(PlayerPedId()), 0)
print(nodeId, heading, laneCount)
```
