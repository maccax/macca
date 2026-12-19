---
name: InventoryReleaseItemCollection
kind: native
category: INVENTORY
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(InventoryReleaseItemCollection(0))
```

See also: InventoryCreateItemCollectionWithFilter
