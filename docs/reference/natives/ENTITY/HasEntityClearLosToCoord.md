---
name: HasEntityClearLosToCoord
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasEntityClearLosToCoord

Tests whether there is a clear line of sight from the entity to the world point.

```lua
HasEntityClearLosToCoord(source: Entity, position: vector3, losOptionA: boolean = false, losOptionB: boolean = false): boolean
```

## Parameters

- `source` (Entity): Handle of the entity at the start of the sight line.
- `position` (vector3): World position in metres, ordered x, y, z.
- `losOptionA` (boolean): False adds filter bit 24 to the sight query. The affected obstruction class is not confirmed yet. Seen in the game: 1.
- `losOptionB` (boolean): True adds filter bit 29 to the sight query. The affected obstruction class is not confirmed yet. Seen in the game: 1.

## Returns

True if there is a clear line of sight from the entity to the world point.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- nothing between the player and a place ten metres ahead?
local me = PlayerPedId()
print(HasEntityClearLosToCoord(me, GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 10.0, 0.0))))
```
