---
name: IsInventoryIdInSpecialFamily
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# IsInventoryIdInSpecialFamily

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Recognizes special inventory IDs with prefix 0xC0 or 0xD0 regardless of registration.

```lua
IsInventoryIdInSpecialFamily(inventoryId: uint32): boolean
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.

## Returns

Recognizes special inventory IDs with prefix 0xC0 or 0xD0 regardless of registration.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryId: iD of the inventory to inspect
print(IsInventoryIdInSpecialFamily(inventoryId))
```
