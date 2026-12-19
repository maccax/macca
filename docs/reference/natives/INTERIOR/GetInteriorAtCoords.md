---
name: GetInteriorAtCoords
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# GetInteriorAtCoords

Looks up the interior at a world position.

```lua
GetInteriorAtCoords(position: vector3): integer
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

The interior number found by the lookup.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInteriorAtCoords(GetEntityCoords(PlayerPedId())))
```

See also: GetInteriorFromEntity, IsValidInterior, IsInteriorEntitySetActive, GetInteriorFromCollision
