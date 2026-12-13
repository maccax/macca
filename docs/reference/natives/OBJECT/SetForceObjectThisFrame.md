---
name: SetForceObjectThisFrame
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetForceObjectThisFrame

Submits a position and strength for the object system for the current frame.

```lua
SetForceObjectThisFrame(position: vector3, influence: number): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `influence` (number): Scalar combined with the frame's world position. Unit is unconfirmed.

## Returns

No return value.

## Notes

Experimental client call. The scalar is capped at 30. Values below 1 select 1.
