---
name: GetInventoryCollectionState
kind: native
category: INVENTORY
status: experimental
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

Reads the state of the collection in its slot. Zero can also mean an empty or invalid slot.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- collectionIndex: slot reserved for this collection, from 0 to 14
print(GetInventoryCollectionState(collectionIndex))
```
