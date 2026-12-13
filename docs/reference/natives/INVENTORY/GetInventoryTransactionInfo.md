---
name: GetInventoryTransactionInfo
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryTransactionInfo

Copies a four-word transaction summary for a transaction in state 5 or 6. Two words give the counts of detail tables.

```lua
GetInventoryTransactionInfo(inventoryId: uint32, transactionId: uint32, headerOut: output buffer (16 bytes minimum)): boolean
```

## Parameters

- `inventoryId` (uint32): Inventory identifier encoded in 32 bits.
- `transactionId` (uint32): Identifier of a transaction belonging to this inventory.
- `headerOut` (output buffer (16 bytes minimum)): Writable caller-owned header storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
