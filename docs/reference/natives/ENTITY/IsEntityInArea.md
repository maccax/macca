---
name: IsEntityInArea
kind: native
category: ENTITY
status: experimental
confidence: probable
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

Experimental client call.
