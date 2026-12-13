---
name: GetEntityCarryingFlag
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# GetEntityCarryingFlag

Tests whether all selected carrying flags are set on the entity.

```lua
GetEntityCarryingFlag(entity: Entity, carryMask: int64): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `carryMask` (int64): Bitmask of carrying flags. Bits 0 through 60 participate. Meanings of individual bits are unconfirmed. Observed values (8).

## Returns

True if all selected carrying flags are set on the entity.

## Notes

Client only. On a resolved entity the empty mask tests true.

See also: SetEntityCarryingFlag, GetIsAnimal
