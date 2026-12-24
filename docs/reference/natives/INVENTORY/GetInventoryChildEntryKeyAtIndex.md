---
name: GetInventoryChildEntryKeyAtIndex
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryChildEntryKeyAtIndex

Returns the selected child key for a compatible inventory entry.

```lua
GetInventoryChildEntryKeyAtIndex(inventoryId: integer, entryKey: integer, index: integer): integer
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.
- `entryKey` (integer): Lookup key for an entry in the selected collection.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence.

## Returns

A value of type integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
print(GetInventoryChildEntryKeyAtIndex(inventory, 0, 0))
```
