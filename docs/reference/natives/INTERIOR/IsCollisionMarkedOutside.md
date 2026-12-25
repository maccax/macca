---
name: IsCollisionMarkedOutside
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# IsCollisionMarkedOutside

Checks whether the collision geometry at a world point is classified as outdoors.

```lua
IsCollisionMarkedOutside(position: vector3): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in metres.

## Returns

True if the collision geometry at a world point is classified as outdoors, otherwise false.

## Notes

Client only. Seen in game on 25/12/2026, at the place of the camera: false in a room, true in the street. See GetInteriorFromCollision.

## Example

```lua
print(IsCollisionMarkedOutside(GetEntityCoords(PlayerPedId())))
```
