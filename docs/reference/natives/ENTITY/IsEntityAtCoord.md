---
name: IsEntityAtCoord
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityAtCoord

Tests whether the entity lies within the tolerances around the given position.

```lua
IsEntityAtCoord(entity: Entity, position: vector3, halfExtents: vector3, drawArea: boolean, includeZ: boolean, transportMode: integer): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.
- `halfExtents` (vector3): Nonnegative x, y and z tolerances in metres, subtracted from and added to the centre.
- `drawArea` (boolean): Additional area-test switch. The debug display effect is unverified.
- `includeZ` (boolean): True includes height in the area check. False selects the planar variant.
- `transportMode` (integer): Ped transport-state filter. Modes 1 and 2 select opposite states. Use 0 for no transport filter.

## Returns

True if the entity lies within the tolerances around the given position.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- within two metres of a place, one metre up or down, on foot or not
local place = vector3(-2031.6, -5680.0, 3.0)
print(IsEntityAtCoord(PlayerPedId(), place, vector3(2.0, 2.0, 1.0), false, true, 0))
```
