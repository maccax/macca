---
name: ResolveBaseInventoryId
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# ResolveBaseInventoryId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Maps a special inventory to its base counterpart. Keeps a recognized base ID and returns -1 on failure.

```lua
ResolveBaseInventoryId(inventoryId: uint32): integer
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.

## Returns

Maps a special inventory to its base counterpart. Keeps a recognized base ID and returns -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryId: iD of the inventory to inspect
print(ResolveBaseInventoryId(inventoryId))
```
