---
name: IsPointInVehicleArea
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsPointInVehicleArea

Checks whether a point is in an eligible vehicle area. Can ignore the height difference before projection.

```lua
IsPointInVehicleArea(position: vector3, areaOptFlat: boolean): boolean
```

## Parameters

- `position` (vector3): World position.
- `areaOptFlat` (boolean): True uses the area's origin height instead of the point height for the test.

## Returns

Checks whether a point is in an eligible vehicle area. Can ignore the height difference before projection.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPointInVehicleArea(GetEntityCoords(PlayerPedId()), true))
```
