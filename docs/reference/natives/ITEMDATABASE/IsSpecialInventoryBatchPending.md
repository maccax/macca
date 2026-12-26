---
name: IsSpecialInventoryBatchPending
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# IsSpecialInventoryBatchPending

Checks for a queued request matching the special ID and its current inventory.

```lua
IsSpecialInventoryBatchPending(specialInventory: integer): boolean
```

## Parameters

- `specialInventory` (integer): Valid special ID mapped to an inventory. Exclude -1.

## Returns

True if a queued request matches both the special ID and its current inventory.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsSpecialInventoryBatchPending(0))
```
