---
name: GetInventoryTransactionDetail
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetInventoryTransactionDetail

Reads a three-word transaction entry in state 5 or 6. The third output is optional. Indices are checked against the entry count.

```lua
GetInventoryTransactionDetail(inventoryId: uint32, transactionId: uint32, entryIndex: integer): (boolean, uint32, uint32, uint32)
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to use.
- `transactionId` (uint32): Transaction ID in this inventory.
- `entryIndex` (integer): Zero-based entry index.

## Returns

- `success` (boolean): True when the documented test succeeds, otherwise false.
- `firstOutput` (uint32): First detail word, meaning unknown.
- `secondOutput` (uint32): Second detail word, meaning unknown.
- `thirdOutput` (uint32): Third detail word, meaning unknown.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, firstOutput, secondOutput, thirdOutput = GetInventoryTransactionDetail(0, 0, 0)
print(success, firstOutput, secondOutput, thirdOutput)
```
