---
name: ClearPerscharItemSlot
kind: native
category: MISC
status: experimental
confidence: strong
---

# ClearPerscharItemSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- slot: index from 0 to 22 in the character's items
ClearPerscharItemSlot(characterKey, slot)
```
