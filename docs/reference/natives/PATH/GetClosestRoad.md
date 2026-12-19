---
name: GetClosestRoad
kind: native
category: PATH
status: stable
confidence: verified
---

# GetClosestRoad

Finds a nearby road segment and provides its endpoints, lane counts and width.

```lua
GetClosestRoad(position: vector3, minLength: number = 0, minLanes: integer = 0): (boolean, vector3, vector3, integer, integer, number)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `minLength` (number): Unused slot. Keep the suggested value.
- `minLanes` (integer): Unused slot. Keep the suggested value.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `firstNode` (vector3): First endpoint of the road segment.
- `secondNode` (vector3): Second endpoint of the road segment.
- `forwardLanes` (integer): Lane count in one direction.
- `backwardLanes` (integer): Lane count in the opposite direction.
- `width` (number): Road segment width.

## Notes

Client only. Checked in game on 19/12/2026: the two ends of the closest stretch of road, and its lanes each way.

## Example

```lua
local found, firstNode, secondNode, forwardLanes, backwardLanes, width = GetClosestRoad(GetEntityCoords(PlayerPedId()))
print(found, firstNode, secondNode, forwardLanes, backwardLanes, width)
```
