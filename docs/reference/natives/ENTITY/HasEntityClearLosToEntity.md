---
name: HasEntityClearLosToEntity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# HasEntityClearLosToEntity

Tests whether there is a clear line of sight from source to target under the selected filters.

```lua
HasEntityClearLosToEntity(source: Entity, target: Entity, losOptionA: boolean = false, losOptionB: boolean = false): boolean
```

## Parameters

- `source` (Entity): Handle of the entity at the start of the sight line.
- `target` (Entity): Handle of the target entity.
- `losOptionA` (boolean): False adds filter bit 24 to the sight query. The affected obstruction class is not confirmed yet. Seen in the game: 1, 0.
- `losOptionB` (boolean): True adds filter bit 29 to the sight query. The affected obstruction class is not confirmed yet. Seen in the game: 1, 0.

## Returns

True if there is a clear line of sight from source to target under the selected filters.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- can 'guard' see the player?
local function seesMe(guard)
    return HasEntityClearLosToEntity(guard, PlayerPedId())
end
```
