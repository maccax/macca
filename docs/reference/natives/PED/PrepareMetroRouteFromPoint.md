---
name: PrepareMetroRouteFromPoint
kind: native
category: PED
status: experimental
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

Prepares one point for the metro route. A zero vector is rejected.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(PrepareMetroRouteFromPoint(GetEntityCoords(PlayerPedId())))
```
