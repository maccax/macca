---
name: SetVolumeShapePosition
kind: native
category: MISC
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
SetVolumeShapePosition(zone, GetEntityCoords(PlayerPedId()))
```
