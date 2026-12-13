---
name: SetEntityRotationParallelToLine
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityRotationParallelToLine

Aligns an entity parallel to the line between two points.

```lua
SetEntityRotationParallelToLine(entity: Entity, startPoint: vector3, endPoint: vector3, alignmentOption: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `alignmentOption` (boolean): Additional orientation switch. The effect of changing it is unconfirmed. Observed values (0).

## Returns

No return value.

## Notes

Experimental client call.
