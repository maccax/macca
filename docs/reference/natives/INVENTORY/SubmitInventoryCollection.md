---
name: SubmitInventoryCollection
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# SubmitInventoryCollection

Submits a nonempty collection and frees its slot. An empty collection is simply released.

```lua
SubmitInventoryCollection(collectionIndex: integer): integer
```

## Parameters

- `collectionIndex` (integer): Slot reserved for this collection, from 0 to 14.

## Returns

The collection submission result.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SubmitInventoryCollection(0))
```
