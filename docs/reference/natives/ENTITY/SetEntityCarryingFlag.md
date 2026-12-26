---
name: SetEntityCarryingFlag
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityCarryingFlag

Sets or clears each selected carrying flag on the entity.

```lua
SetEntityCarryingFlag(entity: Entity, carryMask: int64, enabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `carryMask` (int64): Bitmask of carrying flags. Bits 0 through 60 participate. Meanings of individual bits are not confirmed yet. Seen in the game: 8, 131072, 0x8008159E, 0x80081596.
- `enabled` (boolean): True enables the behaviour described here. False clears it. Seen in the game: 1, 0.

## Returns

No return value.

## Notes

Client only. Combine the flags you intend to change. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityCarryingFlag(PlayerPedId(), 0, true)
```

See also: GetEntityCarryingFlag, SetEntityAsMissionEntity
