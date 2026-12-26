---
name: InventorySwapInventoryItem
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# InventorySwapInventoryItem

Requests an exchange involving two inventory instances.

```lua
InventorySwapInventoryItem(inventoryId: integer, swapRequest: bytes[8]): integer
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `swapRequest` (bytes[8]): Game-managed swap request specifying both item instance IDs and a transaction reason.

## Returns

Inventory transaction result code. The complete list of codes is not known yet.

## Notes

Client only.
