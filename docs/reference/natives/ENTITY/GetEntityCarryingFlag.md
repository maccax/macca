---
name: GetEntityCarryingFlag
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityCarryingFlag

Tests whether all selected carrying flags are set on the entity.

```lua
GetEntityCarryingFlag(entity: Entity, carryMask: int64): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `carryMask` (int64): Bitmask of carrying flags. Bits 0 through 60 participate. Meanings of individual bits are not confirmed yet. Seen in the game: 8.

## Returns

True if all selected carrying flags are set on the entity.

## Notes

Client only. On a resolved entity the empty mask tests true. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityCarryingFlag(PlayerPedId(), 0))
```

See also: SetEntityCarryingFlag, GetIsAnimal
