---
name: SetPhotoModeLightDirection
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetPhotoModeLightDirection

Sets the direction of a photo mode light. Position and the other orientation axis are set separately.

```lua
SetPhotoModeLightDirection(lightIndex: uint32, direction: vector3): void
```

## Parameters

- `lightIndex` (uint32): Index of an existing light.
- `direction` (vector3): Normalized beam direction.

## Returns

No return value.
