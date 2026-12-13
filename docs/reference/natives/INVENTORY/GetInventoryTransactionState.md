---
name: GetInventoryTransactionState
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryTransactionState

Returns the state of a transaction in this inventory, or zero when the entry is absent.

```lua
GetInventoryTransactionState(inventoryId: uint32, transactionId: uint32): integer
```

## Parameters

- `inventoryId` (uint32): Inventory identifier encoded in 32 bits.
- `transactionId` (uint32): Identifier of a transaction belonging to this inventory.

## Returns

The state of a transaction in this inventory, or zero when the entry is absent.

## Notes

Experimental client call.
