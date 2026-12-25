---
name: GetInteriorFromCollision
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# GetInteriorFromCollision

Finds the interior using the collision information at a world point.

```lua
GetInteriorFromCollision(position: vector3): integer
```

## Parameters

- `position` (vector3): World-space location as x, y and z in metres.

## Returns

The interior number found by the lookup.

## Notes

Client only. Seen in game on 25/12/2026, at the place of the camera: it tells whether it is in a room, with IsCollisionMarkedOutside.

## Example

```lua
print(GetInteriorFromCollision(GetEntityCoords(PlayerPedId())))
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
