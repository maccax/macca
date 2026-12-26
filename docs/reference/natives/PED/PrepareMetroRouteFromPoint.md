---
name: PrepareMetroRouteFromPoint
kind: native
category: PED
status: stable
confidence: verified
---

# PrepareMetroRouteFromPoint

Prepares one point for the metro route. A zero vector is rejected.

```lua
PrepareMetroRouteFromPoint(position: vector3): boolean
```

## Parameters

- `position` (vector3): World position.

## Returns

True if the metro route point was prepared, false for the zero vector.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(PrepareMetroRouteFromPoint(GetEntityCoords(PlayerPedId())))
```
