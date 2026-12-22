---
name: GetInventoryIdFromCollection
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetInventoryIdFromCollection

Returns the inventory ID stored for a collection. Returns -1 for a released or out-of-range collection.

```lua
GetInventoryIdFromCollection(inventoryCollection: integer): integer
```

## Parameters

- `inventoryCollection` (integer): Handle of an active inventory collection from 0 to 4.

## Returns

Returns the inventory ID stored for a collection. Returns -1 for a released or out-of-range collection.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInventoryIdFromCollection(0))
```
