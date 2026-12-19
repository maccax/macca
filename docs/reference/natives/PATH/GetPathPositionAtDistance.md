---
name: GetPathPositionAtDistance
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetPathPositionAtDistance

Interpolates a world position at the requested distance along the path. A second vector output is optional.

```lua
GetPathPositionAtDistance(pathId: uint32, distance: number): (boolean, vector3, vector3)
```

## Parameters

- `pathId` (uint32): Identifier used to resolve the path.
- `distance` (number): Distance measured along the path. The conversion to metres is unconfirmed.

## Returns

- `found` (boolean): True if the path could be sampled.
- `positionOut` (vector3): Resulting world position.
- `optionalVector` (vector3): Second interpolated vector, likely the direction.

## Notes

Experimental client call.
