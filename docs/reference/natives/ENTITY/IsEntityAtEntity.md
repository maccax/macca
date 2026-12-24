---
name: IsEntityAtEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityAtEntity

Tests whether the entity lies within the tolerances around the target entity.

```lua
IsEntityAtEntity(entity: Entity, target: Entity, halfExtents: vector3, drawArea: boolean, includeZ: boolean, transportMode: integer): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `target` (Entity): Handle of the target entity.
- `halfExtents` (vector3): Nonnegative x, y and z tolerances in metres, subtracted from and added to the centre.
- `drawArea` (boolean): Additional area-test switch. The debug display effect is unverified.
- `includeZ` (boolean): True includes height in the area check. False selects the planar variant.
- `transportMode` (integer): Ped transport-state filter. Modes 1 and 2 select opposite states. Use 0 for no transport filter.

## Returns

True if the entity lies within the tolerances around the target entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- is the player within three metres of this car?
local function isNear(car)
    return IsEntityAtEntity(PlayerPedId(), car, vector3(3.0, 3.0, 2.0), false, true, 0)
end
```
