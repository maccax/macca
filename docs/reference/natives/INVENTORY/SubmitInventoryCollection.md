---
name: SubmitInventoryCollection
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# SubmitInventoryCollection

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a nonempty collection and frees its slot. An empty collection is simply released.

```lua
SubmitInventoryCollection(collectionIndex: integer): integer
```

## Parameters

- `collectionIndex` (integer): Slot reserved for this collection, from 0 to 14.

## Returns

Submits a nonempty collection and frees its slot. An empty collection is simply released.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- collectionIndex: slot reserved for this collection, from 0 to 14
print(SubmitInventoryCollection(collectionIndex))
```
