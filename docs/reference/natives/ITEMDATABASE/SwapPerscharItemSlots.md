---
name: SwapPerscharItemSlots
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# SwapPerscharItemSlots

Swaps two persistent character item slots or moves the item to an empty slot. The source must be occupied.

```lua
SwapPerscharItemSlots(characterHash: Hash, sourceSlot: integer, destinationSlot: integer): boolean
```

## Parameters

- `characterHash` (Hash): Persistent character key.
- `sourceSlot` (integer): Occupied source slot from 0 to 22.
- `destinationSlot` (integer): Different destination slot, occupied or empty, from 0 to 22.

## Returns

True if the item in the occupied source slot was swapped or moved to an empty slot.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SwapPerscharItemSlots(characterHash, 0, 0))
```
