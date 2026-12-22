---
name: IsPedHeadingTowardsPosition
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedHeadingTowardsPosition

Checks whether the ped is heading toward a position within a tolerance.

```lua
IsPedHeadingTowardsPosition(ped: Ped, position: vector3, angle: number): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `angle` (number): Horizontal angular tolerance in degrees. 180 covers a half-turn.

## Returns

true if the ped is heading toward a position within a tolerance, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(IsPedHeadingTowardsPosition(PlayerPedId(), GetEntityCoords(PlayerPedId()), 30.0))
```

See also: DoesEntityExist, IsEntityAPed
