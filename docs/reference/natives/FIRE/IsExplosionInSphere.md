---
name: IsExplosionInSphere
kind: native
category: FIRE
status: stable
confidence: verified
---

# IsExplosionInSphere

Checks for an explosion whose centre lies within the search sphere.

```lua
IsExplosionInSphere(filterType: integer, position: vector3, radius: number): boolean
```

## Parameters

- `filterType` (integer): Explosion type to match. -1 matches all types. This query accepts 0 through 67 for a specific type and returns false outside -1 through 67.
- `position` (vector3): World coordinates in metres, in x, y, z order.
- `radius` (number): Search distance from the centre in world metres. Use a nonnegative radius.

## Returns

true when the sphere contains a matching explosion centre.

## Notes

Client only. The centre must be strictly inside the radius. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsExplosionInSphere(0, GetEntityCoords(PlayerPedId()), 1.0))
```

See also: AddOwnedExplosion, AddExplosion, AddExplosionWithUserVfx
