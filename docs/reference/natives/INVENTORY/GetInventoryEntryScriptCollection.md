---
name: GetInventoryEntryScriptCollection
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryEntryScriptCollection

Builds a script collection from a resolved inventory entry. Zero indicates that no collection was returned.

```lua
GetInventoryEntryScriptCollection(inventoryId: uint32, entryId: uint32): int64
```

## Parameters

- `inventoryId` (uint32): Identifies the inventory or entry to resolve.
- `entryId` (uint32): Identifier of the registry entry.

## Returns

64-bit value. Zero indicates that no collection was returned.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
print(GetInventoryEntryScriptCollection(inventory, 0))
```
