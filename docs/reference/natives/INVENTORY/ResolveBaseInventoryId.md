---
name: ResolveBaseInventoryId
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# ResolveBaseInventoryId

Maps a special inventory to its base counterpart. Keeps a recognized base ID and returns -1 on failure.

```lua
ResolveBaseInventoryId(inventoryId: uint32): integer
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.

## Returns

The corresponding base inventory ID, unchanged for a recognized base ID, or -1 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ResolveBaseInventoryId(0))
```
