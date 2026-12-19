---
name: GetInventoryTransactionEntry
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetInventoryTransactionEntry

Copies details of an indexed transaction entry while the transaction is in state 5 or 6. Output includes two GUIDs, quantity and change.

```lua
GetInventoryTransactionEntry(inventoryId: uint32, transactionId: uint32, entryIndex: integer): (boolean, bytes[72])
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to use.
- `transactionId` (uint32): Transaction ID in this inventory.
- `entryIndex` (integer): Zero-based entry index.

## Returns

- `success` (boolean): True if the entry was copied.
- `entryOut` (bytes[72]): Entry with IDs, quantity and change.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, entryOut = GetInventoryTransactionEntry(0, 0, 0)
print(success, entryOut)
```
