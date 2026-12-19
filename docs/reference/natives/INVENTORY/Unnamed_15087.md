---
name: Unnamed_15087
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# Unnamed_15087

Resolves an item in an inventory and reads a 64-bit result through an inventory query.

```lua
Unnamed_15087(inventoryId: integer, itemRef: bytes[16], option: boolean): int64
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.
- `itemRef` (bytes[16]): Sixteen-byte item identifier.
- `option` (boolean): Switch accepting false or true. Its individual effect is unresolved.

## Returns

A value of type int64.

## Notes

Client only.

See also: InventoryGetInventoryItemCountWithItemId, InventoryGetInventoryItemCountWithGuid

Nobody knows its real name yet: `Unnamed_15087` is a placeholder. An idea? Open an issue.
