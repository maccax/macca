---
name: ClearPerscharItemSlot
kind: native
category: MISC
status: stable
confidence: strong
---

# ClearPerscharItemSlot

Clears the item and related data in the persistent character slot.

```lua
ClearPerscharItemSlot(characterKey: Hash, slot: uint32): void
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `slot` (uint32): Index from 0 to 22 in the character's items.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPerscharItemSlot(characterKey, 0)
```
