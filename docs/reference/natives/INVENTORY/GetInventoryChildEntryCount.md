---
name: GetInventoryChildEntryCount
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryChildEntryCount

Counts child entries under an inventory parent. Returns zero for a missing or incompatible parent.

```lua
GetInventoryChildEntryCount(inventoryId: uint32, entryKey: integer): integer
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.
- `entryKey` (integer): Entry key within this inventory.

## Returns

The inventory parent's child count, or 0 for a missing or incompatible parent.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInventoryChildEntryCount(0, 0))
```
