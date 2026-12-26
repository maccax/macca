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

- `center` (vector3): World-space location as x, y and z in metres.
- `radius` (number): Search or effect radius in metres, measured from the center.
- `filterA` (boolean): Independent filtering switch at this position. Its selection rule is not confirmed yet.
- `filterB` (boolean): Independent filtering switch at this position. Its selection rule is not confirmed yet.

## Returns

Checks for bullet impacts in a region around the supplied point.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasBulletImpactedInArea(GetEntityCoords(PlayerPedId()), 1.0, true, true))
```
