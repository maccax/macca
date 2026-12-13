---
name: IsInventoryIdInSpecialRange
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# IsInventoryIdInSpecialRange

Tests whether the high byte of an inventory identifier is 0xC0 or 0xD0.

```lua
IsInventoryIdInSpecialRange(inventoryId: uint32): boolean
```

## Parameters

- `inventoryId` (uint32): Inventory identifier encoded in 32 bits.

## Returns

True for high bytes 0xC0 and 0xD0.

## Notes

Experimental client call.

See also: IsSpecialInventoryId
