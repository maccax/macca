---
name: InventoryIsItemEquippedByGuid
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryIsItemEquippedByGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether this particular item is equipped. Returns false for a missing inventory or item.

```lua
InventoryIsItemEquippedByGuid(inventoryId: integer, itemGuid: bytes[16]): boolean
```

## Parameters

- `inventoryId` (integer): Existing inventory ID.
- `itemGuid` (bytes[16]): Readable address of the sixteen-byte item identifier.

## Returns

Checks whether this particular item is equipped. Returns false for a missing inventory or item.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
InventoryIsItemEquippedByGuid(inventoryId, itemGuid)
```
