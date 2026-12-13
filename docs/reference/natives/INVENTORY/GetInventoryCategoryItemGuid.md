---
name: GetInventoryCategoryItemGuid
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryCategoryItemGuid

Copies the inventory item GUID for a category numbered 0 through 12. Supply storage for four 32-bit words.

```lua
GetInventoryCategoryItemGuid(inventoryId: uint32, categoryIndex: integer, guidOut: output buffer (16 bytes minimum)): boolean
```

## Parameters

- `inventoryId` (uint32): Inventory identifier encoded in 32 bits.
- `categoryIndex` (integer): Category selected by its integer index. Observed literals include 4, 1, 7, 0, 8.
- `guidOut` (output buffer (16 bytes minimum)): Writable caller-owned guid storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
