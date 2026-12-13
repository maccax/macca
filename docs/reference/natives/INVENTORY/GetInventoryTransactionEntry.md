---
name: GetInventoryTransactionEntry
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryTransactionEntry

Copies details of an indexed transaction entry while the transaction is in state 5 or 6. Output includes two GUIDs, quantity and change.

```lua
GetInventoryTransactionEntry(inventoryId: uint32, transactionId: uint32, entryIndex: integer, entryOut: output buffer (69 bytes minimum)): boolean
```

## Parameters

- `inventoryId` (uint32): Inventory identifier encoded in 32 bits.
- `transactionId` (uint32): Identifier of a transaction belonging to this inventory.
- `entryIndex` (integer): Index of the entry within the selected collection.
- `entryOut` (output buffer (69 bytes minimum)): Writable caller-owned entry storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
