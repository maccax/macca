---
name: Unnamed_14809
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# Unnamed_14809

Copies fields from a managed object of the expected type to an inventory record. A missing record or incompatible type gives false.

```lua
Unnamed_14809(inventoryId: integer, entryId: integer, descriptor: managed reference): boolean
```

## Parameters

- `inventoryId` (integer): Identifies the inventory or entry to resolve.
- `entryId` (integer): Identifier of the registry entry.
- `descriptor` (managed reference): A valid managed object of the expected class. A raw number or byte buffer cannot supply this object.

## Returns

Boolean. A missing record or incompatible type gives false.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14809` is a placeholder. An idea? Open an issue.
