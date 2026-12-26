---
name: SetTrackedPointFromVolume
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetTrackedPointFromVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Configures a tracked point from the geometry of a valid volume.

```lua
SetTrackedPointFromVolume(trackedPointId: integer, volumeId: integer): void
```

## Parameters

- `trackedPointId` (integer): Allocated tracked point other than 65535.
- `volumeId` (integer): Existing volume whose shape is used for tracking.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- trackedPointId: allocated tracked point other than 65535
-- volumeId: existing volume whose shape is used for tracking
SetTrackedPointFromVolume(trackedPointId, volumeId)
```
