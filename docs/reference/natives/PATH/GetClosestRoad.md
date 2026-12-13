---
name: GetClosestRoad
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetClosestRoad

Finds a nearby road segment and provides its endpoints, lane counts and width.

```lua
GetClosestRoad(position: vector3, firstNode: out vector3, secondNode: out vector3, forwardLanes: out integer, backwardLanes: out integer, width: out number): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `firstNode` (out vector3): Writable position of the indicated endpoint of the road segment.
- `secondNode` (out vector3): Writable position of the indicated endpoint of the road segment.
- `forwardLanes` (out integer): Writable lane count for one direction along the selected segment.
- `backwardLanes` (out integer): Writable lane count for one direction along the selected segment.
- `width` (out number): Writable road segment width in world distance units.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
