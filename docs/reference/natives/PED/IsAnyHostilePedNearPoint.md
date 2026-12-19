---
name: IsAnyHostilePedNearPoint
kind: native
category: PED
status: stable
confidence: strong
---

# IsAnyHostilePedNearPoint

Checks for peds hostile to the specified ped near a point.

```lua
IsAnyHostilePedNearPoint(ped: Ped, position: vector3, radius: number): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units.

## Returns

true if peds hostile to the specified ped near a point is detected, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAnyHostilePedNearPoint(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0))
```

See also: DoesEntityExist, IsEntityAPed
