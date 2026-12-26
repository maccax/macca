---
name: IsCodeListedInInventory
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# IsCodeListedInInventory

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a code is in the inventory's associated list. Returns false for a missing inventory.

```lua
IsCodeListedInInventory(inventoryId: uint32, lookupCode: uint32): boolean
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.
- `lookupCode` (uint32): Code to match exactly in the list.

## Returns

Checks whether a code is in the inventory's associated list. Returns false for a missing inventory.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryId: iD of the inventory to inspect
-- lookupCode: code to match exactly in the list
print(IsCodeListedInInventory(inventoryId, lookupCode))
```
