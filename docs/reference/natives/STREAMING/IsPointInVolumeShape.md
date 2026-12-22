---
name: IsPointInVolumeShape
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsPointInVolumeShape

Tests a point against the volume shape. Returns false if no shape exists.

```lua
IsPointInVolumeShape(volumeId: integer, position: vector3): boolean
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `position` (vector3): World point to check.

## Returns

Tests a point against the volume shape. Returns false if no shape exists.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsPointInVolumeShape(volumeId, position)
```
