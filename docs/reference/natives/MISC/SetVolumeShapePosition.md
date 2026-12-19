---
name: SetVolumeShapePosition
kind: native
category: MISC
status: experimental
confidence: strong
---

# SetVolumeShapePosition

Passes a position to the volume shape and notifies its owner.

```lua
SetVolumeShapePosition(volumeId: integer, position: vector3): void
```

## Parameters

- `volumeId` (integer): Volume whose shape is updated.
- `position` (vector3): Position passed to the shape.

## Returns

No return value.

## Notes

Experimental client call.
