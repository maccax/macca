---
name: IsPlayerTargettingEntity
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# IsPlayerTargettingEntity

Checks whether the player is targeting the specified entity.

```lua
IsPlayerTargettingEntity(player: uint32, entity: Entity, targetOption: boolean): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `entity` (Entity): World entity used as the target or attachment reference.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved.

## Returns

true if the player is targeting the specified entity, otherwise false.

## Notes

Experimental.

See also: GetPlayerIndex
