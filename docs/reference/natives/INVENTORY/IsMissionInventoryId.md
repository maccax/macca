---
name: IsMissionInventoryId
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# IsMissionInventoryId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks for mission IDs from 0xC0000006 through 0xC0000008. Does not check existence.

```lua
IsMissionInventoryId(inventoryId: uint32): boolean
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.

## Returns

Checks for mission IDs from 0xC0000006 through 0xC0000008. Does not check existence.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryId: iD of the inventory to inspect
print(IsMissionInventoryId(inventoryId))
```
