---
name: GetInventoryCollectionState
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryCollectionState

Reads the state of the collection in its slot. Zero can also mean an empty or invalid slot.

```lua
GetInventoryCollectionState(collectionIndex: integer): integer
```

## Parameters

- `collectionIndex` (integer): Slot reserved for this collection, from 0 to 14.

## Returns

The collection state, with 0 also possible for an empty or invalid slot.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInventoryCollectionState(0))
```
