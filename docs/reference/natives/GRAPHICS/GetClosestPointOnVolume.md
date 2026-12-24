---
name: GetClosestPointOnVolume
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(GetClosestPointOnVolume(zone, GetEntityCoords(PlayerPedId())))
```
