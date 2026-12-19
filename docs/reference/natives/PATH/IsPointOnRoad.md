---
name: IsPointOnRoad
kind: native
category: PATH
status: stable
confidence: strong
---

# IsPointOnRoad

Tests whether a world point is on the road network.

```lua
IsPointOnRoad(position: vector3): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

True if a world point is on the road network, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPointOnRoad(GetEntityCoords(PlayerPedId())))
```
