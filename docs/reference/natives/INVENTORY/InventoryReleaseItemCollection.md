---
name: InventoryReleaseItemCollection
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryReleaseItemCollection

Releases a collection produced by an inventory filter.

```lua
InventoryReleaseItemCollection(inventoryCollection: integer): boolean
```

## Parameters

- `inventoryCollection` (integer): Handle returned by the inventory collection creator. Live collection slots range from 0 through 4.

## Returns

True if a live collection was released. An inactive or out-of-range handle returns false.

## Notes

Client only.

See also: InventoryCreateItemCollectionWithFilter
