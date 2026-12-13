---
name: GetInventoryEntity
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryEntity

Returns the entity associated with an inventory, or a null reference when no entity is available.

```lua
GetInventoryEntity(inventoryId: uint32): Entity
```

## Parameters

- `inventoryId` (uint32): Identifies the inventory or entry to resolve.

## Returns

Entity reference. Returns the entity associated with an inventory, or a null reference when no entity is available.

## Notes

Experimental client call.
