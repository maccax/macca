---
name: HasBulletImpactedInArea
kind: native
category: MISC
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
