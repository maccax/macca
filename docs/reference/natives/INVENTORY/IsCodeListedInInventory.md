---
name: IsCodeListedInInventory
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# IsCodeListedInInventory

Checks whether a code is in the inventory's associated list. Returns false for a missing inventory.

```lua
IsCodeListedInInventory(inventoryId: uint32, lookupCode: uint32): boolean
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.
- `lookupCode` (uint32): Code to match exactly in the list.

## Returns

True if the inventory exists and its associated list contains the code.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsCodeListedInInventory(0, 0))
```
