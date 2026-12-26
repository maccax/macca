---
name: Unnamed_15139
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# Unnamed_15139

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up an inventory and an optional item GUID and tests the resolved inventory entry.

```lua
Unnamed_15139(inventoryId: uint32, itemGuid: input buffer): boolean
```

## Parameters

- `inventoryId` (uint32): Inventory identifier encoded in 32 bits.
- `itemGuid` (input buffer): Reference to the item identifier used by the inventory lookup.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15139` is a placeholder. An idea? Open an issue.
