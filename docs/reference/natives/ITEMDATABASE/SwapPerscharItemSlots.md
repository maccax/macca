---
name: SwapPerscharItemSlots
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# SwapPerscharItemSlots

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Swaps two persistent character item slots or moves the item to an empty slot. The source must be occupied.

```lua
SwapPerscharItemSlots(characterHash: Hash, sourceSlot: integer, destinationSlot: integer): boolean
```

## Parameters

- `characterHash` (Hash): Persistent character key.
- `sourceSlot` (integer): Occupied source slot from 0 to 22.
- `destinationSlot` (integer): Different destination slot, occupied or empty, from 0 to 22.

## Returns

Swaps two persistent character item slots or moves the item to an empty slot. The source must be occupied.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
-- sourceSlot: occupied source slot from 0 to 22
-- destinationSlot: different destination slot, occupied or empty, from 0 to 22
print(SwapPerscharItemSlots(characterHash, sourceSlot, destinationSlot))
```
