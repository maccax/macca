---
name: GetPathPositionAtDistance
kind: native
category: PATH
status: stable
confidence: strong
---

# GetPathPositionAtDistance

Interpolates a world position at the requested distance along the path. A second vector output is optional.

```lua
GetPathPositionAtDistance(pathId: uint32, distance: number): (boolean, vector3, vector3)
```

## Parameters

- `pathId` (uint32): Identifier used to resolve the path.
- `distance` (number): Distance measured along the path. The conversion to metres is not confirmed yet.

## Returns

- `found` (boolean): True if the path could be sampled.
- `positionOut` (vector3): Resulting world position.
- `optionalVector` (vector3): Second interpolated vector, likely the direction.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, positionOut, optionalVector = GetPathPositionAtDistance(0, 1.0)
print(found, positionOut, optionalVector)
```
