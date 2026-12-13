---
name: IsBulletInArea
kind: native
category: MISC
status: experimental
confidence: probable
---

# IsBulletInArea

Checks for bullets in a spherical region with an optional ownership filter.

```lua
IsBulletInArea(center: vector3, radius: number, playerOnly: boolean): boolean
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `playerOnly` (boolean): Candidate ownership filter restricting the query to the player.

## Returns

Checks for bullets in a spherical region with an optional ownership filter.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
