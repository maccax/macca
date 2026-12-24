---
name: IsEntityInArea
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityInArea

Tests whether the entity lies inside the box between the two world corners.

```lua
IsEntityInArea(entity: Entity, firstCorner: vector3, secondCorner: vector3, drawArea: boolean, includeZ: boolean, transportMode: integer): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `firstCorner` (vector3): One of the two opposite corners of the world-space box, in metres.
- `secondCorner` (vector3): One of the two opposite corners of the world-space box, in metres.
- `drawArea` (boolean): Additional area-test switch. The debug display effect is unverified.
- `includeZ` (boolean): True includes height in the area check. False selects the planar variant.
- `transportMode` (integer): Ped transport-state filter. Modes 1 and 2 select opposite states. Use 0 for no transport filter.

## Returns

True if the entity lies inside the box between the two world corners.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- is the player in this block of the beach?
print(IsEntityInArea(PlayerPedId(), vector3(-2060.0, -5700.0, 0.0), vector3(-2000.0, -5650.0, 20.0), false, true, 0))
```
