---
name: IsSpecialInventoryId
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# IsSpecialInventoryId

Tests whether an inventory identifier is in the inclusive range 0xC0000006 through 0xC0000008.

```lua
IsSpecialInventoryId(inventoryId: uint32): boolean
```

## Parameters

- `inventoryId` (uint32): Inventory identifier encoded in 32 bits.

## Returns

True from 0xC0000006 through 0xC0000008 inclusive.

## Notes

Experimental client call.

See also: IsInventoryIdInSpecialRange
