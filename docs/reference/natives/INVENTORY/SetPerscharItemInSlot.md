---
name: SetPerscharItemInSlot
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# SetPerscharItemInSlot

Tries to assign an item to a persistent character slot and returns whether it succeeded.

```lua
SetPerscharItemInSlot(characterKey: Hash, itemKey: Hash, slot: integer): boolean
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `itemKey` (Hash): Nonzero item definition key.
- `slot` (integer): Index from 0 to 22 in the character's items.

## Returns

True if the item was assigned to the persistent character's slot.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetPerscharItemInSlot(characterKey, itemKey, 0))
```
