---
name: GetInventoryTransactionDetail
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryTransactionDetail

Reads a three-word transaction entry in state 5 or 6. The third output is optional. Indices are checked against the entry count.

```lua
GetInventoryTransactionDetail(inventoryId: integer, transactionId: integer, entryIndex: integer, firstOutput: output pointer, secondOutput: output pointer, thirdOutput: output pointer): boolean
```

## Parameters

- `inventoryId` (integer): 32-bit integer. Its domain is unconfirmed.
- `transactionId` (integer): 32-bit integer. Its domain is unconfirmed.
- `entryIndex` (integer): 32-bit integer. Its domain is unconfirmed.
- `firstOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `secondOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `thirdOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.
