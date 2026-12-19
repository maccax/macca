---
name: IsPointInsidePedSphere
kind: native
category: PED
status: stable
confidence: strong
---

# IsPointInsidePedSphere

Tests whether the point lies strictly inside a sphere associated with the character. Selects one of two radii and optionally bypasses the state check.

```lua
IsPointInsidePedSphere(ped: Ped, point: vector3, useSecondRadius: boolean, bypassCheck: boolean): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `point` (vector3): Point to test in the coordinate system of the sphere centre.
- `useSecondRadius` (boolean): True selects the second radius, false the first.
- `bypassCheck` (boolean): True skips the additional check.

## Returns

True if the point lies strictly inside a sphere associated with the character.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPointInsidePedSphere(PlayerPedId(), GetEntityCoords(PlayerPedId()), true, true))
```
