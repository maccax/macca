---
name: GetInventoryTransactionInfo
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetInventoryTransactionInfo

Copies a four-word transaction summary for a transaction in state 5 or 6. Two words give the counts of detail tables.

```lua
GetInventoryTransactionInfo(inventoryId: uint32, transactionId: uint32): (boolean, bytes[16])
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to use.
- `transactionId` (uint32): Transaction ID in this inventory.

## Returns

- `success` (boolean): True if the transaction summary is available.
- `headerOut` (bytes[16]): Summary with both table sizes.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, headerOut = GetInventoryTransactionInfo(0, 0)
print(success, headerOut)
```
