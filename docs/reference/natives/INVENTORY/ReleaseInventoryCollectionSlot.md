---
name: ReleaseInventoryCollectionSlot
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# ReleaseInventoryCollectionSlot

Releases an inventory collection entry, clears its reference and frees the slot.

```lua
ReleaseInventoryCollectionSlot(collectionIndex: integer): boolean
```

## Parameters

- `collectionIndex` (integer): Index of a valid inventory collection slot.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.
