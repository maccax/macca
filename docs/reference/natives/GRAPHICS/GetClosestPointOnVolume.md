---
name: GetClosestPointOnVolume
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetClosestPointOnVolume

Returns a point on the shape used to measure distance to the volume. Returns a zero vector on failure.

```lua
GetClosestPointOnVolume(volumeId: integer, position: vector3): vector3
```

## Parameters

- `volumeId` (integer): Volume whose shape is queried.
- `position` (vector3): Position used to measure distance.

## Returns

A 16-byte result. The current binding has no established result marker for this layout.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.
