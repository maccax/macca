---
name: IsPlayerTargettingEntity
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerTargettingEntity

Checks whether the player is targeting the specified entity.

```lua
IsPlayerTargettingEntity(player: uint32, entity: Entity, targetOption: boolean = false): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `entity` (Entity): World entity used as the target or attachment reference.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved.

## Returns

true if the player is targeting the specified entity, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerTargettingEntity(PlayerId(), PlayerPedId(), true))
```

See also: GetPlayerIndex
