---
name: SetInventoryCollectionDescriptor
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# SetInventoryCollectionDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies a managed descriptor to a reserved collection. Returns false for an empty slot or a mismatched type.

```lua
SetInventoryCollectionDescriptor(collectionIndex: integer, descriptor: int64): boolean
```

## Parameters

- `collectionIndex` (integer): Slot reserved for this collection, from 0 to 14.
- `descriptor` (int64): Live managed reference of the required type.

## Returns

Applies a managed descriptor to a reserved collection. Returns false for an empty slot or a mismatched type.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- collectionIndex: slot reserved for this collection, from 0 to 14
-- descriptor: live managed reference of the required type
print(SetInventoryCollectionDescriptor(collectionIndex, descriptor))
```
