---
name: InventoryTransferItemBetweenInventories
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# InventoryTransferItemBetweenInventories

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a transfer between inventories. True means both transaction IDs are valid, without guaranteeing completion.

```lua
InventoryTransferItemBetweenInventories(inventoryId: integer, destinationInventoryId: integer, itemGuid: bytes[16], transferAmount: int64, destinationGuid: bytes[16], destinationSlot: Hash): (boolean, bytes[16])
```

## Parameters

- `inventoryId` (integer): Existing inventory ID.
- `destinationInventoryId` (integer): Destination inventory ID.
- `itemGuid` (bytes[16]): Readable address of the sixteen-byte item identifier.
- `transferAmount` (int64): Eight-byte value shared by both operations. Likely a quantity.
- `destinationGuid` (bytes[16]): Readable address of the sixteen-byte destination reference.
- `destinationSlot` (Hash): Destination key, likely the slot hash.

## Returns

- `result` (boolean): Requests a transfer between inventories. True means both transaction IDs are valid, without guaranteeing completion.
- `transactionsOut` (bytes[16]): Sixteen-byte output buffer for both inventories and their transactions.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
InventoryTransferItemBetweenInventories(inventoryId, destinationInventoryId, itemGuid, transferAmount, destinationGuid, destinationSlot)
```
