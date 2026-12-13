---
name: Unnamed_14801
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# Unnamed_14801

Updates an entity component using a mode and an optional item identifier. The identifier is read from caller-supplied storage.

```lua
Unnamed_14801(mode: integer, entity: Entity, itemId: input pointer): void
```

## Parameters

- `mode` (integer): Processing mode. The full mapping is unconfirmed.
- `entity` (Entity): Handle of the target entity.
- `itemId` (input pointer): Caller-owned input storage in position 3. Its exact role is unresolved.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14801` is a placeholder. An idea? Open an issue.
