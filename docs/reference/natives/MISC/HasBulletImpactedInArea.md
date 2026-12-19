---
name: HasBulletImpactedInArea
kind: native
category: MISC
status: stable
confidence: strong
---

# HasBulletImpactedInArea

Checks for bullet impacts in a region around the supplied point.

```lua
HasBulletImpactedInArea(center: vector3, radius: number, filterA: boolean, filterB: boolean): boolean
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `filterA` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.
- `filterB` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.

## Returns

Checks for bullet impacts in a region around the supplied point.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasBulletImpactedInArea(GetEntityCoords(PlayerPedId()), 1.0, true, true))
```
