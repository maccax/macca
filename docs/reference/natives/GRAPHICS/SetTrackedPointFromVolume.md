---
name: SetTrackedPointFromVolume
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetTrackedPointFromVolume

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTrackedPointFromVolume(0, 0)
```
