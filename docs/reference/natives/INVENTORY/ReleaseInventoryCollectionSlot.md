---
name: ReleaseInventoryCollectionSlot
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# ReleaseInventoryCollectionSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
