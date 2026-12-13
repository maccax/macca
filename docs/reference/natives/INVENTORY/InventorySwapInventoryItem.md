---
name: InventorySwapInventoryItem
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventorySwapInventoryItem

Requests an exchange involving two inventory instances.

```lua
InventorySwapInventoryItem(inventoryId: integer, swapRequest: in<SwapRequest>): integer
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `swapRequest` (in<SwapRequest>): Game-managed swap request specifying both item instance IDs and a transaction reason.

## Returns

Inventory transaction result code. The full set of codes is unresolved.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventorySwapInventoryItem requires a typed game binding.
-- Inventory transaction result code. The full set of codes is unresolved.
```
